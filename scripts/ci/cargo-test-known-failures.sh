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

# On GitHub Actions, write a short job summary: only the failing tests and their
# error output (or the compile errors), so whoever picks up a red run reads that
# instead of the whole log.
write_summary() {
  local log="$1" result="$2"
  [[ -n "${GITHUB_STEP_SUMMARY:-}" ]] || return 0
  local title="${SUMMARY_TITLE:-cargo test}"
  local failed
  failed="$(sed -n -E 's/^test (.+) \.\.\. FAILED$/\1/p' "$log" | sort -u)"
  {
    if [[ "$result" -eq 0 && -z "$failed" ]]; then
      echo "### ${title}: passed"
      grep -E '^test result:' "$log" | awk '{p+=$4; f+=$6} END {print p " passed, " f " failed"}'
      return 0
    fi
    echo "### ${title}: failed"
    if [[ -z "$failed" ]]; then
      echo
      echo "No test reported FAILED, so the build or a test binary broke. First errors:"
      echo
      echo '```'
      grep -E -A6 '^error(\[E[0-9]+\])?:' "$log" | head -60
      grep -E "process didn't exit successfully" "$log" | head -10
      echo '```'
      return 0
    fi
    echo
    echo "Failing tests (known failures in .github/omarchy-known-failures.txt are allowed):"
    echo
    while IFS= read -r name; do
      echo "- \`${name}\`"
    done <<<"$failed"
    echo
    echo "<details><summary>Error output</summary>"
    echo
    echo '```'
    while IFS= read -r name; do
      echo "== ${name}"
      # libtest prints a failure's output under "---- <name> stdout ----";
      # the grouped shell harnesses print the panic just before "test <name> ... FAILED".
      awk -v block="---- ${name} stdout ----" -v line="test ${name} ... FAILED" '
        $0 == block {on=1; c=0; found=1; next}
        on && (/^---- .* stdout ----$/ || /^failures:$/) {on=0}
        on && c < 40 {print; c++; next}
        found {next}
        /^test .* \.\.\. (ok|FAILED|ignored)$/ {
          if ($0 == line && n > 0) { for (i = 1; i <= n && i <= 25; i++) print buf[i]; found=1 }
          n=0; skip=0; next
        }
        /^stack backtrace:$/ {skip=1; next}
        !skip {buf[++n]=$0}
      ' "$log"
    done <<<"$failed"
    echo '```'
    echo "</details>"
  } >>"$GITHUB_STEP_SUMMARY"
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
result=$?
write_summary "$log" "$result"
exit "$result"
