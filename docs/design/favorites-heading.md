# Favorites section heading (`SHL.RAL.210.012.DSK`)

Draft, waiting for Powerline's review. Figma: Team Library, SHL.RAL · Side rails page,
[`space-bento/favorites-heading`](https://www.figma.com/design/NBPi6LZ9HKe2En69WBqo7N/?node-id=2472-26072).
Not published. The whole section keeps `SHL.RAL.210.003.DSK`.

## What it looks like
One row, 24 px high, inside the Favorites section (224 px wide).

| State | Look |
|-------|------|
| Expanded | Down caret, then "Favorites" in the section-header style. |
| Collapsed | Right caret, same title. The section's rows are hidden. |
| Hover | As Expanded, plus a "more" button (…) at the far right. |

It is built from the parts the other section headings use: the `arrow_drop_down` / `arrow_right`
icons, `section-header` and the "section more" button. No new colours or sizes.

## How it works
- One click anywhere on the heading (not the more button) collapses or expands the section.
  The choice is kept for this space.
- The more button opens `left-side-rail/section-menu` (the same menu the Types and Recent headings use).
- Outside Edit mode the heading cannot be dragged. In Edit mode the Favorites bento shows its
  drag handle and eye (`SHL.RAL.350.301`, `SHL.RAL.350.302`) instead.
- Keyboard: Enter or Space on the focused heading toggles it.

## In the app
`RailSection` in `apps/central-shell/ui/sidebar/rows.slint` draws this heading for every
section. The Favorites heading text should carry `SHL.RAL.210.012.DSK` as its accessible label.
Today it carries `SHL.RAL.210.003.DSK`, which the section test
`shl_ral_020_001_left_side_rail_anytype_layout` looks for. Change both together.
