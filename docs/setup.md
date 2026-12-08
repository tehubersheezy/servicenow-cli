# Installation and setup

This guide takes you from nothing to a working, authenticated `sn`. If you just want the
short version: install with Homebrew, run `sn init`, answer the prompts, done.

- [Installation](#installation)
- [First-time setup](#first-time-setup)
- [Profiles](#profiles)
- [Non-interactive setup (CI, containers, agents)](#non-interactive-setup-ci-containers-agents)
- [API key](#api-key)
- [External bearer token](#external-bearer-token)
- [OAuth / SSO](#oauth--sso)
  - [Quick start: the now-sdk's client](#quick-start-the-now-sdks-client-not-recommended-for-ongoing-use)
  - [Create an OAuth Application Registry entry](#create-an-oauth-application-registry-entry)
  - [Connect sn with your client ID](#connect-sn-with-your-client-id)
- [OAuth JWT bearer grant](#oauth-jwt-bearer-grant)
- [Configuration files](#configuration-files)
- [Environment variables](#environment-variables)
- [Proxy and TLS](#proxy-and-tls)

Every command, argument and flag is listed in the [command reference](reference/README.md).

## Installation

### Homebrew (macOS / Linux)

To install with Homebrew, run the following command:

```bash
brew install tehubersheezy/sn/sn
```

Alternatively, tap the repository first:

```bash
brew tap tehubersheezy/sn && brew install sn
```

To upgrade later, run the following command:

```bash
brew upgrade sn
```

### Shell installer (macOS / Linux)

To install with the shell installer, run the following command:

```bash
curl --proto '=https' --tlsv1.2 -LsSf \
    https://github.com/tehubersheezy/servicenow-cli/releases/latest/download/sn-installer.sh \
    | sh
```

### Windows (MSI or PowerShell)

Download `sn-x86_64-pc-windows-msvc.msi` (64-bit Intel/AMD) or `sn-aarch64-pc-windows-msvc.msi` (ARM64 — Surface Pro X, Copilot+ PCs) from the [latest release](https://github.com/tehubersheezy/servicenow-cli/releases/latest) and double-click.

For unattended, SCCM, or Intune deployment, run the following command:

```powershell
msiexec /i sn-x86_64-pc-windows-msvc.msi /qn
```

To install with PowerShell instead, run the following command:

```powershell
powershell -ExecutionPolicy ByPass -c "irm https://github.com/tehubersheezy/servicenow-cli/releases/latest/download/sn-installer.ps1 | iex"
```

### Pre-built binaries

Download from [Releases](https://github.com/tehubersheezy/servicenow-cli/releases): Linux (x86_64, ARM64), macOS (Intel, Apple Silicon), and Windows (x86_64, ARM64) — the latter as a portable `.zip` (no install) or `.msi` installer.

## First-time setup

`sn` supports **basic auth** (username + password) for most instances, **API keys**
(the platform's inbound REST API key, sent as the `x-sn-apikey` header), **OAuth / SSO**
for instances fronted by an external identity provider (Okta, Azure AD, ADFS), where the
password lives in the IdP and basic auth cannot work — including a secretless **JWT bearer
grant** for automation — and **external bearer tokens** that something other than `sn` issues.

For basic auth, use the [`sn init` command](reference/init.md) and answer the prompts:

```bash
sn init
```

The prompts and the result are similar to the following:

```text
Profile name [default]:
Instance (e.g. 'dev380385' or 'https://acme.service-now.com'): mycompany.service-now.com
Auth method (basic/oauth/apikey/token) [basic]:
Username: admin
Password: ********
profile 'default' saved and verified (mycompany.service-now.com).
'default' is now the default profile.
```

`sn init` checks the credentials against the instance, so a typo'd password fails during
setup. If verification fails, it restores the previous profile
configuration.

To verify the connection at any time, use the [`sn ping` command](reference/ping.md):

```bash
sn ping
```

## Profiles

A **profile** is a saved identity: instance + credentials + any proxy/TLS settings, under a
name. `sn init` creates one *and makes it the default*. Commands that connect to an
instance use that profile unless you select another with `--profile`.

To add more instances without disturbing your default, use the
[`sn profile add` command](reference/profile.md#sn-profile-add):

```bash
sn profile add prod --instance INSTANCE --username USERNAME --auth basic
```

Replace the following:

- *`INSTANCE`*: the instance, such as `prod.service-now.com`
- *`USERNAME`*: the account's username

The command prompts for the password. If you omit `--auth basic`, it prompts for the auth
method too. On a terminal, it asks for any field you don't pass. Off one, it fails naming
the flag instead; see
[Non-interactive setup](#non-interactive-setup-ci-containers-agents).

To run one command with the new profile, add the
[`--profile` global flag](reference/README.md#global-flags) (`-p prod` also works):

```bash
sn --profile prod table list incident --setlimit 5
```

To make it the default when you're ready, use the
[`sn profile use` command](reference/profile.md#sn-profile-use):

```bash
sn profile use prod
```

Profile selection is `--profile` *`NAME`* (`-p` *`NAME`*) > `default_profile` > a clear error.
There are no per-field overrides — no env var or flag substitutes a different password into
an existing profile. Change identity by rewriting the profile or selecting a different one.

## Non-interactive setup (CI, containers, agents)

The [`sn profile add` command](reference/profile.md#sn-profile-add) is built to be scripted.
It never prompts when stdin isn't a terminal — it fails naming the flag it needed — so it
cannot hang a pipeline. Pipe the password in with the `--password-stdin` flag rather than
passing `--password`, which is visible in `ps` output and shell history:

```bash
sn profile add ci --instance INSTANCE --username USERNAME \
    --password-stdin < PASSWORD_FILE
```

Replace the following:

- *`INSTANCE`*: the instance, such as `acme.service-now.com`
- *`USERNAME`*: the service account's username
- *`PASSWORD_FILE`*: a file that holds the password

The output is similar to the following:

```json
{"auth":"basic","default":false,"instance":"acme.service-now.com","next":"sn profile use ci",
 "ok":true,"profile":"ci","user":"svc-user","verified":true}
```

Keys come back sorted. `user` is the identity the instance resolved the credentials to — worth
asserting on in CI, since it catches a service account being silently swapped out.

By default it checks the credentials against the instance and **rolls back the profile
changes if verification fails**. Pass `--no-verify` to
register a profile without touching the network (air-gapped provisioning, or config management
that runs before the instance is reachable).

`"next"` appears only when there's something to do about it — above, that no default profile is
selected yet, so `ci` needs `sn profile use ci` or an explicit `--profile ci`.

`add` creates; it will not silently overwrite an identity you or a teammate may be relying on:

| | |
|---|---|
| profile already exists | exit 1 — pass `--force` to overwrite (proxy/TLS settings are rebuilt from that run's flags) |
| required flag missing, no TTY | exit 1, naming the flag |
| credentials rejected | exit 4, profile changes rolled back |
| `--non-interactive` | never prompt, even on a terminal — fail naming the flag |
| `--set-default` | also make it the default (otherwise `add` leaves it alone) |

## API key

For an instance with inbound REST API keys configured, store the key instead of a
username/password. Every request then carries it as the `x-sn-apikey` header — the
default auth parameter of the platform's API-key auth profile.

To create the profile interactively, use the [`sn init` command](reference/init.md) with
`--auth apikey`. It prompts for the key:

```bash
sn init --auth apikey --instance INSTANCE
```

Replace *`INSTANCE`* with the instance, such as `acme.service-now.com`.

For non-interactive setup, use the
[`sn profile add` command](reference/profile.md#sn-profile-add) and pipe the key in with the
`--api-key-stdin` flag:

```bash
sn profile add ci --instance INSTANCE --auth apikey \
    --api-key-stdin < API_KEY_FILE
```

Replace *`API_KEY_FILE`* with a file that holds the key.

The key is verified against the instance, and profile changes are rolled back if
verification fails. It lives in `credentials.toml` (`0600`); `sn profile show` reports
only whether one is stored, never the key itself.

**One-time admin setup** (if the instance has no key yet): **System Web Services →
API Access Policies → REST API Key → New** to generate the key, and make sure an
**inbound authentication profile** of type API Key (auth parameter `x-sn-apikey: Auth Header`)
is attached to the APIs you call via a REST API Access Policy.

## External bearer token

When something other than `sn` issues the token — an IdP minting ServiceNow-audience tokens
directly, a secrets broker, Vault, a cloud CLI — use `--auth token`. The token is sent as the
`Authorization` bearer token on every request. It comes from one of two places.

To have `sn` run a command whenever it needs a token, use the
[`sn profile add` command](reference/profile.md#sn-profile-add) with the `--token-command`
flag. `sn` runs the command through `sh -c`, or `cmd /C` on Windows:

```bash
sn profile add ci --instance INSTANCE --auth token \
    --token-command 'TOKEN_COMMAND'
```

Replace the following:

- *`INSTANCE`*: the instance, such as `acme.service-now.com`
- *`TOKEN_COMMAND`*: the command that prints the token, such as
  `vault read -field=token secret/servicenow/ci`

To store a static token in `credentials.toml` (`0600`) instead, pipe it in with the
`--token-stdin` flag:

```bash
sn profile add ci --instance INSTANCE --auth token --token-stdin < TOKEN_FILE
```

Replace *`TOKEN_FILE`* with a file that holds the token.

The command's stdout is the token: either the bare token on one line, or a JSON object with
`access_token` (also `accessToken` or `token`) and optionally an expiry — `expires_at` /
`expires_on` (Unix seconds) or `expires_in` (seconds from now). That reads the output of
`az account get-access-token -o json` and most brokers as-is. The command also sees
`SN_PROFILE` and `SN_INSTANCE` in its environment, so one script can serve several profiles.

**When the command runs again:** a token whose expiry the command stated is cached in
`credentials.toml` and reused until a minute before it expires. A token with no stated expiry
is never cached — the command runs on every `sn` invocation — because guessing a lifetime would
keep presenting a token its issuer may already have revoked. The
[`sn profile refresh` command](reference/profile.md#sn-profile-refresh) re-runs the command on
demand; the [`sn profile logout` command](reference/profile.md#sn-profile-logout) drops the
cache.

The output is treated as a secret: it is never logged, never quoted in an error, and never put
on anyone's command line. The command gets no stdin (there is nobody to answer a prompt) and
must finish within `--timeout` (default 30s). If it fails, `sn` exits 1 quoting the end of its
stderr. As with every auth type, `sn profile add` verifies the token against the instance before
saving the profile.

## OAuth / SSO

For browser login, `sn` uses the authorization-code flow with PKCE. You sign in through
ServiceNow in your browser, including your usual SSO provider if the instance uses one.
We recommend a dedicated OAuth **client ID** on the instance you want to connect to.
The following steps create one and configure `sn` to use it.

### Quick start: the now-sdk's client (not recommended for ongoing use)

If you leave out `--client-id`, `sn` falls back to the ServiceNow SDK's (`now-sdk`) public
OAuth client, `543e5655f77746a28228c6009a599dfb`, which instances ship as the
**ServiceNow SDK** OAuth entity. Its only registered redirect is `/sdk-oauth.do` on the
instance itself, so instead of returning to a local port, the browser shows a code that
you paste back into the terminal.

To log in with the SDK client, use the [`sn init` command](reference/init.md):

```bash
sn init --profile sso --auth oauth --instance INSTANCE
```

Replace *`INSTANCE`* with the instance, such as `acme.service-now.com`.

**We highly recommend creating your own client** with the steps below. The SDK client
belongs to `now-sdk`, not `sn`: an administrator can deactivate or change it for the
SDK's sake, and the instance's OAuth records can't tell your `sn` logins apart from SDK
logins. `sn init` and `sn profile add` both warn when a profile uses it. It only covers
browser login; `client_credentials` always needs your own client ID and secret.

### Create an OAuth Application Registry entry

This is a one-time setup on the ServiceNow instance. Ask your instance administrator to
do it if you don't have permission to manage OAuth applications. The ServiceNowDocs
Brazil documentation lists `oauth_admin` for Application Registry; the required role
and form layout can differ on older releases.

1. Sign in to the ServiceNow instance in your browser.
2. Open **All**, search for **Application Registry**, and select
   **System OAuth → Application Registry**.
3. Click **New**, then **Create an OAuth API endpoint for external clients**.
4. Fill in the form using the settings below.

| Field | Value for `sn` browser login |
|---|---|
| **Name** | A recognizable name, such as `sn CLI` |
| **Client ID** | Keep the value ServiceNow generates |
| **Redirect URL** | `http://localhost:8400/callback` |
| **Active** | Checked |
| **Public Client** | Checked, so the client can authenticate with PKCE without a client secret |
| **Client Secret** | Leave blank; `sn` doesn't need a secret for a public client, even if the form generates one |
| **Client Type**, if shown | **Integration as a User** |

5. Click **Submit** to save the entry.
6. Reopen it from the Application Registry list and copy the **Client ID** field.
   Use this value for `--client-id` in the next section. The record's `sys_id` and
   the Client Secret are different values.

The redirect URL is where the browser returns control to `sn` on your computer after
login. Use the exact URL above, including `http`, the port, and `/callback`. If you
choose another port, save that URL in the registry and pass the same URL to
`sn init --redirect-uri`. Run the CLI and browser on the same computer for this setup.

**If your instance uses Machine Identity Console:** the newer setup path is
**Machine Identity Console → Inbound integrations → New integration → OAuth - Authorization
code grant**. Set **Name of OAuth entity** and the required **Provider name** to a
recognizable value such as `sn CLI`, enter the same redirect URL, select **Active** and
**This is a public client**, then **Save** and copy the **Client ID**. Have your
administrator configure auth scopes and API access policies for the APIs you intend
to call. The account you sign in with still needs permission to read or change those
records.

These steps use the ServiceNowDocs repository's Brazil documentation for
[Application Registry](https://github.com/ServiceNow/ServiceNowDocs/blob/brazil/markdown/platform-security/authentication/t_CreateEndpointforExternalClients.md)
and the newer [authorization-code setup form](https://github.com/ServiceNow/ServiceNowDocs/blob/brazil/markdown/platform-security/authentication/configure-an-oauth-authorization-code-grant.md).
ServiceNow describes public clients and PKCE in its
[authorization-code grant overview](https://github.com/ServiceNow/ServiceNowDocs/blob/brazil/markdown/platform-security/authentication/authorization-code-grant.md).

### Connect sn with your client ID

To connect with your own client, use the [`sn init` command](reference/init.md):

```bash
sn init --profile sso --auth oauth \
    --instance INSTANCE \
    --client-id CLIENT_ID \
    --redirect-uri http://localhost:8400/callback
```

Replace the following:

- *`INSTANCE`*: the instance, such as `acme.service-now.com`
- *`CLIENT_ID`*: the Client ID that you copied from the registry entry

`sn init` opens the browser for login. Sign in as the user you want the CLI to act as,
then approve the request. The browser returns to the local callback, and `sn` caches
the tokens, verifies the connection, and makes `sso` your default profile. No client
secret is needed, and PKCE is enabled automatically.

To check the connection, use the [`sn ping` command](reference/ping.md):

```bash
sn --profile sso ping
```

To sign in again when you need to, use the
[`sn profile login` command](reference/profile.md#sn-profile-login):

```bash
sn --profile sso profile login
```

To add a profile without changing your default, use `sn profile add sso --auth oauth`
with the same instance, client ID, and redirect URI flags.

If login fails, check that the registry entry is active, the client ID belongs to the
same instance, the client is public, and the redirect URLs match exactly. If `sn`
can't bind port 8400, close the other login attempt or configure another port in both
places.

### OAuth without a browser

For server-to-server use, create a separate confidential client for the
`client_credentials` grant. This needs both a client ID and a client secret. In the
Application Registry workflow, the administrator must enable the client-credentials
system property and associate an **OAuth Application User** with the client. See
[ServiceNow's client-credentials setup](https://github.com/ServiceNow/ServiceNowDocs/blob/brazil/markdown/platform-security/authentication/client-credentials.md)
and [application-user instructions](https://github.com/ServiceNow/ServiceNowDocs/blob/brazil/markdown/platform-security/authentication/add-oauth-application-user.md),
including the REST API Auth Scope requirement.

To add the profile, use the [`sn profile add` command](reference/profile.md#sn-profile-add)
with `--grant client_credentials`:

```bash
sn profile add svc --auth oauth --instance INSTANCE \
    --grant client_credentials --client-id CLIENT_ID \
    --client-secret-stdin < CLIENT_SECRET_FILE
```

Replace *`CLIENT_SECRET_FILE`* with a file that holds the client secret.

This verifies the profile without a browser. `--client-secret-stdin` reads the secret
from the file instead of putting it in the command line.

To save an authorization-code profile on a machine without a browser, use
`sn profile add --no-verify` with the profile name and OAuth flags. That only saves the
configuration; it doesn't sign you in. You still need to complete `sn profile login`
with a browser that can reach the CLI's callback.

### Manage the session

After login, tokens refresh transparently. Manage the session with the
[`sn profile status`](reference/profile.md#sn-profile-status) (method + token expiry),
[`sn profile refresh`](reference/profile.md#sn-profile-refresh), and
[`sn profile logout`](reference/profile.md#sn-profile-logout) commands. The client ID and
redirect URI live in `config.toml`; the secret and tokens in `credentials.toml` (both files
are `0600`).

Use `--profile` *`NAME`* to select a profile for these commands, or run `sn ping` to check
the default profile's connection.

## OAuth JWT bearer grant

The JWT bearer grant (RFC 7523) is the headless OAuth option with no shared secret that grants
access on its own: `sn` signs a short-lived JWT with a **private key file** and trades it at
`/oauth_token.do` for an access token. Only the key file's path is stored in `sn`'s config.

To add a profile that uses the grant, use the
[`sn profile add` command](reference/profile.md#sn-profile-add) with `--grant jwt_bearer`:

```bash
sn profile add ci --auth oauth --grant jwt_bearer --instance INSTANCE \
    --client-id CLIENT_ID --client-secret-stdin \
    --jwt-key-file KEY_FILE --jwt-subject SUBJECT --jwt-kid KID \
    < CLIENT_SECRET_FILE
```

Replace the following:

- *`INSTANCE`*: the instance, such as `acme.service-now.com`
- *`CLIENT_ID`*: the client ID of the JWT endpoint
- *`KEY_FILE`*: the path to the private key, such as `~/.config/sn-keys/ci.pem`
- *`SUBJECT`*: the user the token acts as, such as `svc.integration`
- *`KID`*: the name of the verifier map entry, such as `ci-key`
- *`CLIENT_SECRET_FILE`*: a file that holds the client secret

The flags mean the following:

- `--jwt-key-file`: An unencrypted PEM private key: RSA (`BEGIN PRIVATE KEY` or
  `BEGIN RSA PRIVATE KEY`, at least 2048 bits) or EC P-256/P-384 (`BEGIN PRIVATE KEY`). Keep it
  `0600`. The algorithm defaults to RS256 for RSA and ES256/ES384 for EC; `--jwt-alg` picks
  RS384/RS512 instead.
- `--jwt-subject`: The `sub` claim: the user the token acts as, matched against the JWT
  endpoint's **User field** (e.g. `user_name` or `email`).
- `--jwt-kid`: The `kid` header naming the verifier map entry. Optional when the endpoint has a
  single verifier map.
- `--client-secret-stdin`: ServiceNow's JWT endpoints are confidential clients unless marked
  **Public Client**; for a public one, omit the secret.

Each assertion carries `iss` and `aud` set to the client ID, a five-minute `exp` and a fresh
`jti`, which is what the instance checks. ServiceNow issues no refresh token for this grant, so
`sn` mints a new access token from a new assertion whenever the cached one expires — no
`sn profile login` involved.

**One-time admin setup:** upload the key's X.509 certificate as a **Certificate** record
(`sys_certificate`, format PEM, type Trust Store Cert). Then **System OAuth → Application
Registry → New → "Create an OAuth JWT API endpoint for external clients"**: set the **User field**
to match your `--jwt-subject`, save, and add a **JWT Verifier Map** row pointing at the
certificate (its **Kid** is your `--jwt-kid`). The generated client ID and secret are what
`--client-id` and `--client-secret-stdin` take.

To make the key and certificate, run the following command:

```bash
openssl req -x509 -newkey rsa:2048 -nodes \
    -keyout ci.pem -out ci-cert.pem -days 365 -subj '/CN=sn-ci'
```

## Configuration files

Credentials use a two-file, AWS CLI-style split:

| File | Contains | Location (Linux) |
|---|---|---|
| `config.toml` | Instance URLs, default profile, non-secret OAuth config, `token_command`, JWT key path | `~/.config/sn/` |
| `credentials.toml` | Usernames, passwords, secrets, static tokens, cached tokens | `~/.config/sn/` |
| `.sn.lock` | Empty; the advisory lock serializing config writes | `~/.config/sn/` |
| `number_prefixes.toml` | Cache of record-number prefix → table answers from each instance's `sys_number` (`sn get NUMBER`); safe to delete | `~/.config/sn/` |

macOS uses `~/Library/Application Support/sn/` and Windows `%APPDATA%\sn\`.

**Both** files are written `0600` on Unix — `config.toml` too, since it names the
instances and OAuth clients you talk to. They are created at that mode rather
than chmod'd afterwards, so a new `credentials.toml` is never briefly readable
by anyone else, and a file an older release left at `0644` is repaired on the
next write. Writes go to a temporary file in the same directory and are renamed
into place, so a crash leaves the old file rather than half of the new one.

Because that write is a read-modify-write, it is serialized by an advisory lock
on the `.sn.lock` sidecar — parallel `sn` invocations can each add a profile
without losing one another's. If another process holds the lock for more than
10 seconds, the command fails (exit 1) naming the lock file instead of hanging.

Point `sn` at a different config directory (for testing or sandboxing) with `SN_CONFIG_DIR`.

## Environment variables

| Env var | Description |
|---|---|
| `SN_CONFIG_DIR` | Override the config directory. Points **directly** at the folder holding `config.toml` and `credentials.toml` (no `sn` subdirectory appended). Cross-platform; when unset, the platform-native location is used. |
| `SN_PROXY` | HTTP/HTTPS/SOCKS5 proxy URL |
| `SN_NO_PROXY` | Comma-separated hosts to bypass the proxy |
| `SN_INSECURE=1` | Disable TLS certificate verification |
| `SN_NO_POST_QUANTUM=1` | Offer only classical TLS key exchange |
| `SN_CA_CERT` | Path to a custom CA cert for ServiceNow |
| `SN_PROXY_CA_CERT` | Path to a custom CA cert for the proxy |

To route one command through a proxy, set `SN_PROXY` for it:

```bash
SN_PROXY=PROXY_URL sn table list incident
```

Replace *`PROXY_URL`* with the proxy URL, such as `http://proxy:8080`.

To skip certificate verification for one command, set `SN_INSECURE`:

```bash
SN_INSECURE=1 sn table list incident
```

There are deliberately no environment variables for credential values or profile selection — use profiles (`sn init`, `sn profile add`, `--profile`) instead. To keep a secret off the command line in a script, pipe it in with `sn profile add --password-stdin` / `--client-secret-stdin`.

## Proxy and TLS

To route through a proxy or adjust TLS for one invocation, use the
[global flags](reference/README.md#global-flags).

To route through a proxy, add the `--proxy` flag:

```bash
sn --proxy PROXY_URL table list incident
```

Replace *`PROXY_URL`* with the proxy URL, such as `http://proxy.corp:8080` or
`socks5://proxy:1080`.

To bypass a configured proxy for one call, add the `--no-proxy` flag:

```bash
sn --no-proxy table list incident
```

To skip certificate verification for development or self-signed certificates, add the
`--insecure` flag:

```bash
sn --insecure table list incident
```

To trust a custom CA certificate, add the `--ca-cert` flag:

```bash
sn --ca-cert CA_CERT_FILE table list incident
```

Replace *`CA_CERT_FILE`* with the path to the certificate, such as `/path/to/ca.pem`.

Any of these can live in a profile — non-secrets in `config.toml`, proxy credentials in `credentials.toml`:

```toml
# config.toml
[profiles.dev]
instance = "dev.example.com"
proxy = "http://proxy.corp:8080"
no_proxy = "localhost,127.0.0.1"
insecure = false
ca_cert = "/etc/ssl/custom-ca.pem"
proxy_ca_cert = "/etc/ssl/proxy-ca.pem"

# credentials.toml
[profiles.dev]
proxy_username = "proxy-user"
proxy_password = "proxy-pass"
```

For proxy and CA settings, precedence is: CLI flag > environment variable > profile config.

TLS verification is disabled if **any** of `--insecure`, `SN_INSECURE=1`, or the profile's
`insecure = true` enables it. There is no per-command flag to override an insecure
profile; rewrite the profile to re-enable verification, and clear any environment override.

TLS connections offer the post-quantum hybrid key exchange `X25519MLKEM768` first and fall
back to a classical one when the server does not support it. If a TLS-inspecting proxy
rejects the larger handshake, turn it off with `SN_NO_POST_QUANTUM=1` or
`no_post_quantum = true` in the profile's `config.toml` entry. There is no flag for it.

Passing `--proxy`, `--insecure`, `--ca-cert`, or `--proxy-ca-cert` to `sn init` or
`sn profile add` saves it in the profile. The
[`sn profile show`](reference/profile.md#sn-profile-show) and
[`sn profile list`](reference/profile.md#sn-profile-list) commands report
what's stored: `insecure` always, plus `proxy`, `no_proxy`, `ca_cert`, and `proxy_ca_cert`
when set, with any password in the proxy URL masked. `sn profile add` and `sn init` treat a
flag you leave out differently:

- **`sn profile add --force`** rebuilds these settings from the flags you pass, so
  re-adding without `--insecure` turns verification back on. It also drops a stored proxy
  unless you pass `--proxy` again. `no_proxy` has no flag and is kept.
- **`sn init`** updates in place: a flag you leave out keeps its stored value, and
  `--no-proxy` clears a stored proxy.
