@AGENTS.md

# Claude Code notes

AGENTS.md above is the shared guide for every coding agent. Keep project rules
there, not here, so Codex, Cursor and Copilot read the same thing.

- Run the tests AGENTS.md section 4 asks for (until 0.1.0, only the crates you
  touched) and paste their summary lines in the PR. GitHub Actions runs the full
  suite on `staging`; pick up a failed run from its failure summary.
- Open PRs against `staging`, never `main`.
