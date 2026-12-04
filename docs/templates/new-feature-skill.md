---
name: new-feature
description: "/NF template for Central — copy into .cursor/skills/ when enabling the skill"
---

# /NF — Central (CT)

Follow [`Design/design-process/design-gates.md`](../../Design/design-process/design-gates.md)
and [`docs/taxonomy/dewey.md`](../taxonomy/dewey.md).

1. Reserve or reuse a Dewey address `CT.PP.AA.SSS.FFF` (section and feature seed at `001`).
2. Add a row to [`feature-registry.md`](feature-registry.md).
3. Stamp the batch in [`roadmap.md`](roadmap.md) (`vYY.MM.DDbX`).
4. Implement in the owning crate / Slint surface; verify with `cargo test` for that crate
   (and workspace contracts when cross-crate).
5. Do not invent product policy that [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md)
   does not already state.

Adapted from Grounded Rules `templates/product-repo/.cursor/skills/new-feature/SKILL.md`.
