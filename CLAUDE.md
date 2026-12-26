@AGENTS.md

# Claude Code notes

AGENTS.md above is the shared guide for every coding agent. Keep project rules
there, not here, so Codex, Cursor and Copilot read the same thing.

- **Figma or Slint UI:** read [`docs/design/figma-to-slint-pipeline.md`](docs/design/figma-to-slint-pipeline.md) before coding (three-stage pipeline; MCP output is not Slint).
- Run the tests AGENTS.md section 4 asks for (until 0.1.0, only the crates you
  touched) and paste their summary lines in the PR, since GitHub Actions is off.
- Open PRs against `staging`, never `main`.
