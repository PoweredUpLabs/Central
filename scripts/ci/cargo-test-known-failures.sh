#!/usr/bin/env bash
# Run `cargo test` and fail only on failures that are not on the known list.
#
#   scripts/ci/cargo-test-known-failures.sh <known-list> -- <cargo test args...>
#   scripts/ci/cargo-test-known-failures.sh --check <known-list> <cargo-test-log>
#
# The known list holds one test name per line (the last path segment, as cargo
# prints it after `test `); `#` starts a comment. A listed test may fail without
# failing this script. Any other failed test, or a build that fails before tests
# run, fails it. A listed test that now passes is reported so its line can go.
# Used by .github/workflows/omarchy.yml (Dewey: ENG.OPS.020.204.BLD).

set -uo pipefail

die() { echo "known-failures: $*" >&2; exit 2; }

check_log() {
  local known_file="$1" log="$2" status="$3"
  local -A known=()
  local name line failed=() unexpected=() fixed=()

  while IFS= read -r line; do
    line="${line%%#*}"
    line="${line//[[:space:]]/}"
    [[ -n "$line" ]] && known["$line"]=1
  done < "$known_file"

  # cargo prints "test path::to::name ... FAILED" for each failed test.
  while IFS= read -r name; do
    failed+=("${name##*::}")
  done < <(sed -n -E 's/^test (.+) \.\.\. FAILED$/\1/p' "$log" | sort -u)

  if [[ "$status" -ne 0 && ${#failed[@]} -eq 0 ]]; then
    echo "::error::cargo test failed before any test reported FAILED (build error or crashed test binary); see the log above"
    return 1
  fi
  # A build error, or a test binary that crashed (a signal, or an exit code other than
  # the 101 a failed test gives), fails the check even when the other failures are known.
  if grep -q -E '^error: could not compile' "$log"; then
    echo "::error::a crate did not compile; see the log above"
    return 1
  fi
  if grep -E "process didn't exit successfully" "$log" | grep -q -v -E '\(exit status: 101\)'; then
    echo "::error::a test binary crashed or exited abnormally; see the log above"
    return 1
  fi

  for name in "${failed[@]}"; do
    if [[ -n "${known[$name]:-}" ]]; then
      echo "::warning::known failure (listed in ${known_file}): ${name}"
    else
      unexpected+=("$name")
    fi
  done

  for name in "${!known[@]}"; do
    if grep -q -E "^test (.+::)?${name} \.\.\. ok$" "$log"; then
      fixed+=("$name")
    fi
  done
  for name in "${fixed[@]}"; do
    echo "::notice::${name} passes now; remove it from ${known_file}"
  done

  if [[ ${#unexpected[@]} -gt 0 ]]; then
    for name in "${unexpected[@]}"; do
      echo "::error::new test failure: ${name}"
    done
    return 1
  fi
  echo "known-failures: no new failures (${#failed[@]} known failure(s) ignored)"
  return 0
}

if [[ "${1:-}" == "--check" ]]; then
  [[ $# -eq 3 ]] || die "usage: $0 --check <known-list> <cargo-test-log>"
  [[ -f "$2" ]] || die "known list not found: $2"
  [[ -f "$3" ]] || die "log not found: $3"
  # Without an exit status, assume cargo failed if any test failed.
  status=0
  grep -q -E '^test .+ \.\.\. FAILED$' "$3" && status=101
  check_log "$2" "$3" "$status"
  exit $?
fi

known_file="${1:-}"
[[ -n "$known_file" && "${2:-}" == "--" ]] || die "usage: $0 <known-list> -- <cargo test args...>"
[[ -f "$known_file" ]] || die "known list not found: $known_file"
shift 2

log="$(mktemp)"
trap 'rm -f "$log"' EXIT
# --no-fail-fast so one failing test binary doesn't hide failures in the others.
cargo test --no-fail-fast "$@" 2>&1 | tee "$log"
status=${PIPESTATUS[0]}
check_log "$known_file" "$log" "$status"
