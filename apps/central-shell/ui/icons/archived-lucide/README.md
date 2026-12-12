# Archived Lucide icons (legacy)

**ARCHIVED / legacy as of 2026-12-12** (CNTRL-F-085). These files are the previous
shell UI icons from [Lucide](https://lucide.dev) `lucide-static` v1.89.0. They are
kept for restore and licence compliance only. Active icons are Material Symbols
Outlined in the parent `../` directory; see [`../README.md`](../README.md).

Dewey **(proposed):** `SHL.HST.010.003.ARC.DSK` — see
[`docs/taxonomy/dewey-proposed.md`](../../../../docs/taxonomy/dewey-proposed.md).

## Layout

| Path | Contents |
|---|---|
| `*.svg` (this folder) | Former Lucide-based shell icons (except voice tray). |
| `central-originals/` | Former Central voice-tray composite icons (`voice-chat-tray*.svg`). |

## Restore Lucide icons

1. Check out this commit or copy from `archived-lucide/` and `central-originals/`.
2. Move each archived SVG back to `apps/central-shell/ui/icons/<same-filename>`.
3. For voice tray, also copy the four `voice-chat-tray*.svg` files to
   `plugins/ai/ui/icons/`.
4. Revert `apps/central-shell/ui/icons/README.md` and design-system / `AGENTS.md`
   icon policy if you are fully rolling back CNTRL-F-085.
5. Rebuild: `cargo build -p central-shell`.

## Legacy name table (Lucide)

| App file | Lucide |
|---|---|
| `add.svg` | `plus` |
| `arrow_back.svg` | `arrow-left` |
| `arrow_forward.svg` | `arrow-right` |
| `chat.svg` | `message-circle` |
| `check.svg` | `check` |
| `check_box.svg` | `square-check` |
| `check_box_outline_blank.svg` | `square` |
| `chevron_down.svg` | `chevron-down` |
| `chevron_right.svg` | `chevron-right` |
| `code.svg` | `code` |
| `content_copy.svg` | `copy` |
| `delete.svg` | `trash-2` |
| `description.svg` | `file-text` |
| `drag_indicator.svg` | `grip-vertical` |
| `event.svg` | `calendar` |
| `extension.svg` | `puzzle` |
| `filter_list.svg` | `list-filter` |
| `folder.svg` | `folder` |
| `help_outline.svg` | `circle-help` |
| `home.svg` | `house` |
| `hub.svg` | `network` |
| `info.svg` | `info` |
| `label.svg` | `tag` |
| `language.svg` | `globe` |
| `left_panel.svg` | `panel-left` |
| `lightbulb.svg` | `lightbulb` |
| `link.svg` | `link` |
| `lock.svg` | `lock` |
| `more_horiz.svg` | `ellipsis` |
| `more_vert.svg` | `ellipsis-vertical` |
| `notifications.svg` | `bell` |
| `person.svg` | `user` |
| `radio_button_unchecked.svg` | `circle` |
| `schedule.svg` | `clock` |
| `search.svg` | `search` |
| `settings.svg` | `settings` |
| `share.svg` | `share` |
| `star.svg` | `star` |
| `stars_filled.svg` | `sparkles` |
| `swap_vert.svg` | `arrow-up-down` |
| `sync.svg` | `refresh-cw` |
| `tune.svg` | `sliders-horizontal` |
| `widgets.svg` | `blocks` |
| `line_chevron_left.svg` | `chevron-left` |
| `line_chevron_right.svg` | `chevron-right` |
| `line_dashed_circle.svg` | `circle-dashed` |
| `line_page.svg` | `file-text` |
| `line_plus.svg` | `plus` |
| `line_search.svg` | `search` |
| `line_share.svg` | `share` |
| `line_sliders.svg` | `sliders-horizontal` |
| `line_sparkle.svg` | `sparkles` |
| `line_trash.svg` | `trash-2` |
| `lucide_bot.svg` | (Lucide `bot`) |
| `lucide_globe.svg` | (Lucide `globe`) |
| `lucide_layers.svg` | (Lucide `layers`) |
| `lucide_plug.svg` | (Lucide `plug`) |
| `lucide_puzzle.svg` | (Lucide `puzzle`) |
| `lucide_shield.svg` | (Lucide `shield`) |
| `lucide_users.svg` | (Lucide `users`) |
| `eye.svg` | `eye` |
| `eye_off.svg` | `eye-off` |

Legacy settings: `viewBox="0 0 24 24"`, `fill="none"`, `stroke="currentColor"`,
`stroke-width="1.8"`, `stroke-linecap="round"`, `stroke-linejoin="round"`, root
`color="#RRGGBB"` (some `lucide_*` used `stroke="#9E9EA8"`).

## Licence (Lucide / Feather)

```text
ISC License

Copyright (c) 2026 Lucide Icons and Contributors

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

---

The following Lucide icons are derived from the Feather project:

airplay, alert-circle, alert-octagon, alert-triangle, aperture, arrow-down-circle, arrow-down-left, arrow-down-right, arrow-down, arrow-left-circle, arrow-left, arrow-right-circle, arrow-right, arrow-up-circle, arrow-up-left, arrow-up-right, arrow-up, at-sign, calendar, cast, check, chevron-down, chevron-left, chevron-right, chevron-up, chevrons-down, chevrons-left, chevrons-right, chevrons-up, circle, clipboard, clock, code, columns, command, compass, corner-down-left, corner-down-right, corner-left-down, corner-left-up, corner-right-down, corner-right-up, corner-up-left, corner-up-right, crosshair, database, divide-circle, divide-square, dollar-sign, download, external-link, feather, frown, hash, headphones, help-circle, info, italic, key, layout, life-buoy, link-2, link, loader, lock, log-in, log-out, maximize, meh, minimize, minimize-2, minus-circle, minus-square, minus, monitor, moon, more-horizontal, more-vertical, move, music, navigation-2, navigation, octagon, pause-circle, percent, plus-circle, plus-square, plus, power, radio, rss, search, server, share, shopping-bag, sidebar, smartphone, smile, square, table-2, tablet, target, terminal, trash-2, trash, triangle, tv, type, upload, x-circle, x-octagon, x-square, x, zoom-in, zoom-out

The MIT License (MIT) (for the icons listed above)

Copyright (c) 2013-present Cole Bemis

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT, OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```