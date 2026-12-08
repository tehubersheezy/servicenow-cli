---
paths:
  - ".github/**"
  - "dist-workspace.toml"
  - "deny.toml"
  - "wix/**"
  - "fuzz/**"
---

# CI/CD workflows

- `ci.yml` — fmt + clippy + test on ubuntu/macos/windows (PRs + pushes to main).
- `release-targets.yml` — builds all six release targets with `--profile dist` on the runners `dist-workspace.toml` assigns, on PRs touching `Cargo.toml`, `Cargo.lock` or `dist-workspace.toml` (+ manual). `ci.yml` tests only three of them; Linux ARM, macOS Intel and Windows ARM were otherwise first built at tag time. Plain `cargo build`, not `dist build`, so it proves compile and link per target, not packaging. It runs the same `rustup update stable` step as `release.yml`: `rust-toolchain.toml`'s `stable` resolves to whatever the runner image shipped, and v0.18.0's first tag failed on macos-15-intel (image had 1.98, `Cargo.toml` required 1.100) while this workflow, then on a toolchain action, had passed.
- `security.yml` — `cargo audit` (RustSec) + `cargo deny check all` (license/source/banned-crate policy in `deny.toml`); on dep changes + daily 06:00 UTC.
- `lockfile-refresh.yml` — weekly (Mon 05:00 UTC) + manual `cargo update`; force-pushes a rolling `bot/lockfile-refresh` branch, opens/updates its PR, then **approves the PR's own parked runs**. Three measured facts carry the design: `pull_request` runs for a `GITHUB_TOKEN`-created PR fire but park as `action_required` (jobless, context-less; kin to the suppression that kills attach-provenance's release trigger); rulesets evaluate **PR-associated check suites, not commit check runs**, so dispatching CI at the branch greens the SHA while the merge stays "base branch policy prohibits the merge" — approval of the parked runs is the only unblock; and `GITHUB_TOKEN` *may* approve the runs its own PR parked, given `actions: write` plus the repo setting "Allow GitHub Actions to create and approve pull requests" (enabled 2026-08-31, `default_workflow_permissions` still `read`; without it `gh pr create` fails even with `pull-requests: write`). Bot PR #98 proved the PR reaches CLEAN with no human, but CLEAN isn't merged: until 2026-10-20 a human still had to merge, so Security stayed red 09-15→21 and 10-01→20 (#105 sat green for three weeks). The last step now runs `gh pr merge --auto --squash` (repo "Allow auto-merge" enabled 2026-10-20); a `GITHUB_TOKEN` merge fires no push workflows, so the next daily Security run is the first check of the merged lockfile. Exists because Dependabot reaches neither lockfile-only transitive deps nor yanks (not advisories) — a yanked crate otherwise leaves the daily Security run red until a human runs `cargo update` (chacha20 0.10.1, 2026-08-28). A red Security run midweek: `gh workflow run lockfile-refresh.yml`.
- `scorecard.yml` — OSSF Scorecard; weekly + push to main; publishes to scorecard.dev.
- `release.yml` — cargo-dist on `v*` tag: builds {x86_64,aarch64}-{linux,macos,windows}, shell/PowerShell/MSI installers, Homebrew formula, and signed provenance attestations (`gh attestation verify`); auto-publishes the formula to `tehubersheezy/homebrew-sn` via `HOMEBREW_TAP_TOKEN`.
- `release-guard.yml` — hooks `Release` via `workflow_run`, so it still runs when every job inside skipped. Fails if any release job was **skipped**, if the tag published fewer than 20 assets, or if the Homebrew formula version doesn't match the tag. Exists because a green `Release` does *not* mean anything shipped (see below).
- `mask-check.yml` — **run before tagging** (`gh workflow run mask-check.yml`). Preflight that pushes the top CHANGELOG section through a job output, the exact path that breaks, and names the offending line if it would be withheld.
- CodeQL runs via GitHub's **default setup** (rust + actions, PRs + pushes + weekly) — deliberately no codeql.yml: default setup rejects SARIF from advanced-setup workflows, so a workflow file here can never upload.
- `fuzz.yml` — cargo-fuzz (nightly), weekly + on PRs touching `fuzz/`; five bounded minutes per target. The `fuzz/` crate has its own `[workspace]` so tests/clippy/dist never build it; `record_ref`'s parse fns are `pub` solely for it.
- `attach-provenance.yml` — pulls each asset's attestation bundle from the store and uploads the DSSE envelopes as `sn-<tag>-provenance.intoto.jsonl`. **Run it manually after every release**: `gh workflow run attach-provenance.yml -f tag=<tag>`. Its `release: published` trigger never fires — release.yml publishes with its own `GITHUB_TOKEN`, whose events GitHub suppresses (measured: zero runs across v0.13.0/v0.13.1; both needed the manual step). A separate workflow on purpose: release.yml is dist-generated and `dist generate` would drop an added step. Scanners (Scorecard's Signed-Releases) only read release *assets*; `gh attestation verify` reads the store — this serves both.
- Config: `dist-workspace.toml` (cargo-dist), `wix/main.wxs` (MSI template; stable GUIDs in `[package.metadata.wix]` of `Cargo.toml`), `.github/dependabot.yml` (weekly grouped dep PRs for cargo + github-actions).
- **Actions are pinned by commit SHA** (with a `# vX.Y.Z` trailing comment Dependabot keeps current). `release.yml` is hand-edited on top of the dist output — SHA pins, job-scoped token permissions (top-level `contents: read`, write only on `plan`/`host`), and hash-verified installer downloads instead of `curl | sh` — under `allow-dirty = ["ci"]` in `dist-workspace.toml`. **A future `dist generate` reverts all of it**; re-apply (the diff is small and self-describing) before tagging. `dtolnay/rust-toolchain` pinned by SHA no longer reads the toolchain off the ref name, so every use passes `toolchain:` explicitly.

## Release profile

`[profile.release]` is `lto = "fat"`, `opt-level = "z"`, `codegen-units = 1`, `strip = true`; `[profile.dist]` inherits it and must not re-pin `lto` to something else. Measured 2026-12-08 on aarch64-apple-darwin, rustc 1.100.1, stripped sizes of the same source:

| Profile | Size |
|---|---|
| thin LTO, `opt-level = 3` (the old profile) | 8,788,480 |
| fat LTO | 8,005,088 |
| `opt-level = "s"` | 7,509,072 |
| `opt-level = "z"` | 6,204,464 |
| fat + `"s"` | 5,777,888 |
| **fat + `"z"`** | **4,406,560** |
| `panic = "abort"` alone | 7,364,128 |
| fat + `"s"` + `panic = "abort"` | 4,802,688 |

Dropping `ring`, `sha2`, `getrandom` 0.2 and `is-terminal` took fat + `"z"` to 4,191,424; reqwest's `gzip` feature added 33 KB back (4,224,592).

- **Speed was not traded away, because there was none to trade.** A 10,000-row `--all` pull is ~80 s wall with 0.56–0.62 s of user CPU on either profile; `sn introspect`, the heaviest local command, went from 9 ms to 11 ms.
- **`panic` stays on unwind.** Abort is worth another ~17%, but `sn impersonate` ends its session from `EndOnDrop`, and nothing else can end it (the cookies live only in memory). Adopting abort needs a panic hook that does that teardown first.
- By symbol, the old binary was roughly a quarter aws-lc (the cost of post-quantum TLS), a quarter `sn` itself, then rustls (0.5 MB), clap (0.5 MB) and the whole reqwest/hyper/tokio stack (0.6 MB). `webbrowser` and `comfy-table` are under 60 KB each.
