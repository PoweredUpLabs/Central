# Design specifications (`docs/design/`)

Implementation-ready design documents for features that are too large for a GitHub issue body alone. The issue remains the work-item tracker; these files are the **source of truth** for architecture and acceptance criteria.

**Coding agents doing Figma or Slint UI:** start with the repo-wide pipeline —
[`figma-to-slint-pipeline.md`](figma-to-slint-pipeline.md) (also linked from
[`AGENTS.md`](../../AGENTS.md) and [`CLAUDE.md`](../../CLAUDE.md)).

| Doc | Work item | Epic |
| --- | --- | --- |
| [voice-f018-central-talk-tts-stt.md](voice-f018-central-talk-tts-stt.md) | CNTRL-F-018 ([#144](https://github.com/PoweredUpLabs/Central/issues/144)) | [#169](https://github.com/PoweredUpLabs/Central/issues/169) |
| [voice-f028-plugin-relocation.md](voice-f028-plugin-relocation.md) | CNTRL-F-053 ([#282](https://github.com/PoweredUpLabs/Central/issues/282); implements closed [#187](https://github.com/PoweredUpLabs/Central/issues/187)) | [#169](https://github.com/PoweredUpLabs/Central/issues/169) |
| [figma-to-slint-pipeline.md](figma-to-slint-pipeline.md) | CNTRL-T-066 (docs; GUI agent mandate) | — |

**Agent owner (spec + design):** Grok — see [Agent Hub / voice epic #169](https://github.com/PoweredUpLabs/Central/issues/169).

**Draft PR:** [#283](https://github.com/PoweredUpLabs/Central/pull/283) (docs only, label `Grokbot`).

Phased PR order and per-phase test commands live in the two voice specs above (depth matches [#187](https://github.com/PoweredUpLabs/Central/issues/187) and [#144](https://github.com/PoweredUpLabs/Central/issues/144)).