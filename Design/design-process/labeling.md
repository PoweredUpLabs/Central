# Labeling: Figma ↔ Dewey ↔ Slint

> One Dewey v4 ID names the same thing in the registry, in Figma and in Slint,
> so a failing test, a bug report or a design review all point to one place.

## The ID

`<LLL>.<MMM>.<SSS>.<FFF>.<PPP>[-III]`, exactly as written in
`docs/taxonomy/dewey.md`. Always the full five parts, platform included
(`.DSK`, `.MOB`, `.COR`, …). The shorthand `LLL.MMM.PPP` used by the older
wireframe file is not valid.

## In Figma

| What | How |
|------|-----|
| Screen (top-level frame) | Layer name `<ID> — <Human name>`, e.g. `CVS.QRY.220.201.DSK — Query · Kanban`, plus a `Dewey` annotation with the ID |
| Region or control inside a screen | Layer name `<ID> · <label>`, plus a `Dewey` annotation |
| Main canvas of a shell screen | `<ID> · Main Canvas` |
| Something with no ID yet | Layer name `UNCODED · <what it is>`, no annotation, listed in [`findings.md`](findings.md) |
| Kit components (page 3) | Kebab-case slug (`nav-row`, `tag-pill`), never a Dewey ID, per `versioning.md` §3 |
| Shell parts (page 3) | Slug names (`shell-topbar`), with Dewey IDs on the coded regions inside them, so every instance carries them |

Annotations live in the **Dewey** annotation category. Turn on Dev Mode or the
annotations toggle to see them on the canvas.

Dewey IDs are **never** visible text inside a screen, because
`docs/testing/test-tags.md` keeps IDs out of visible copy. The one exception is
the Workflows boards on **`--- Screens`** (or archived copies on **`References`**): those boards are documentation for
the team, not product UI, so each step shows the IDs it touches.

## In Slint

```slint
accessible-role: button;
accessible-label: "SHL.TOP.150.201.DSK"; // the same ID as the Figma layer
```

- Put it on the element that takes the click (`TouchArea` or std-widget).
- Visible `text:` stays user-facing.
- Tests use `ElementHandle::find_by_accessible_label`.

## Finding a broken thing

1. Read the ID from the failing test, log or bug report.
2. Search the Figma file for the ID (layer search finds layer names) to see
   the intended design.
3. `rg "<ID>" apps crates` finds the Slint and Rust code.
4. `docs/taxonomy/dewey.md` gives its status and evidence.
