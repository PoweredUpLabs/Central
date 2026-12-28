# Wiring map

Every Dewey code against the Team Library, the screen frames and the app. Dewey is the master list;
[by-frame](by-frame.md) is the same data per screen. The button-by-button view is the Figma page
[Screens & Workflows > Wiring](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu/?node-id=2900-4) and issue #997.

## Work in this order

| Step | List | Rows |
|---|---|---|
| 1 | [Duplicates](1-duplicates.md) | 9 |
| 2 | [Old copies still in the library](2-old-copies.md) | 28 |
| 3 | [Quick fixes](3-quick-fixes.md) | 183 |
| 4 | [P1: MVP path](p1.md) | 126 |
| 5 | [P2: rest of MVP](p2.md) | 236 |
| 6 | [Unattached](4-unattached.md) | 139 |
| later | [P3](p3.md), [P4](p4.md) | 193, 755 |

## Status words

- **compare with app**: designed and the code appears in the app. It may still be the old version.
- **not built**: designed, code not found in the app.
- **unattached**: on no screen frame and not on the wiring page.
- **index only / in app, no component**: no library part.

## Limits

"In app" means the code string appears in app code, not that the screen matches. Frame counts skip archived
frames. Priorities are a first guess from the MVP board and the frames.

## Refresh

`python3 tools/wiring-map/build.py` rebuilds these pages from `tools/wiring-map/data/`. The data there is a
snapshot; re-collect it from Figma, the board and the code when they change.
