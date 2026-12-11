# Local checks on Deandra

GitHub Actions is **off for now**: the plan has no Actions minutes left, so no
workflow runs on a push, a PR or a tag. Every workflow under `.github/workflows/`
can still be started by hand (Actions → Run workflow) once minutes are back.
Until then, checks and release builds run locally on **Deandra** (Arch / Omarchy).

## Until 0.1.0: component tests only

Until the MVP ships as 0.1.0, a pull request does **not** run the full workspace
checks below. It runs `cargo fmt --all --check` and the component and unit tests
of the crates it changed (for example `cargo test -p db-core`), pastes only the
summary lines into the PR, and logs any failure that also happens on `staging` in
issue #159 instead of fixing it. The full run below happens before cutting
0.1.0; stricter rules come after the MVP. See `AGENTS.md` section 4.

## Full checks (before cutting 0.1.0)

Run these from a clean checkout of the branch:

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
have no `.exe` until Actions is back.

## Turning Actions back on

Add the `push` / `pull_request` triggers back to `cargo-test.yml` and
`omarchy.yml` (git history has them), and update the `ENG.OPS.020.202.BLD` test,
which checks that no workflow starts on its own while Actions is off.
