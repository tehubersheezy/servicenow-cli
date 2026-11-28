<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn init

Create or update a profile interactively.

```text
sn init [--profile PROFILE] [--instance INSTANCE] [--auth AUTH] \
    [--username USERNAME] [--password PASSWORD] [--api-key API_KEY] \
    [--token-command COMMAND | --token TOKEN] [--client-id CLIENT_ID] \
    [--client-secret CLIENT_SECRET] [--redirect-uri URL] [--grant GRANT] \
    [--jwt-key-file PATH] [--jwt-subject SUBJECT] [--jwt-kid KID] \
    [--jwt-alg JWT_ALG] [--no-pkce] [GLOBAL_FLAG ...]
```

**Flags**

- `--profile PROFILE`: Profile name to create or update (default: "default").
- `--instance INSTANCE`: Instance: short name (`dev380385`) or full URL.
- `--auth AUTH`: Authentication method: `basic` (username/password), `oauth` (SSO / OAuth 2.0), `apikey` (REST API key), or `token` (an externally issued bearer token, stored or fetched by --token-command).

  - `basic`: HTTP Basic with a stored username/password.
  - `oauth`: OAuth 2.0 bearer token (Authorization Code for SSO, or Client Credentials).
  - `apikey`: ServiceNow REST API key, sent as the `x-sn-apikey` request header.
  - `token`: An externally issued bearer token: stored as-is in `credentials.toml`, or fetched by running the profile's `token_command`.
- `--username USERNAME`: Username (basic auth only).
- `--password PASSWORD`: Password (basic auth only). Convenience flag; prefer the interactive prompt — `--password` is visible in `ps` output and shell history.
- `--api-key API_KEY`: REST API key (apikey auth only). Convenience flag; prefer the interactive prompt — `--api-key` is visible in `ps` output and shell history.
- `--token-command COMMAND`: Command whose stdout is the bearer token, run through the shell on demand (token auth only). Its output may be the bare token or JSON with `access_token` and `expires_in`/`expires_at`; the token is cached only when an expiry is given, otherwise the command runs on every call. Can't be combined with `--token`.
- `--token TOKEN`: Static bearer token (token auth only). Convenience flag; prefer the interactive prompt or `--token-command` — `--token` is visible in `ps` output and shell history. Can't be combined with `--token-command`.
- `--client-id CLIENT_ID`: OAuth client_id (oauth only). Defaults, for authorization_code, to the ServiceNow SDK's (now-sdk) public client 543e5655f77746a28228c6009a599dfb; registering your own OAuth client is highly advised.
- `--client-secret CLIENT_SECRET`: OAuth client secret (oauth confidential clients).
- `--redirect-uri URL`: OAuth redirect URI (oauth only). Defaults to /sdk-oauth.do for the SDK client (paste the code back), else http://localhost:8400/callback.
- `--grant GRANT`: OAuth grant: authorization_code (SSO, default), client_credentials, or jwt_bearer (sign a JWT with a local private key; no browser). Values: `authorization_code`, `client_credentials`, `jwt_bearer`.
- `--jwt-key-file PATH`: PEM private key that signs the JWT assertion (jwt_bearer only). Its certificate must be in the instance's JWT verifier map. The path is stored; the key stays where it is.
- `--jwt-subject SUBJECT`: JWT `sub` claim (jwt_bearer only): the user the token acts as, matched against the JWT endpoint's User field (e.g. a user_name or email).
- `--jwt-kid KID`: JWT `kid` header naming the instance's verifier map entry (jwt_bearer only).
- `--jwt-alg JWT_ALG`: JWT signing algorithm (jwt_bearer only). Defaults to RS256 for an RSA key, ES256/ES384 for a P-256/P-384 key. Values: `RS256`, `RS384`, `RS512`, `ES256`, `ES384`.
- `--no-pkce`: Disable PKCE for the authorization-code flow.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
