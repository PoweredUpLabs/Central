# Checks: GitHub Actions and local runs

GitHub Actions is **on again** since the repo went public (December 11, 2026).
The workflows under `.github/workflows/` share the work like this
(`ENG.OPS.020.202.BLD`):

| Workflow | Starts on | Runs |
|---|---|---|
| `pr-checks.yml` (*PR checks (changed crates)*) | every PR into `staging` | `cargo fmt --all --check`, the repo gate tests (`db-core` `eng_ops_010_101`, `eng_ops_020`, `eng_ops_080`), and the tests of the crates the PR changed (`scripts/ci/changed-crates.sh`) |
| `cargo-test.yml` (*Cargo test (workspace)*) | every push to `staging`, nightly, by hand | the full suite: fmt, licences, every crate's tests and the central-shell UI tests, in two jobs (engines, shell) |
| `omarchy.yml` | Mondays, `v*` stamp tags, by hand | the full suite inside Arch Linux, then a draft release for a stamp |
| `win11-shell.yml` | `v*` stamp tags, by hand | the Windows 11 build |
| `linux-release.yml` | by hand | the draft release with every platform's files |

Linux runners are free for a public repo. To keep runs short, every workflow
caches Cargo, a newer push cancels the run it replaces, and PRs test only what
they changed. GitHub runs a schedule only from the default branch (`main`), so the
nightly and Monday runs start once these files reach `main`; they then test
`staging`.

When a run fails, its job summary lists only the failing tests and their error
output (or the first compile errors). Tests listed in
`.github/omarchy-known-failures.txt` may fail; any other failure fails the run.
An agent picks up a **failed** `staging` run from that summary; nobody runs the
full suite just to look for failures.

## Until 0.1.0: component tests only

Until the MVP ships as 0.1.0, a pull request does **not** run the full workspace
checks below. It runs `cargo fmt --all --check` and the component and unit tests
of the crates it changed (for example `cargo test -p db-core`), pastes only the
summary lines into the PR, and logs any failure that also happens on `staging` in
issue #159 instead of fixing it. `pr-checks.yml` runs the same set again on the
PR, and `cargo-test.yml` runs the full suite once the PR is merged. Stricter rules
come after the MVP. See `AGENTS.md` section 4.

## Full checks by hand

`cargo-test.yml` runs these on every push to `staging`. To run them on your own
machine (Deandra, or any Linux box with the Slint libraries), from a clean
checkout of the branch:

```bash
cargo fmt --all --check

# Engines, then the shell (the same split as cargo-test.yml and omarchy.yml).
# Only tests listed in .github/omarchy-known-failures.txt may fail (none right now).
SLINT_EMIT_DEBUG_INFO=1 scripts/ci/cargo-test-known-failures.sh \
  .github/omarchy-known-failures.txt -- --workspace --exclude central-shell --all-targets
SLINT_EMIT_DEBUG_INFO=1 scripts/ci/cargo-test-known-failures.sh \
  .github/omarchy-known-failures.txt -- -p central-shell --all-targets

# Licence audit (needs: cargo install cargo-deny --locked)
cargo deny check licenses
```

A check passes when the known-failures script prints `no new failures`. If it
says a listed test passes now, remove that line from the list.

## Release builds

Tagged builds come from `scripts/release.sh` on Deandra, as
[`../releases.md`](../releases.md) describes:

```bash
scripts/release.sh v26.12.03b1            # build, pacman package, draft release
scripts/release.sh v26.12.03b1 --dry-run  # build and package, upload nothing
```

The Windows 11 exe needs Windows or GitHub Actions, so releases cut on Deandra
have no `.exe`; `linux-release.yml` builds one.
