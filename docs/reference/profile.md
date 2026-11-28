<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn profile

Manage profiles and their auth sessions.

**Commands**

- [`sn profile add`](#sn-profile-add): Add a profile. Leaves the default profile alone (see `sn profile use`).
- [`sn profile list`](#sn-profile-list): List every configured profile.
- [`sn profile show`](#sn-profile-show): Show one profile's settings (secrets redacted).
- [`sn profile remove`](#sn-profile-remove): Delete a profile and its stored credentials.
- [`sn profile use`](#sn-profile-use): Make a profile the default for subsequent commands.
- [`sn profile login`](#sn-profile-login): Run the OAuth flow for the selected (already-configured) profile and cache tokens.
- [`sn profile logout`](#sn-profile-logout): Discard the profile's cached OAuth tokens (or cached token_command result).
- [`sn profile status`](#sn-profile-status): Show the resolved auth method and token status for a profile.
- [`sn profile refresh`](#sn-profile-refresh): Force an OAuth token refresh (or re-run the token_command) now.

## sn profile add

Add a profile. Leaves the default profile alone (see `sn profile use`).

```text
sn profile add [NAME] [--instance INSTANCE] [--auth AUTH] \
    [--username USERNAME] [--password PASSWORD | --password-stdin] \
    [--api-key API_KEY | --api-key-stdin] \
    [--token-command COMMAND | --token TOKEN | --token-stdin] \
    [--client-id CLIENT_ID] \
    [--client-secret CLIENT_SECRET | --client-secret-stdin] \
    [--redirect-uri URL] [--grant GRANT] [--jwt-key-file PATH] \
    [--jwt-subject SUBJECT] [--jwt-kid KID] [--jwt-alg JWT_ALG] [--no-pkce] \
    [--force] [--no-verify] [--set-default] [--non-interactive] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `NAME`: Profile name. Falls back to `--profile`; prompted when interactive.

**Flags**

- `--instance INSTANCE`: Instance: short name (`dev380385`) or full URL.
- `--auth AUTH`: Authentication method: `basic` (username/password), `oauth` (SSO / OAuth 2.0), `apikey` (REST API key), or `token` (an externally issued bearer token, stored or fetched by --token-command).

  - `basic`: HTTP Basic with a stored username/password.
  - `oauth`: OAuth 2.0 bearer token (Authorization Code for SSO, or Client Credentials).
  - `apikey`: ServiceNow REST API key, sent as the `x-sn-apikey` request header.
  - `token`: An externally issued bearer token: stored as-is in `credentials.toml`, or fetched by running the profile's `token_command`.
- `--username USERNAME`: Username (basic auth only).
- `--password PASSWORD`: Password (basic auth only). Visible in `ps` output and shell history — prefer `--password-stdin`. Can't be combined with `--password-stdin`.
- `--password-stdin`: Read the password from stdin (basic auth only). Can't be combined with `--password`, `--api-key-stdin`, `--token-stdin`, `--client-secret-stdin`.
- `--api-key API_KEY`: REST API key (apikey auth only). Visible in `ps` output and shell history — prefer `--api-key-stdin`. Can't be combined with `--api-key-stdin`.
- `--api-key-stdin`: Read the REST API key from stdin (apikey auth only). Can't be combined with `--password-stdin`, `--api-key`, `--token-stdin`, `--client-secret-stdin`.
- `--token-command COMMAND`: Command whose stdout is the bearer token, run through the shell on demand (token auth only). Its output may be the bare token or JSON with `access_token` and `expires_in`/`expires_at`; the token is cached only when an expiry is given, otherwise the command runs on every call. Can't be combined with `--token`, `--token-stdin`.
- `--token TOKEN`: Static bearer token (token auth only). Visible in `ps` output and shell history — prefer `--token-stdin` or `--token-command`. Can't be combined with `--token-command`, `--token-stdin`.
- `--token-stdin`: Read a static bearer token from stdin (token auth only). Can't be combined with `--password-stdin`, `--api-key-stdin`, `--token-command`, `--token`, `--client-secret-stdin`.
- `--client-id CLIENT_ID`: OAuth client_id (oauth only). Defaults, for authorization_code, to the ServiceNow SDK's (now-sdk) public client 543e5655f77746a28228c6009a599dfb; registering your own OAuth client is highly advised.
- `--client-secret CLIENT_SECRET`: OAuth client secret (oauth confidential clients). Visible in `ps` output and shell history — prefer `--client-secret-stdin`. Can't be combined with `--client-secret-stdin`.
- `--client-secret-stdin`: Read the OAuth client secret from stdin. Can't be combined with `--password-stdin`, `--api-key-stdin`, `--token-stdin`, `--client-secret`.
- `--redirect-uri URL`: OAuth redirect URI (oauth only). Defaults to /sdk-oauth.do for the SDK client (paste the code back), else http://localhost:8400/callback.
- `--grant GRANT`: OAuth grant: authorization_code (SSO, default), client_credentials, or jwt_bearer (sign a JWT with a local private key; no browser). Values: `authorization_code`, `client_credentials`, `jwt_bearer`.
- `--jwt-key-file PATH`: PEM private key that signs the JWT assertion (jwt_bearer only). Its certificate must be in the instance's JWT verifier map. The path is stored; the key stays where it is.
- `--jwt-subject SUBJECT`: JWT `sub` claim (jwt_bearer only): the user the token acts as, matched against the JWT endpoint's User field (e.g. a user_name or email).
- `--jwt-kid KID`: JWT `kid` header naming the instance's verifier map entry (jwt_bearer only).
- `--jwt-alg JWT_ALG`: JWT signing algorithm (jwt_bearer only). Defaults to RS256 for an RSA key, ES256/ES384 for a P-256/P-384 key. Values: `RS256`, `RS384`, `RS512`, `ES256`, `ES384`.
- `--no-pkce`: Disable PKCE for the authorization-code flow.
- `--force`: Overwrite the profile if it already exists. Its proxy/TLS settings are rebuilt from this invocation's flags, so leaving out `--insecure` clears it.
- `--no-verify`: Save without checking the credentials against the instance.
- `--set-default`: Also make this the default profile.
- `--non-interactive`: Never prompt; fail naming the missing flag instead.

## sn profile list

List every configured profile.

```text
sn profile list [GLOBAL_FLAG ...]
```

## sn profile show

Show one profile's settings (secrets redacted).

```text
sn profile show [NAME] [GLOBAL_FLAG ...]
```

**Arguments**

- `NAME`: Profile to show; defaults to the selected profile.

## sn profile remove

Delete a profile and its stored credentials.

```text
sn profile remove NAME [--yes] [GLOBAL_FLAG ...]
```

**Arguments**

- `NAME`: Profile to remove.

**Flags**

- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).

## sn profile use

Make a profile the default for subsequent commands.

```text
sn profile use NAME [GLOBAL_FLAG ...]
```

**Arguments**

- `NAME`: Profile to make default.

## sn profile login

Run the OAuth flow for the selected (already-configured) profile and cache tokens.

```text
sn profile login [GLOBAL_FLAG ...]
```

## sn profile logout

Discard the profile's cached OAuth tokens (or cached token_command result).

```text
sn profile logout [GLOBAL_FLAG ...]
```

## sn profile status

Show the resolved auth method and token status for a profile.

```text
sn profile status [GLOBAL_FLAG ...]
```

## sn profile refresh

Force an OAuth token refresh (or re-run the token_command) now.

```text
sn profile refresh [GLOBAL_FLAG ...]
```

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
