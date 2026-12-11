# Central features (implemented)

> **Promoted work only.** A Dewey ID is listed here only after a passing Rust-native test and Joshua’s review.
> Codes: [`docs/taxonomy/dewey-index.md`](taxonomy/dewey-index.md) (LOCKED).
> Unfinished work stays in [`docs/roadmap.md`](roadmap.md). This file does not copy the roadmap.
> Tags: [`docs/testing/test-tags.md`](testing/test-tags.md).

## Promotion rule

A row moves from `docs/roadmap.md` to this file only when both are true:

1. A dedicated **Rust-native** test for that Dewey ID passes (`cargo test` — Slint `ElementHandle` and/or a crate unit or integration test).
2. Joshua has reviewed the change.

Until both are true, the ID stays planned on the roadmap. Scaffolds, manual checks, Playwright-only checks, and prior unaudited greps do not promote a row.

On promotion, remove the roadmap row and add the ID here with the test path. Dewey IDs are not versioned. An optional `kit_components` list may sit on the promoted row — see [`versioning/versioning.md`](versioning/versioning.md).

## Promoted

None. No ID has passed a Rust-native test and Joshua’s review.
