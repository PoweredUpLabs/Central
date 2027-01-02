@AGENTS.md

# Claude Code notes

AGENTS.md above is the shared guide for every coding agent. Keep project rules
there, not here, so Codex, Cursor and Copilot read the same thing.

- **Figma or Slint UI:** read [`docs/design/figma-to-slint-pipeline.md`](docs/design/figma-to-slint-pipeline.md) before coding.
- Run the tests AGENTS.md asks for (until 0.1.0, only the crates you
  touched) and paste their summary lines in the PR. GitHub Actions is deprecated (Dec 31, 2026): run checks locally.
- Branch from the current batch branch, open your PR into it, and never merge a pull request (AGENTS.md).

## Duet autonomy & decision log

- Use your best judgment and keep moving through the Figma queue without pausing to ask Powerline for sign-off on layout, spacing, component choices, or minor spec calls.
- Only stop and ask Powerline before: publishing the Team Library (`NBPi6LZ9HKe2En69WBqo7N`), modifying Team Library variables, deleting instead of archiving, or resolving a major product contradiction that existing frames, issues, and `AGENTS.md` cannot settle.
- Log every autonomous judgment call as a comment on [#857 (Duet Autonomous Decision Review Log)](https://github.com/PoweredUpLabs/Central/issues/857) with: issue number, Dewey code, Figma node link, decision made, reasoning and alternatives considered, and how to undo it. Keep moving after logging; Powerline reviews the thread in batches.
