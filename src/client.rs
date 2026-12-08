use crate::config::ResolvedProfile;
use crate::error::{Error, Result};
use crate::observability::{log_body, log_request, log_response, log_response_headers};
use crate::query::{is_cursor_safe, keyset_query};
use reqwest::blocking::multipart::{Form, Part};
use reqwest::blocking::{Client as ReqwestClient, Response};
use reqwest::header::{
    ACCEPT, ACCEPT_ENCODING, CONTENT_TYPE, COOKIE, HeaderMap, HeaderValue, LOCATION, SET_COOKIE,
    USER_AGENT,
};
use reqwest::{Method, StatusCode};
use serde_json::Value;
use std::collections::{HashSet, VecDeque};
use std::io::{ErrorKind, Read, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How a `Client` attaches credentials to each request. Resolved at build time
/// so `send()` stays a single, branchless-per-request decision.
#[derive(Clone)]
pub enum Auth {
    Basic {
        username: String,
        password: String,
    },
    Bearer {
        token: String,
    },
    /// ServiceNow REST API key, sent as the [`API_KEY_HEADER`] request header
    /// (the default auth parameter of the platform's inbound API-key auth
    /// profile) rather than an `Authorization` scheme.
    ApiKey {
        key: String,
    },
    /// An already-minted ServiceNow session, carried by cookie alone — **no**
    /// `Authorization` header. This is what `sn impersonate` runs its inner
    /// command on: impersonation is state on the server-side session, and a
    /// per-request credential (Basic *or* bearer) re-establishes the
    /// credential-holder's identity on every call, wiping it.
    Session(Arc<SessionJar>),
    /// No credentials attached — used for the OAuth token endpoint, which
    /// authenticates via form parameters (or a Basic client_id:secret) instead.
    None,
}

/// The CSRF header ServiceNow reads on cookie-authenticated requests; its
/// value is the session's `SessionToken` (the UI's `g_ck`).
pub const USER_TOKEN_HEADER: &str = "X-UserToken";

/// A live ServiceNow session: its cookies and its CSRF token, both secrets.
///
/// Held only in this process's memory and never written anywhere, so the
/// session is unreachable once the process is gone and dies at the instance's
/// idle timeout even when nothing got the chance to end it. Every response
/// through an [`Auth::Session`] client folds its `Set-Cookie` headers back in,
/// so a cookie the instance rotates mid-session is followed, not left stale.
pub struct SessionJar {
    cookies: Mutex<Vec<(String, String)>>,
    token: Mutex<Option<String>>,
}

impl std::fmt::Debug for SessionJar {
    // Names only: the values are the session.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<String> = self
            .cookies
            .lock()
            .map(|c| c.iter().map(|(n, _)| n.clone()).collect())
            .unwrap_or_default();
        f.debug_struct("SessionJar")
            .field("cookies", &names)
            .finish_non_exhaustive()
    }
}

impl SessionJar {
    pub fn new(cookies: Vec<(String, String)>, token: Option<String>) -> Self {
        Self {
            cookies: Mutex::new(cookies),
            token: Mutex::new(token),
        }
    }

    /// Replace the CSRF token with the one the instance most recently handed
    /// out for this session.
    pub fn set_token(&self, token: Option<String>) {
        if let Ok(mut t) = self.token.lock() {
            *t = token;
        }
    }

    /// Whether the jar still holds a cookie by this name.
    pub fn has_cookie(&self, name: &str) -> bool {
        self.cookies
            .lock()
            .map(|c| c.iter().any(|(n, _)| n == name))
            .unwrap_or(false)
    }

    fn token(&self) -> Option<String> {
        self.token.lock().ok().and_then(|t| t.clone())
    }

    fn cookie_header(&self) -> String {
        self.cookies
            .lock()
            .map(|c| {
                c.iter()
                    .map(|(n, v)| format!("{n}={v}"))
                    .collect::<Vec<_>>()
                    .join("; ")
            })
            .unwrap_or_default()
    }

    /// Fold a response's `Set-Cookie` headers into the jar: a live value
    /// replaces (or adds) the cookie, a tombstone (empty value or a
    /// non-positive `Max-Age`) removes it.
    fn absorb(&self, headers: &HeaderMap) {
        let Ok(mut jar) = self.cookies.lock() else {
            return;
        };
        for raw in headers.get_all(SET_COOKIE).iter() {
            let Some((name, value, expired)) = raw.to_str().ok().and_then(parse_set_cookie) else {
                continue;
            };
            jar.retain(|(n, _)| *n != name);
            if !expired {
                jar.push((name, value));
            }
        }
    }
}

/// `(name, value, is_tombstone)` from one `Set-Cookie` header value.
fn parse_set_cookie(raw: &str) -> Option<(String, String, bool)> {
    let mut parts = raw.split(';');
    let (name, value) = parts.next()?.split_once('=')?;
    let name = name.trim().to_string();
    let value = value.trim().to_string();
    if name.is_empty() {
        return None;
    }
    let max_age_expired = parts.any(|attr| {
        attr.split_once('=').is_some_and(|(k, v)| {
            k.trim().eq_ignore_ascii_case("max-age")
                && v.trim().parse::<i64>().is_ok_and(|n| n <= 0)
        })
    });
    let expired = value.is_empty() || max_age_expired;
    Some((name, value, expired))
}

/// The header ServiceNow's inbound API-key authentication reads by default.
pub const API_KEY_HEADER: &str = "x-sn-apikey";

pub struct Client {
    http: ReqwestClient,
    base_url: String,
    auth: Auth,
    /// Caller-supplied request headers (`sn raw --header`). Applied **last** in
    /// [`Client::send`] so they beat both the client defaults and the
    /// per-request `Content-Type`; empty for every command but `sn raw`.
    extra_headers: HeaderMap,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let scheme = match &self.auth {
            Auth::Basic { username, .. } => format!("basic({username})"),
            Auth::Bearer { .. } => "bearer".to_string(),
            Auth::ApiKey { .. } => "apikey".to_string(),
            Auth::Session(_) => "session".to_string(),
            Auth::None => "none".to_string(),
        };
        f.debug_struct("Client")
            .field("base_url", &self.base_url)
            .field("auth", &scheme)
            .finish_non_exhaustive()
    }
}

pub struct ClientBuilder {
    timeout: Duration,
    user_agent: String,
    proxy: Option<String>,
    no_proxy: Option<String>,
    insecure: bool,
    no_post_quantum: bool,
    ca_cert: Option<String>,
    proxy_ca_cert: Option<String>,
    proxy_username: Option<String>,
    proxy_password: Option<String>,
    auth: Option<Auth>,
    extra_headers: HeaderMap,
    follow_redirects: bool,
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(30),
            user_agent: format!("sn/{}", env!("CARGO_PKG_VERSION")),
            proxy: None,
            no_proxy: None,
            insecure: false,
            no_post_quantum: false,
            ca_cert: None,
            proxy_ca_cert: None,
            proxy_username: None,
            proxy_password: None,
            auth: None,
            extra_headers: HeaderMap::new(),
            follow_redirects: true,
        }
    }
}

impl ClientBuilder {
    pub fn timeout(mut self, d: Duration) -> Self {
        self.timeout = d;
        self
    }

    pub fn proxy(mut self, url: Option<String>) -> Self {
        self.proxy = url;
        self
    }

    pub fn no_proxy(mut self, hosts: Option<String>) -> Self {
        self.no_proxy = hosts;
        self
    }

    pub fn insecure(mut self, yes: bool) -> Self {
        self.insecure = yes;
        self
    }

    /// Offer only classical TLS key exchange (see [`crate::tls::provider`]).
    pub fn no_post_quantum(mut self, yes: bool) -> Self {
        self.no_post_quantum = yes;
        self
    }

    pub fn ca_cert(mut self, path: Option<String>) -> Self {
        self.ca_cert = path;
        self
    }

    pub fn proxy_ca_cert(mut self, path: Option<String>) -> Self {
        self.proxy_ca_cert = path;
        self
    }

    pub fn proxy_auth(mut self, username: Option<String>, password: Option<String>) -> Self {
        self.proxy_username = username;
        self.proxy_password = password;
        self
    }

    /// Override how requests authenticate. When unset, `build()` falls back to
    /// HTTP Basic using the profile's username/password (backward compatible).
    pub fn auth(mut self, auth: Auth) -> Self {
        self.auth = Some(auth);
        self
    }

    /// Attach caller-supplied request headers, applied last in
    /// [`Client::send`].
    ///
    /// Deliberately *not* merged into `default_headers`: reqwest gives
    /// request-level headers priority over client defaults, so a default-header
    /// merge would be silently overridden — no error, the old value just goes
    /// out — for exactly the two headers callers reach for: `Content-Type` (set
    /// per request in [`Client::request`]) and `Authorization` (set per request
    /// in `send`). A name present here replaces whatever the client would
    /// otherwise send under it; repeats of one name in the map are preserved as
    /// multiple values.
    pub fn extra_headers(mut self, headers: HeaderMap) -> Self {
        self.extra_headers = headers;
        self
    }

    /// Stop following redirects (reqwest follows up to 10 by default), for a
    /// caller that must see the `3xx` itself: `sys.scripts.do` answers a user it
    /// will not serve with a `302` to `/logout_redirect.do`, and following it
    /// turns that verdict into a `200` login page whose status says nothing.
    pub fn follow_redirects(mut self, yes: bool) -> Self {
        self.follow_redirects = yes;
        self
    }

    pub fn build(self, profile: &ResolvedProfile) -> Result<Client> {
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(USER_AGENT, HeaderValue::from_str(&self.user_agent).unwrap());

        // reqwest is built without a TLS provider and panics if none is the
        // process default by the time it builds.
        crate::tls::install(self.no_post_quantum)?;

        let mut builder = ReqwestClient::builder()
            .timeout(self.timeout)
            .default_headers(headers);
        if !self.follow_redirects {
            builder = builder.redirect(reqwest::redirect::Policy::none());
        }

        if let Some(ref proxy_url) = self.proxy {
            let valid_scheme = proxy_url.starts_with("http://")
                || proxy_url.starts_with("https://")
                || proxy_url.starts_with("socks5://")
                || proxy_url.starts_with("socks5h://");
            if !valid_scheme {
                return Err(Error::Config(format!(
                    "invalid proxy URL '{proxy_url}': must start with http://, https://, or socks5://"
                )));
            }
            let mut proxy = reqwest::Proxy::all(proxy_url)
                .map_err(|e| Error::Config(format!("invalid proxy URL '{proxy_url}': {e}")))?;
            if let (Some(u), Some(p)) = (&self.proxy_username, &self.proxy_password) {
                proxy = proxy.basic_auth(u, p);
            }
            if let Some(ref hosts) = self.no_proxy {
                proxy = proxy.no_proxy(reqwest::NoProxy::from_string(hosts));
            }
            builder = builder.proxy(proxy);
        }

        if self.insecure {
            builder = builder.danger_accept_invalid_certs(true);
        }

        if let Some(ref path) = self.ca_cert {
            let pem = std::fs::read(path)
                .map_err(|e| Error::Config(format!("read CA cert '{}': {e}", path)))?;
            let cert = reqwest::Certificate::from_pem(&pem)
                .map_err(|e| Error::Config(format!("parse CA cert '{}': {e}", path)))?;
            builder = builder.add_root_certificate(cert);
        }

        if let Some(ref path) = self.proxy_ca_cert {
            let pem = std::fs::read(path)
                .map_err(|e| Error::Config(format!("read proxy CA cert '{}': {e}", path)))?;
            let cert = reqwest::Certificate::from_pem(&pem)
                .map_err(|e| Error::Config(format!("parse proxy CA cert '{}': {e}", path)))?;
            builder = builder.add_root_certificate(cert);
        }

        let http = builder
            .build()
            .map_err(|e| Error::Transport(format!("build client: {e}")))?;

        let base_url = normalize_base_url(&profile.instance);
        let auth = self.auth.unwrap_or_else(|| Auth::Basic {
            username: profile.username.clone(),
            password: profile.password.clone(),
        });
        Ok(Client {
            http,
            base_url,
            auth,
            extra_headers: self.extra_headers,
        })
    }
}

/// Turn a stored `instance` into an absolute base URL. Profiles persist the host
/// without a scheme (`acme.service-now.com`), so anything that builds a URL from
/// one — not just this client — has to come through here or it emits a
/// scheme-less string that no browser or HTTP stack will accept.
pub(crate) fn normalize_base_url(instance: &str) -> String {
    if instance.starts_with("http://") || instance.starts_with("https://") {
        instance.trim_end_matches('/').to_string()
    } else {
        format!("https://{}", instance.trim_end_matches('/'))
    }
}

fn parse_response(resp: Response) -> Result<Value> {
    parse_response_inner(resp, false)
}

/// Like [`parse_response`] but redacts OAuth secrets from the `-ddd` body log.
/// Used only by the token endpoint (`post_form`), whose responses carry
/// `access_token`/`refresh_token`/`id_token` in cleartext. The returned `Value`
/// is still fully parsed — only what hits stderr is masked.
fn parse_response_redacted(resp: Response) -> Result<Value> {
    parse_response_inner(resp, true)
}

fn parse_response_inner(resp: Response, redact_secrets: bool) -> Result<Value> {
    let status = resp.status();
    let tx = transaction_id(&resp);
    log_response_headers(resp.headers());
    let text = resp
        .text()
        .map_err(|e| Error::Transport(format!("read body: {e}")))?;
    if redact_secrets {
        log_body("<", &redact_token_json(&text));
    } else {
        log_body("<", &text);
    }
    if status.is_success() {
        if text.is_empty() {
            return Ok(Value::Null);
        }
        return serde_json::from_str(&text)
            .map_err(|e| Error::Transport(format!("parse response: {e}")));
    }
    Err(from_http_text(status, tx, &text))
}

/// OAuth token-response keys whose values are secrets and must never be logged.
const SENSITIVE_TOKEN_KEYS: [&str; 3] = ["access_token", "refresh_token", "id_token"];

/// Redact secret values from an OAuth token-endpoint JSON body so it is safe to
/// print at `-ddd`. Replaces the values of `access_token`/`refresh_token`/
/// `id_token` with `"****"` while leaving non-secret keys (`token_type`,
/// `expires_in`, `scope`, `error`, `error_description`, …) readable for
/// debugging. Any body that is not the flat JSON object OAuth mandates collapses
/// to a placeholder — a malformed/HTML response can't smuggle a token to stderr.
fn redact_token_json(body: &str) -> String {
    match serde_json::from_str::<Value>(body) {
        Ok(Value::Object(mut map)) => {
            for key in SENSITIVE_TOKEN_KEYS {
                if let Some(v) = map.get_mut(key) {
                    *v = Value::String("****".to_string());
                }
            }
            Value::Object(map).to_string()
        }
        _ => "<token response: redacted>".to_string(),
    }
}

impl Client {
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// Normalized instance base URL (scheme + host, no trailing slash).
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// How this client authenticates.
    pub fn auth(&self) -> &Auth {
        &self.auth
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn send(
        &self,
        mut req: reqwest::blocking::RequestBuilder,
        method_name: &str,
        url: &str,
    ) -> Result<Response> {
        req = match &self.auth {
            Auth::Basic { username, password } => req.basic_auth(username, Some(password)),
            Auth::Bearer { token } => req.bearer_auth(token),
            Auth::ApiKey { key } => {
                // Built as a HeaderValue here (rather than `.header(name, key)`)
                // so it can be marked sensitive — reqwest then redacts it from
                // its own debug output the way basic_auth/bearer_auth do.
                let mut value = HeaderValue::from_str(key).map_err(|_| {
                    Error::Config(
                        "the stored API key contains characters not valid in an HTTP header"
                            .to_string(),
                    )
                })?;
                value.set_sensitive(true);
                req.header(API_KEY_HEADER, value)
            }
            // Cookie + CSRF token, both marked sensitive, and deliberately no
            // `Authorization`: that header would re-authenticate the request as
            // the credential holder and undo whatever the session carries.
            Auth::Session(jar) => {
                let mut cookie = HeaderValue::from_str(&jar.cookie_header()).map_err(|_| {
                    Error::Transport(
                        "the instance set a cookie that is not valid in a request header".into(),
                    )
                })?;
                cookie.set_sensitive(true);
                let mut req = req.header(COOKIE, cookie);
                if let Some(token) = jar.token() {
                    let mut token = HeaderValue::from_str(&token).map_err(|_| {
                        Error::Transport(
                            "the instance issued a session token that is not valid in a \
                             request header"
                                .into(),
                        )
                    })?;
                    token.set_sensitive(true);
                    req = req.header(USER_TOKEN_HEADER, token);
                }
                req
            }
            Auth::None => req,
        };
        // Caller headers go on last, after every request-level header this
        // client sets: the `Content-Type` that `request()` puts on bodied calls
        // and the auth header just above. `RequestBuilder::headers` *replaces*
        // the values of the names it carries (unlike `.header()`, which
        // appends), so a caller's `Content-Type` supplants ours instead of
        // arriving as a second value. Client defaults (`Accept`, `User-Agent`)
        // are merged at execute time into names the request does not already
        // carry, so they lose to a caller header without anything done here.
        if !self.extra_headers.is_empty() {
            req = req.headers(self.extra_headers.clone());
        }
        log_request(method_name, url);
        let start = Instant::now();
        let resp = req.send().map_err(|e| Error::Transport(format!("{e}")))?;
        log_response(resp.status().as_u16(), start.elapsed().as_millis());
        if let Auth::Session(jar) = &self.auth {
            jar.absorb(resp.headers());
        }
        Ok(resp)
    }

    /// Single JSON request/response pipeline used by every verb.
    fn request(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        body: Option<&Value>,
    ) -> Result<Value> {
        let url = self.url(path);
        let mut req = self.http.request(method.clone(), &url).query(query);
        if let Some(b) = body {
            log_body(">", &b.to_string());
            req = req.header(CONTENT_TYPE, "application/json").json(b);
        }
        parse_response(self.send(req, method.as_str(), &url)?)
    }

    pub fn get(&self, path: &str, query: &[(String, String)]) -> Result<Value> {
        self.request(Method::GET, path, query, None)
    }

    pub fn post(&self, path: &str, query: &[(String, String)], body: &Value) -> Result<Value> {
        self.request(Method::POST, path, query, Some(body))
    }

    pub fn put(&self, path: &str, query: &[(String, String)], body: &Value) -> Result<Value> {
        self.request(Method::PUT, path, query, Some(body))
    }

    pub fn patch(&self, path: &str, query: &[(String, String)], body: &Value) -> Result<Value> {
        self.request(Method::PATCH, path, query, Some(body))
    }

    /// DELETE that expects no response body (returns unit on success).
    pub fn delete(&self, path: &str, query: &[(String, String)]) -> Result<()> {
        self.request(Method::DELETE, path, query, None).map(|_| ())
    }

    /// DELETE that expects a JSON response body.
    pub fn delete_json(&self, path: &str, query: &[(String, String)]) -> Result<Value> {
        self.request(Method::DELETE, path, query, None)
    }

    pub fn upload_file(
        &self,
        path: &str,
        query: &[(String, String)],
        body: Vec<u8>,
        content_type: &str,
    ) -> Result<Value> {
        let url = self.url(path);
        log_body(">", &format!("<{} bytes, {}>", body.len(), content_type));
        let req = self
            .http
            .request(Method::POST, &url)
            .query(query)
            .header(CONTENT_TYPE, content_type)
            .body(body);
        parse_response(self.send(req, "POST", &url)?)
    }

    /// POST `application/x-www-form-urlencoded` and parse the JSON response
    /// without unwrapping a `result` envelope. Used for the OAuth token
    /// endpoint, whose responses are flat (`access_token`, `refresh_token`, …).
    pub fn post_form(&self, path: &str, form: &[(String, String)]) -> Result<Value> {
        let url = self.url(path);
        // Avoid logging secrets (codes, tokens) — record only the field names.
        let names: Vec<&str> = form.iter().map(|(k, _)| k.as_str()).collect();
        log_body(">", &format!("<form: {}>", names.join(", ")));
        let req = self.http.request(Method::POST, &url).form(form);
        // Redact the response body: it carries access/refresh/id tokens that the
        // plain `parse_response` would print verbatim at -ddd.
        parse_response_redacted(self.send(req, "POST", &url)?)
    }

    /// `GET path` for a JSON body that carries a credential — the
    /// `SessionToken` in `sg/impersonation/session` — so the body is **never**
    /// logged, at any verbosity. Request line, status and headers (with
    /// `Set-Cookie` masked) still are.
    pub fn get_secret(&self, path: &str) -> Result<Value> {
        self.get_secret_with_cookies(path).map(|(v, _)| v)
    }

    /// [`get_secret`](Self::get_secret), also returning the session cookies
    /// the response set: one request both mints a session under this client's
    /// credentials and reads that session's CSRF token.
    pub fn get_secret_with_cookies(&self, path: &str) -> Result<(Value, Vec<(String, String)>)> {
        let url = self.url(path);
        let req = self.http.request(Method::GET, &url);
        let resp = self.send(req, "GET", &url)?;
        let status = resp.status();
        let tx = transaction_id(&resp);
        log_response_headers(resp.headers());
        let cookies = collect_session_cookies(resp.headers());
        let text = resp
            .text()
            .map_err(|e| Error::Transport(format!("read body: {e}")))?;
        log_body("<", "<redacted: carries a session credential>");
        if !status.is_success() {
            return Err(from_http_text(status, tx, &text));
        }
        let v = if text.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text)
                .map_err(|e| Error::Transport(format!("parse response: {e}")))?
        };
        Ok((v, cookies))
    }

    /// `GET path` for its side effect alone: the status is the whole answer,
    /// and the body (an HTML page, for `/logout.do`) is discarded unread.
    pub fn get_discard(&self, path: &str) -> Result<StatusCode> {
        let url = self.url(path);
        let req = self.http.request(Method::GET, &url);
        let resp = self.send(req, "GET", &url)?;
        log_response_headers(resp.headers());
        Ok(resp.status())
    }

    /// Mint a ServiceNow session and return the `Cookie:` header value that
    /// authenticates an AMB websocket upgrade.
    ///
    /// The AMB endpoint ignores `Authorization` entirely and authenticates by
    /// session cookie alone, so a websocket cannot present this client's
    /// credentials the way every other call does. One ordinary authenticated
    /// request is enough to make the instance mint a session — and because it
    /// goes out through `send()`, it authenticates however the profile does.
    /// Basic and OAuth bearer yield the same cookies, and AMB accepts either, so
    /// SSO profiles need no separate path.
    ///
    /// Uses the same `sys_user` read that `sn ping` uses as its auth check, so a
    /// profile that can ping can watch.
    pub fn session_cookies(&self) -> Result<String> {
        let url = self.url("/api/now/table/sys_user");
        let req = self
            .http
            .request(Method::GET, &url)
            .query(&[("sysparm_limit", "1"), ("sysparm_fields", "sys_id")]);
        let resp = self.send(req, "GET", &url)?;
        let status = resp.status();
        let tx = transaction_id(&resp);
        log_response_headers(resp.headers());
        if !status.is_success() {
            let text = resp
                .text()
                .map_err(|e| Error::Transport(format!("read body: {e}")))?;
            return Err(from_http_text(status, tx, &text));
        }

        let jar = collect_session_cookies(resp.headers());
        if !jar.iter().any(|(name, _)| name == SESSION_COOKIE) {
            return Err(Error::Auth {
                status: status.as_u16(),
                message: format!(
                    "instance returned no {SESSION_COOKIE} cookie; \
                     cannot authenticate the AMB websocket"
                ),
                transaction_id: tx,
            });
        }
        Ok(jar
            .iter()
            .map(|(n, v)| format!("{n}={v}"))
            .collect::<Vec<_>>()
            .join("; "))
    }

    /// Mint a UI session: the cookies and CSRF token a classic-UI processor
    /// (`*.do`) demands, which no REST call needs.
    ///
    /// One authenticated `GET` of [`UI_SESSION_PATH`] does both jobs: the
    /// instance sets the session cookies on the response, and the body's
    /// `SessionToken` *is* that session's `g_ck` — the token the UI embeds in
    /// every page — so nothing has to be scraped out of HTML. It goes out
    /// through `send()`, so it authenticates however the profile does.
    ///
    /// The response body is **never logged**, at any verbosity: `SessionToken` is
    /// a live credential for the session, and `-ddd` prints bodies verbatim.
    /// Headers still log (`Set-Cookie` is masked there).
    pub fn ui_session(&self) -> Result<UiSession> {
        let url = self.url(UI_SESSION_PATH);
        let req = self.http.request(Method::GET, &url);
        let resp = self.send(req, "GET", &url)?;
        let status = resp.status();
        let tx = transaction_id(&resp);
        log_response_headers(resp.headers());
        let jar = collect_session_cookies(resp.headers());
        let text = resp
            .text()
            .map_err(|e| Error::Transport(format!("read body: {e}")))?;
        log_body("<", "<session response: redacted>");
        if !status.is_success() {
            return Err(from_http_text(status, tx, &text));
        }
        if !jar.iter().any(|(name, _)| name == SESSION_COOKIE) {
            return Err(Error::Instance {
                message: format!(
                    "{UI_SESSION_PATH} set no {SESSION_COOKIE} cookie, so there is no \
                     session to carry the request"
                ),
                detail: None,
            });
        }
        // A bare object, not `result`-wrapped (see `sn ping`).
        let token = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| v.get("SessionToken")?.as_str().map(str::to_string))
            .filter(|t| !t.trim().is_empty())
            .ok_or_else(|| Error::Instance {
                message: format!("{UI_SESSION_PATH} returned no SessionToken (CSRF token)"),
                detail: None,
            })?;
        let cookie = jar
            .iter()
            .map(|(n, v)| format!("{n}={v}"))
            .collect::<Vec<_>>()
            .join("; ");
        Ok(UiSession { cookie, token })
    }

    /// POST `application/x-www-form-urlencoded` to a classic-UI processor inside
    /// `session`: its cookies, its CSRF token as both `X-UserToken` and the
    /// `sysparm_ck` form field (the processor accepts either — measured — and
    /// sending both costs nothing), plus this client's own auth, which stays
    /// attached.
    ///
    /// Returns the response whatever its status: these endpoints answer in HTML
    /// and report most failures inside a `200`, so only the caller can read the
    /// verdict. The request body is logged as field names only — it carries
    /// the token.
    pub fn post_ui_form(
        &self,
        path: &str,
        session: &UiSession,
        form: &[(String, String)],
    ) -> Result<UiResponse> {
        let url = self.url(path);
        let mut fields: Vec<(&str, &str)> =
            form.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        fields.push(("sysparm_ck", session.token.as_str()));
        let names: Vec<&str> = fields.iter().map(|(k, _)| *k).collect();
        log_body(">", &format!("<form: {}>", names.join(", ")));

        let req = self
            .ui_request(&url, session)?
            .header(USER_TOKEN_HEADER, sensitive(&session.token, "CSRF token")?)
            .form(&fields);
        self.send_ui(req, &url)
    }

    /// POST one file as `multipart/form-data` to a classic-UI processor inside
    /// `session`, carrying the session exactly as [`Self::post_ui_form`] does.
    /// `sysparm_ck` goes first, ahead of `fields`. Like that method it returns
    /// the response unjudged; the file's bytes are logged by size only.
    pub fn post_ui_upload(
        &self,
        path: &str,
        session: &UiSession,
        fields: &[(String, String)],
        file: UiFile,
    ) -> Result<UiResponse> {
        let url = self.url(path);
        log_body(">", &format!("<multipart: {} bytes>", file.bytes.len()));
        let part = Part::bytes(file.bytes)
            .file_name(file.name)
            .mime_str("text/xml")
            .map_err(|e| Error::Transport(format!("build upload: {e}")))?;
        let mut form = Form::new().text("sysparm_ck", session.token.clone());
        for (k, v) in fields {
            form = form.text(k.clone(), v.clone());
        }
        let req = self
            .ui_request(&url, session)?
            .header(USER_TOKEN_HEADER, sensitive(&session.token, "CSRF token")?)
            .multipart(form.part(file.field, part));
        self.send_ui(req, &url)
    }

    fn ui_request(
        &self,
        url: &str,
        session: &UiSession,
    ) -> Result<reqwest::blocking::RequestBuilder> {
        Ok(self
            .http
            .request(Method::POST, url)
            .header(ACCEPT, "text/html")
            .header(COOKIE, sensitive(&session.cookie, "cookies")?))
    }

    fn send_ui(&self, req: reqwest::blocking::RequestBuilder, url: &str) -> Result<UiResponse> {
        let resp = self.send(req, "POST", url)?;
        let status = resp.status().as_u16();
        let transaction_id = transaction_id(&resp);
        log_response_headers(resp.headers());
        let location = resp
            .headers()
            .get(LOCATION)
            .and_then(|v| v.to_str().ok())
            .map(ToString::to_string);
        let body = resp
            .text()
            .map_err(|e| Error::Transport(format!("read body: {e}")))?;
        log_body("<", &body);
        Ok(UiResponse {
            status,
            location,
            transaction_id,
            body,
        })
    }

    /// Start a binary download: performs the request, resolves the status, and
    /// returns with the **body unread**.
    ///
    /// Returning a [`Download`] instead of `(Vec<u8>, Option<String>)` is what
    /// keeps peak memory independent of attachment size — the old shape had to
    /// materialize the whole file before the caller could write a byte of it, so
    /// an attachment larger than RAM was simply not downloadable.
    ///
    /// The *status* is still resolved eagerly, and that split matters: a 404 or
    /// a 401 must fail before the caller touches the filesystem, so a failed
    /// download never creates (and then has to clean up) a file at or beside the
    /// destination.
    pub fn download_file(&self, path: &str) -> Result<Download> {
        let url = self.url(path);
        // Every other request lets reqwest negotiate gzip. A download asks for
        // the bytes as stored: an attachment is usually compressed already, and
        // this path's memory and timeout behavior was measured on an undecoded
        // body.
        let req = self
            .http
            .request(Method::GET, &url)
            .header(ACCEPT_ENCODING, "identity");
        let resp = self.send(req, "GET", &url)?;
        let status = resp.status();
        let tx = transaction_id(&resp);
        log_response_headers(resp.headers());
        if !status.is_success() {
            // Error bodies are small JSON/HTML; buffering one is not the hazard
            // the success path is, and `from_http_text` needs it whole.
            let text = resp
                .text()
                .map_err(|e| Error::Transport(format!("read body: {e}")))?;
            log_body("<", &text);
            return Err(from_http_text(status, tx, &text));
        }
        Ok(Download { resp, written: 0 })
    }
}

/// Undocumented: the Mobile Impersonation API's session read. Its body names the
/// caller and carries the session's CSRF token (`SessionToken`).
pub const UI_SESSION_PATH: &str = "/api/now/sg/impersonation/session";

/// A minted UI session ([`Client::ui_session`]). Both fields are credentials,
/// so they are private and `Debug` prints neither.
pub struct UiSession {
    cookie: String,
    token: String,
}

impl std::fmt::Debug for UiSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("UiSession { .. }")
    }
}

/// A session credential as a header value, redacted from reqwest's own output.
fn sensitive(raw: &str, what: &str) -> Result<HeaderValue> {
    HeaderValue::from_str(raw)
        .map(|mut v| {
            v.set_sensitive(true);
            v
        })
        .map_err(|_| Error::Instance {
            message: format!("the session's {what} is not a valid header value"),
            detail: None,
        })
}

/// The file part of [`Client::post_ui_upload`].
pub struct UiFile {
    /// The form field the processor reads the file from.
    pub field: &'static str,
    pub name: String,
    pub bytes: Vec<u8>,
}

/// What a classic-UI processor answered ([`Client::post_ui_form`]), unjudged.
#[derive(Debug)]
pub struct UiResponse {
    pub status: u16,
    /// `Location` of a redirect (only seen when the client does not follow them).
    pub location: Option<String>,
    pub transaction_id: Option<String>,
    pub body: String,
}

/// Bytes moved per read/write cycle by [`Download::copy_to`], and therefore the
/// entire memory footprint of a download regardless of file size.
pub const DOWNLOAD_BUFFER_BYTES: usize = 64 * 1024;

/// A started download: response headers resolved, body still on the wire.
///
/// Reading the body through [`Read`] rather than `Response::bytes()` also
/// changes what the client's `timeout` means *for this request*, and that is the
/// point. reqwest's blocking client keeps its timeout on the blocking side only
/// (the inner async client is built without one) and enforces it by wrapping
/// whichever future the caller is parked on. `bytes()` parks on the *whole
/// body*, so the 30s cap covers the entire transfer and a large-but-perfectly-
/// healthy download dies at the cap. `Read::read` parks on *one chunk*, so the
/// same 30s becomes a per-read idle timeout: slow-but-alive runs as long as it
/// needs, a stalled socket still dies 30s after the last byte arrived. The
/// header phase is unchanged (one bounded wait in reqwest's `execute_request`),
/// so connect/handshake is still capped and no non-download request's timeout
/// semantics move.
pub struct Download {
    resp: Response,
    written: u64,
}

/// Which side of a streaming copy failed. The distinction is not cosmetic: a
/// source failure is a transport error (exit 3) and leaves the destination
/// undefined, while a sink failure is local and belongs to the caller, which is
/// the only party that knows what the destination *is*.
#[derive(Debug)]
pub enum DownloadError {
    /// The body stopped arriving — network drop, stall, truncated stream.
    Source(Error),
    /// The destination refused the bytes — disk full, broken pipe, permissions.
    Sink(std::io::Error),
}

impl Download {
    /// Bytes handed to the sink so far. Meaningful *after* a failed
    /// [`copy_to`](Self::copy_to): a caller writing to an unrecallable sink
    /// (stdout) needs to say how much truncated output it already emitted.
    pub fn bytes_written(&self) -> u64 {
        self.written
    }

    /// Stream the body into `sink` through a [`DOWNLOAD_BUFFER_BYTES`] buffer,
    /// returning the total byte count.
    pub fn copy_to<W: Write>(&mut self, sink: &mut W) -> std::result::Result<u64, DownloadError> {
        let mut buf = vec![0u8; DOWNLOAD_BUFFER_BYTES];
        let result = stream_body(&mut self.resp, sink, &mut buf, &mut self.written);
        if result.is_ok() {
            log_body("<", &format!("<{} bytes streamed>", self.written));
        }
        result
    }
}

/// The copy loop, split out from [`Download::copy_to`] so it can be exercised
/// against an arbitrary reader: the property that matters (no allocation grows
/// with payload size) is invisible from the outside otherwise.
fn stream_body<R: Read, W: Write>(
    src: &mut R,
    sink: &mut W,
    buf: &mut [u8],
    written: &mut u64,
) -> std::result::Result<u64, DownloadError> {
    loop {
        let n = match src.read(buf) {
            Ok(0) => break,
            Ok(n) => n,
            // A signal interrupting the read is not a failed transfer.
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => {
                return Err(DownloadError::Source(Error::Transport(format!(
                    "read body: {e}"
                ))));
            }
        };
        sink.write_all(&buf[..n]).map_err(DownloadError::Sink)?;
        *written += n as u64;
    }
    Ok(*written)
}

impl Client {
    /// Stream records by offset, following `Link: rel="next"` headers.
    ///
    /// The Link header is only emitted while the instance counts: measured on a
    /// Zurich PDI, `sysparm_no_count=true` or `sysparm_suppress_pagination_header=true`
    /// removes `rel="next"`, so a walk under either stops after page one. The
    /// caller must not set them here (`table list --all` refuses the combination).
    pub fn paginate(
        &self,
        initial_path: &str,
        initial_query: &[(String, String)],
        max_records: Option<u32>,
    ) -> Paginator<'_> {
        Paginator {
            client: self,
            mode: Mode::Link {
                next_url: Some(self.url(initial_path)),
                next_query: initial_query.to_vec(),
            },
            buffer: VecDeque::new(),
            emitted: 0,
            cap: max_records,
            finished: false,
        }
    }

    /// Stream records by keyset: every page is "rows after the last `sys_id`
    /// seen, sorted by `sys_id`". See [`KeysetPlan`] and `.claude/rules/pagination.md`.
    pub fn paginate_keyset(
        &self,
        path: &str,
        plan: KeysetPlan,
        max_records: Option<u32>,
    ) -> Paginator<'_> {
        Paginator {
            client: self,
            mode: Mode::Keyset(Box::new(KeysetState {
                url: self.url(path),
                cursor: plan.resume_from.clone(),
                plan,
                skip: 0,
                prev_page: HashSet::new(),
            })),
            buffer: VecDeque::new(),
            emitted: 0,
            cap: max_records,
            finished: false,
        }
    }
}

/// Everything a keyset walk needs besides the path.
#[derive(Debug, Clone)]
pub struct KeysetPlan {
    /// The caller's encoded query; the cursor and sort are layered onto it per
    /// page by [`keyset_query`].
    pub query: Option<String>,
    /// `sysparm_limit` for every page.
    pub page_size: u32,
    /// Every other request parameter (fields, display value, view, …). Must not
    /// carry `sysparm_query`/`limit`/`offset`/`no_count`/
    /// `suppress_pagination_header` — the walk owns those.
    pub pairs: Vec<(String, String)>,
    /// Start after this `sys_id` instead of at the beginning.
    pub resume_from: Option<String>,
    /// `sys_id` was added to `sysparm_fields` only so the cursor can advance;
    /// remove it from each record before it is handed out.
    pub strip_sys_id: bool,
    /// Offset-mode parameters to restart with when the first page's records
    /// carry no `sys_id` (a database view, a `sysparm_view` without it). Only
    /// honored before anything has been handed out; `None` makes it an error.
    pub fallback: Option<Vec<(String, String)>>,
}

enum Mode {
    Link {
        next_url: Option<String>,
        next_query: Vec<(String, String)>,
    },
    Keyset(Box<KeysetState>),
}

struct KeysetState {
    url: String,
    plan: KeysetPlan,
    /// `sys_id` of the last record handed to the buffer; `sys_id>cursor` bounds
    /// the next page.
    cursor: Option<String>,
    /// Rows past `cursor` the instance scanned but returned none of (row ACLs
    /// filter a page *after* the database fetched it, so a whole page can come
    /// back empty with more rows behind it). Sent as `sysparm_offset` within
    /// the cursor-bounded set; reset to 0 whenever the cursor moves.
    skip: u64,
    /// The previous non-empty page's `sys_id`s: a page that repeats one proves
    /// the instance dropped the cursor term (see [`Paginator::fetch_keyset`]).
    prev_page: HashSet<String>,
}

pub struct Paginator<'a> {
    client: &'a Client,
    mode: Mode,
    buffer: VecDeque<Value>,
    emitted: u32,
    cap: Option<u32>,
    finished: bool,
}

impl<'a> Paginator<'a> {
    /// The `sys_id` a keyset walk would continue after — `--resume-from`'s
    /// value. Every record up to and including it has already been handed out
    /// whenever a page fetch fails, because the buffer is drained before the
    /// next fetch is attempted. `None` for an offset walk: an offset is a
    /// position, not a token, and does not survive the table changing.
    pub fn resume_token(&self) -> Option<&str> {
        match &self.mode {
            Mode::Keyset(ks) => ks.cursor.as_deref(),
            Mode::Link { .. } => None,
        }
    }

    fn fetch_next_page(&mut self) -> Result<()> {
        match self.mode {
            Mode::Link { .. } => self.fetch_link(),
            Mode::Keyset(_) => self.fetch_keyset(),
        }
    }

    fn fetch_link(&mut self) -> Result<()> {
        let Mode::Link {
            next_url,
            next_query,
        } = &mut self.mode
        else {
            unreachable!("fetch_link outside link mode");
        };
        let Some(url) = next_url.take() else {
            self.finished = true;
            return Ok(());
        };
        let req = self
            .client
            .http
            .request(Method::GET, &url)
            .query(&*next_query);
        let page = self.client.fetch_page(req, &url)?;
        next_query.clear(); // next link carries all params
        *next_url = page.link.and_then(parse_next_link);
        if next_url.is_none() {
            self.finished = true;
        }
        self.buffer.extend(page.records);
        Ok(())
    }

    /// One keyset page. Termination is decided by what the database *scanned*,
    /// never by how many records came back:
    ///
    /// - Row ACLs filter a page after the database fetched it (measured: an
    ///   `itil` user reading `sys_properties` gets 3 of 50 rows per page, and
    ///   whole pages of 0), so "fewer records than the limit" is not the end.
    /// - Under `sysparm_no_count=true`, `X-Total-Count` is the number of rows
    ///   the database fetched for *this* page, before ACLs (50 on that 3-row
    ///   page, 8 on the table's last partial page, 0 past its end; and exactly
    ///   the limit on a full page, up to 30,000 tried — no server-side cap).
    ///   A page that scanned fewer rows than the limit is the last one.
    /// - Ending there, rather than probing for an empty page, is a performance
    ///   decision: a `sys_id>` range beside a selective filter lets the database
    ///   walk the primary key to the end of the table, and that final probe took
    ///   46s on `syslog` for a walk whose one real page took 0.7s.
    ///
    /// Records came back → advance the cursor to the last one. None came back
    /// but rows were scanned → all hidden; step over them with `sysparm_offset`
    /// inside the cursor-bounded set. Without the header, only an empty page
    /// ends the walk.
    fn fetch_keyset(&mut self) -> Result<()> {
        let Mode::Keyset(ks) = &mut self.mode else {
            unreachable!("fetch_keyset outside keyset mode");
        };
        let mut query = ks.plan.pairs.clone();
        query.push((
            "sysparm_query".into(),
            keyset_query(ks.plan.query.as_deref(), ks.cursor.as_deref()),
        ));
        query.push(("sysparm_limit".into(), ks.plan.page_size.to_string()));
        if ks.skip > 0 {
            query.push(("sysparm_offset".into(), ks.skip.to_string()));
        }
        query.push(("sysparm_no_count".into(), "true".into()));
        query.push(("sysparm_suppress_pagination_header".into(), "true".into()));
        let req = self.client.http.request(Method::GET, &ks.url).query(&query);
        let page = self.client.fetch_page(req, &ks.url)?;

        // Every record needs a sys_id that can be spliced into `sys_id>…`. A
        // database view has none to seek on — it answers with a synthetic
        // `__ENC__<base64>=-<base64>=…` id (measured) — and a `--view` can omit
        // the column entirely.
        let ids: Option<Vec<String>> = page
            .records
            .iter()
            .map(|r| record_sys_id(r).filter(|id| is_cursor_safe(id)))
            .collect();
        let Some(ids) = ids else {
            let untouched = ks.cursor.is_none() && ks.skip == 0 && self.emitted == 0;
            if untouched && let Some(fallback) = ks.plan.fallback.take() {
                crate::observability::log_note(
                    "keyset: records carry no seekable sys_id; restarting in offset mode",
                );
                self.mode = Mode::Link {
                    next_url: Some(ks.url.clone()),
                    next_query: fallback,
                };
                return self.fetch_link();
            }
            // Past the first page this is a malformed page, not a property of
            // the table (that would have shown on page one): seen once live, on
            // a `sys_properties` walk while the instance was badly overloaded,
            // and not reproducible in four clean reruns. Transport, like any
            // other mangled body, so the stream stays resumable from the last
            // good record.
            return Err(Error::Transport(
                "keyset page returned a record without a plain sys_id; resume, or rerun with \
                 --paginate offset if it recurs (a database view, or a --view that omits \
                 sys_id, has no sys_id to seek on)"
                    .into(),
            ));
        };

        // A dropped `sys_id>` term (ServiceNow silently discards terms it
        // cannot evaluate) would return the same page forever. Pages are
        // disjoint by construction, so any repeat is proof — fail instead of
        // looping.
        if let Some(dup) = ids.iter().find(|id| ks.prev_page.contains(*id)) {
            return Err(Error::Instance {
                message: format!(
                    "the instance ignored the keyset cursor: a page after sys_id>{} repeated \
                     record {dup}",
                    ks.cursor.as_deref().unwrap_or("")
                ),
                detail: Some("rerun with --paginate offset".into()),
            });
        }

        match (ids.last(), page.total_count) {
            (Some(last), _) => {
                ks.cursor = Some(last.clone());
                ks.skip = 0;
            }
            (None, Some(scanned)) => ks.skip += scanned,
            (None, None) => {}
        }
        // The last page is the one the database could not fill. Without the
        // header, only an empty page can say so.
        let last_page = match page.total_count {
            Some(scanned) => scanned < u64::from(ks.plan.page_size),
            None => ids.is_empty(),
        };
        if last_page {
            self.finished = true;
        }
        if !ids.is_empty() {
            ks.prev_page = ids.into_iter().collect();
        }
        let strip = ks.plan.strip_sys_id;
        self.buffer.extend(page.records.into_iter().map(|mut r| {
            if strip && let Some(obj) = r.as_object_mut() {
                obj.remove("sys_id");
            }
            r
        }));
        Ok(())
    }
}

/// One list page: its records plus the two headers pagination reads.
struct Page {
    records: Vec<Value>,
    link: Option<String>,
    total_count: Option<u64>,
}

impl Client {
    fn fetch_page(&self, req: reqwest::blocking::RequestBuilder, url: &str) -> Result<Page> {
        let resp = self.send(req, "GET", url)?;
        let status = resp.status();
        let tx = transaction_id(&resp);
        let header = |name: &str| {
            resp.headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(ToString::to_string)
        };
        let link = header("Link");
        let total_count = header("X-Total-Count").and_then(|v| v.trim().parse().ok());
        log_response_headers(resp.headers());
        let text = resp
            .text()
            .map_err(|e| Error::Transport(format!("read body: {e}")))?;
        log_body("<", &text);
        if !status.is_success() {
            return Err(from_http_text(status, tx, &text));
        }
        let mut body: Value = serde_json::from_str(&text)
            .map_err(|e| Error::Transport(format!("parse response: {e}")))?;
        // A list page with no `result` array is not an empty page: both walks
        // end on "no more records", so reading it as one would turn a body the
        // instance (or a proxy in front of it) mangled into a silently short
        // export with exit 0. Transport, like the unparseable body above: it is
        // the same class of failure, and a keyset walk can resume past it.
        let records = match body.get_mut("result").map(Value::take) {
            Some(Value::Array(records)) => records,
            _ => {
                return Err(Error::Transport(format!(
                    "parse response: list response carried no `result` array: {}",
                    truncate_body(&text, 300)
                )));
            }
        };
        Ok(Page {
            records,
            link,
            total_count,
        })
    }
}

/// A record's `sys_id` as a plain string: bare under `--display-value
/// true|false`, `{display_value, value}` under `all`.
fn record_sys_id(record: &Value) -> Option<String> {
    match record.get("sys_id")? {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Object(o) => o
            .get("value")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string),
        _ => None,
    }
}

fn parse_next_link(header: String) -> Option<String> {
    // ServiceNow Link: <...>;rel="next", <...>;rel="first", ...
    for part in header.split(',') {
        let part = part.trim();
        if let Some((url_part, rel_part)) = part.split_once(';') {
            let rel = rel_part.trim();
            if rel.contains("rel=\"next\"") {
                let u = url_part
                    .trim()
                    .trim_start_matches('<')
                    .trim_end_matches('>');
                return Some(u.to_string());
            }
        }
    }
    None
}

impl<'a> Iterator for Paginator<'a> {
    type Item = Result<Value>;
    fn next(&mut self) -> Option<Self::Item> {
        if let Some(cap) = self.cap
            && cap != 0
            && self.emitted >= cap
        {
            return None;
        }
        // Loop, not `if`: a keyset page can legitimately hold zero visible
        // records (all hidden by row ACLs) without being the last page.
        while self.buffer.is_empty() && !self.finished {
            if let Err(e) = self.fetch_next_page() {
                self.finished = true;
                return Some(Err(e));
            }
        }
        match self.buffer.pop_front() {
            Some(v) => {
                self.emitted += 1;
                Some(Ok(v))
            }
            None => None,
        }
    }
}

fn transaction_id(resp: &Response) -> Option<String> {
    resp.headers()
        .get("X-Transaction-ID")
        .and_then(|v| v.to_str().ok())
        .map(ToString::to_string)
}

/// The cookie the AMB websocket actually authenticates with. Without it the
/// upgrade still succeeds and the Bayeux handshake still reports success — the
/// connection simply never delivers anything (see `crate::amb`).
pub const SESSION_COOKIE: &str = "JSESSIONID";

/// Pull the session cookies out of a response's `Set-Cookie` headers.
///
/// ServiceNow clears `glide_user`/`glide_user_session` by re-sending them *empty*
/// with `Max-Age=0`. Those tombstones must be dropped: echoing an empty value
/// back on the upgrade contributes nothing and, on some stacks, unsets the real
/// cookie. Only name/value survives — attributes (`Path`, `HttpOnly`, …) are
/// response-side directives and are not valid in a request `Cookie:` header.
fn collect_session_cookies(headers: &HeaderMap) -> Vec<(String, String)> {
    headers
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .filter_map(|raw| raw.split(';').next())
        .filter_map(|pair| pair.split_once('='))
        .map(|(name, value)| (name.trim().to_string(), value.trim().to_string()))
        .filter(|(_, value)| !value.is_empty())
        .collect()
}

fn from_http_text(status: StatusCode, tx: Option<String>, raw: &str) -> Error {
    let body: Option<Value> = serde_json::from_str(raw).ok();
    let (message, detail, sn_error) = body
        .as_ref()
        .and_then(|v| v.get("error"))
        .map(|err| {
            (
                err.get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("ServiceNow error")
                    .to_string(),
                err.get("detail")
                    .and_then(|d| d.as_str())
                    .map(ToString::to_string),
                Some(err.clone()),
            )
        })
        .unwrap_or_else(|| {
            let fallback_detail = if raw.trim().is_empty() {
                None
            } else {
                Some(truncate_body(raw, 500))
            };
            (format!("HTTP {status}"), fallback_detail, None)
        });
    match status.as_u16() {
        401 | 403 => Error::Auth {
            status: status.as_u16(),
            message,
            transaction_id: tx,
        },
        s => Error::Api {
            status: s,
            message,
            detail,
            transaction_id: tx,
            sn_error,
        },
    }
}

fn truncate_body(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars).collect();
        out.push('…');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DOWNLOAD_BUFFER_BYTES, DownloadError, SessionJar, collect_session_cookies,
        redact_token_json, stream_body,
    };
    use reqwest::header::{HeaderMap, HeaderValue, SET_COOKIE};
    use std::io::{self, Read, Write};

    fn headers(raw: &[&str]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for v in raw {
            h.append(SET_COOKIE, HeaderValue::from_str(v).unwrap());
        }
        h
    }

    #[test]
    fn session_cookies_keep_name_value_and_drop_attributes() {
        let h = headers(&[
            "JSESSIONID=ABC123; Path=/; HttpOnly",
            "glide_user_route=node42; Path=/; Secure; HttpOnly",
        ]);
        let jar = collect_session_cookies(&h);
        assert_eq!(
            jar,
            vec![
                ("JSESSIONID".to_string(), "ABC123".to_string()),
                ("glide_user_route".to_string(), "node42".to_string()),
            ]
        );
    }

    #[test]
    fn tombstone_cookies_are_dropped() {
        // ServiceNow clears these by re-sending them empty with Max-Age=0.
        // Forwarding an empty value would unset the real cookie on some stacks.
        let h = headers(&[
            "JSESSIONID=ABC123; Path=/; HttpOnly",
            "glide_user=; Max-Age=0; Expires=Thu, 01-Jan-1970 00:00:10 GMT; Path=/",
            "glide_user_session=; Max-Age=0; Path=/",
        ]);
        let jar = collect_session_cookies(&h);
        assert_eq!(jar.len(), 1, "only the live cookie survives: {jar:?}");
        assert_eq!(jar[0].0, "JSESSIONID");
    }

    #[test]
    fn cookie_value_containing_equals_is_preserved() {
        // Base64-ish session values can carry '='; only the FIRST '=' separates.
        let h = headers(&["glide_session_store=aGVsbG8=; Path=/"]);
        let jar = collect_session_cookies(&h);
        assert_eq!(jar[0].1, "aGVsbG8=");
    }

    #[test]
    fn session_jar_follows_rotation_and_drops_tombstones() {
        let jar = SessionJar::new(
            vec![
                ("JSESSIONID".into(), "OLD".into()),
                ("glide_user_route".into(), "r1".into()),
                ("glide_user".into(), "u".into()),
            ],
            None,
        );
        jar.absorb(&headers(&[
            "JSESSIONID=NEW; Path=/; HttpOnly",
            "glide_user=; Max-Age=0; Path=/",
            "glide_user_route=r1; Max-Age=-1",
            "glide_session_store=abc=; Path=/",
        ]));
        assert_eq!(
            jar.cookie_header(),
            "JSESSIONID=NEW; glide_session_store=abc="
        );
        assert!(jar.has_cookie("JSESSIONID"));
        assert!(!jar.has_cookie("glide_user"));
        // Debug names cookies but never prints a value.
        let dbg = format!("{jar:?}");
        assert!(dbg.contains("JSESSIONID") && !dbg.contains("NEW"), "{dbg}");
    }

    #[test]
    fn no_cookies_yields_empty_jar() {
        assert!(collect_session_cookies(&HeaderMap::new()).is_empty());
    }

    #[test]
    fn token_secrets_are_masked_but_metadata_stays_readable() {
        let body = r#"{"access_token":"AT_SECRET","refresh_token":"RT_SECRET","id_token":"ID_SECRET","token_type":"Bearer","expires_in":1800,"scope":"useraccount"}"#;
        let out = redact_token_json(body);

        // No secret value survives.
        assert!(!out.contains("AT_SECRET"), "access_token leaked: {out}");
        assert!(!out.contains("RT_SECRET"), "refresh_token leaked: {out}");
        assert!(!out.contains("ID_SECRET"), "id_token leaked: {out}");
        assert!(out.contains("****"), "expected mask marker: {out}");

        // Non-secret metadata remains legible for debugging.
        assert!(out.contains("\"token_type\":\"Bearer\""), "{out}");
        assert!(out.contains("\"expires_in\":1800"), "{out}");
        assert!(out.contains("\"scope\":\"useraccount\""), "{out}");
    }

    #[test]
    fn error_response_passes_through_without_masking() {
        // Token-endpoint errors carry no secret and are useful verbatim.
        let body = r#"{"error":"invalid_grant","error_description":"code expired"}"#;
        let out = redact_token_json(body);
        assert!(out.contains("invalid_grant"), "{out}");
        assert!(out.contains("code expired"), "{out}");
    }

    #[test]
    fn non_object_body_collapses_to_placeholder() {
        // An HTML error page (or any non-object) must not reach the log verbatim.
        let out = redact_token_json("<html>access_token=leaked</html>");
        assert_eq!(out, "<token response: redacted>");
        assert!(!out.contains("leaked"));
    }

    /// A reader that yields `total` bytes of a repeating pattern in chunks the
    /// caller cannot control, recording the largest buffer it was ever handed.
    struct PatternReader {
        remaining: usize,
        offset: u8,
        max_buf_seen: usize,
    }

    impl Read for PatternReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.max_buf_seen = self.max_buf_seen.max(buf.len());
            if self.remaining == 0 {
                return Ok(0);
            }
            // Short reads are legal and normal on a socket; hand back well under
            // the buffer so the loop cannot assume it fills every time.
            let n = buf.len().min(self.remaining).min(7919);
            for (i, slot) in buf.iter_mut().take(n).enumerate() {
                *slot = self.offset.wrapping_add(i as u8);
            }
            self.offset = self.offset.wrapping_add(n as u8);
            self.remaining -= n;
            Ok(n)
        }
    }

    fn run_stream(total: usize) -> (Vec<u8>, usize, u64) {
        let mut src = PatternReader {
            remaining: total,
            offset: 0,
            max_buf_seen: 0,
        };
        let mut sink = Vec::new();
        let mut buf = vec![0u8; DOWNLOAD_BUFFER_BYTES];
        let mut written = 0u64;
        let n = stream_body(&mut src, &mut sink, &mut buf, &mut written).unwrap();
        (sink, src.max_buf_seen, n)
    }

    #[test]
    fn streaming_never_reads_more_than_the_fixed_buffer() {
        // The claim under test is the whole point of the change: memory does not
        // track payload size. 4 MiB through a 64 KiB buffer, byte-exact.
        let total = 4 * 1024 * 1024;
        let (sink, max_buf_seen, n) = run_stream(total);
        assert_eq!(n, total as u64);
        assert_eq!(sink.len(), total);
        assert!(
            max_buf_seen <= DOWNLOAD_BUFFER_BYTES,
            "read buffer grew to {max_buf_seen}, past the {DOWNLOAD_BUFFER_BYTES}-byte bound"
        );
        // Contents survive the chunk boundaries, not just the length.
        assert!(sink.iter().enumerate().all(|(i, b)| *b == i as u8));
    }

    #[test]
    fn empty_body_streams_to_zero_bytes() {
        let (sink, _, n) = run_stream(0);
        assert_eq!(n, 0);
        assert!(sink.is_empty());
    }

    struct FailingReader;

    impl Read for FailingReader {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::ConnectionReset, "peer gone"))
        }
    }

    struct FailingWriter;

    impl Write for FailingWriter {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::StorageFull, "disk full"))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn source_and_sink_failures_stay_distinguishable() {
        let mut buf = vec![0u8; DOWNLOAD_BUFFER_BYTES];
        let mut written = 0u64;
        let err =
            stream_body(&mut FailingReader, &mut Vec::new(), &mut buf, &mut written).unwrap_err();
        assert!(matches!(err, DownloadError::Source(_)), "{err:?}");
        assert_eq!(written, 0);

        let mut src = PatternReader {
            remaining: 1024,
            offset: 0,
            max_buf_seen: 0,
        };
        let mut written = 0u64;
        let err = stream_body(&mut src, &mut FailingWriter, &mut buf, &mut written).unwrap_err();
        assert!(matches!(err, DownloadError::Sink(_)), "{err:?}");
        // Nothing the sink rejected may be counted as delivered.
        assert_eq!(written, 0);
    }

    #[test]
    fn interrupted_reads_resume_instead_of_failing() {
        struct InterruptOnce {
            done: bool,
            payload: Vec<u8>,
        }
        impl Read for InterruptOnce {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                if !self.done {
                    self.done = true;
                    return Err(io::Error::new(io::ErrorKind::Interrupted, "signal"));
                }
                let n = buf.len().min(self.payload.len());
                buf[..n].copy_from_slice(&self.payload[..n]);
                self.payload.drain(..n);
                Ok(n)
            }
        }
        let mut src = InterruptOnce {
            done: false,
            payload: b"hello".to_vec(),
        };
        let mut sink = Vec::new();
        let mut buf = vec![0u8; DOWNLOAD_BUFFER_BYTES];
        let mut written = 0u64;
        let n = stream_body(&mut src, &mut sink, &mut buf, &mut written).unwrap();
        assert_eq!(n, 5);
        assert_eq!(sink, b"hello");
    }
}
