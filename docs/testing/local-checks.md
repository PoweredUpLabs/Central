# Local checks

GitHub Actions is deprecated for checks and builds (Powerline, 2026-12-31).
It ran out of minutes, and 63 runs sat queued since December 11. All testing and
compiling runs locally. The workflows `cargo-test.yml`, `omarchy.yml`,
`linux-release.yml` and `win11-shell.yml` are retained for reference but are
disabled in GitHub settings and declare only `workflow_dispatch`. Do not start
them. The GitHub-managed `pages-build-deployment` workflow stays enabled because
it publishes the website.

## PR gate

A PR passes when **Lattice QA** passes it and the agent has pasted its local test
summary into the PR. GitHub checks do not test or build anything. The one
exception to the deprecation is `branch-flow.yml`: `dev` accepts PRs only from a
batch branch (`VYY.MM.DD.BX`), and `staging` only from `dev`.

## Machines

- **Deandra** (Arch / Omarchy): Linux checks, the Arch package, and the Debian /
  Ubuntu `.deb` package built in an Ubuntu 22.04 container.
- **Cara** (Windows 11, in Git Bash): Windows builds and tests. Boot Cara on
  demand when Windows work is needed.
- `scripts/release.sh` can also cross-build Windows on Deandra with `cargo-xwin`.
  Run the Windows cross-build sequentially with the other cargo jobs on Deandra.

## RAM rules

- Run **one cargo job per machine at a time**. Never run parallel compiles,
  including across agents, terminals or containers. Wait for each command to
  finish before starting the next, and check that nobody else is compiling on
  that machine before you start.
- Use `CARGO_BUILD_JOBS=2`.
- For tests, set `CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_PROFILE_TEST_DEBUG=0`,
  and pass `--test-threads=2`. `RUST_TEST_THREADS=2` applies the same limit to
  wrapper scripts.
- Split test runs: first the engines, then `central-shell`. When memory is tight,
  run single `--test` targets.
- Start the Ubuntu 22.04 container for the `.deb` with `podman run --memory=6g ...`
  or `docker run --memory=6g ...` (pass the same environment variables into the
  container with `-e`).
- On Windows (Cara, Git Bash), pass `-j 2` to cargo and close VS Code language
  servers during release builds.

Set these in the shell before testing, on Linux or on Windows in Git Bash:

```bash
export CARGO_BUILD_JOBS=2
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
export RUST_TEST_THREADS=2

# One crate at a time. Example: only the db-core crate.
cargo test -p db-core -- --test-threads=2

# Or test central-shell separately.
cargo test -p central-shell -- --test-threads=2

# When memory is tight, single test targets:
cargo test -p central-shell --test cvs_blk -- --test-threads=2

# Windows:
cargo test -j 2 -p central-shell --test cvs_blk -- --test-threads=2
```

## If it runs out of memory

1. Wait until the failed cargo process and its compilers have exited.
   Make sure no other compile is running on that machine.
2. Drop to one build job and run single targets, one at a time:

```bash
export CARGO_BUILD_JOBS=1
cargo test -j 1 -p db-core --test dev_ops_020 -- --test-threads=1
cargo test -j 1 -p central-shell --test cvs_blk -- --test-threads=1
```

3. Close other heavy apps if memory is still tight. For a release build, reduce
   cargo to one job with `CARGO_BUILD_JOBS=1` or `-j 1` as well. Restore
   `CARGO_BUILD_JOBS=2` only after memory is no longer tight.

## Until 0.1.0: component tests only (local-only)

Until the MVP ships as 0.1.0, a pull request does **not** run the full workspace
checks below. It runs `cargo fmt --all --check` and the component and unit tests
of the crates it changed (for example `cargo test -p db-core -- --test-threads=2`),
pastes only the summary lines into the PR, and logs any failure that also happens
on `staging` in issue #159 instead of fixing it. The full run below happens before
cutting 0.1.0; stricter rules come after the MVP. See [`../rules/agent-guide.md`](../rules/agent-guide.md) §4.

## Full checks (before cutting 0.1.0; local-only)

Run these from a clean checkout of the branch, with the test environment above
exported. Wait for each command to finish before starting the next.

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

## Windows (Cara, Git Bash; local-only)

These are the commands from the deprecated [`win11-shell.yml`](../../.github/workflows/win11-shell.yml).
Run them on Cara in Git Bash from the repository root, one at a time, waiting for
each to finish before starting the next. Use the Rust toolchain pinned in
`rust-toolchain.toml`.

```bash
export CARGO_BUILD_JOBS=2
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
export RUST_TEST_THREADS=2

# ui-bridge and central-shell tests
SLINT_EMIT_DEBUG_INFO=1 cargo test -p ui-bridge -p central-shell

# Release build: only with Powerline's go-ahead. Close VS Code language servers first.
cargo build --release -p central-shell
```

The exported `CARGO_BUILD_JOBS=2` and `RUST_TEST_THREADS=2` apply the RAM limits.
To limit memory further, split the test run:

```bash
SLINT_EMIT_DEBUG_INFO=1 cargo test -j 2 -p ui-bridge -- --test-threads=2
SLINT_EMIT_DEBUG_INFO=1 cargo test -j 2 -p central-shell -- --test-threads=2
```

The release binary is `target/release/central-shell.exe`.

## Release builds (local-only)

Tagged builds come from `scripts/release.sh` locally on Deandra (Linux) and/or
Cara (Windows 11, in Git Bash), as [`../releases.md`](../releases.md) describes.

Release builds need Powerline's go-ahead. Export `CARGO_BUILD_JOBS=2` first (or
`CARGO_BUILD_JOBS=1` if memory is tight). On Windows, pass `-j 2` to cargo commands
and close VS Code language servers. Use a fresh build stamp instead of the example
below.

```bash
# Single Linux host (builds Linux + pacman + Windows via cargo-xwin + makensis, verifies, drafts):
scripts/release.sh v26.12.11b1
scripts/release.sh v26.12.11b1 --dry-run  # build, package and verify, upload nothing

# Split-host flow (Linux host, then Windows 11 host in Git Bash at the same commit):
scripts/release.sh v26.12.11b1 --no-windows
# Windows: builds then auto-uploads onto the Linux draft (needs gh auth).
scripts/release.sh windows v26.12.11b1
scripts/release.sh verify  v26.12.11b1
# Explicit upload still works if you passed --no-upload on windows:
# scripts/release.sh upload  v26.12.11b1
```

See [`../packaging/windows/README.md`](../packaging/windows/README.md) for the
Windows build prerequisites (Visual Studio 2022 Build Tools, NSIS, 7-Zip, or
`cargo-xwin` + `nsis` + `7zip` on Linux) and [`release-smoke.md`](release-smoke.md)
for the pre-promotion smoke test.

