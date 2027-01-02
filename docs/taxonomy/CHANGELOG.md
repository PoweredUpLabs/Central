# Dewey changelog

Every change to a Dewey code (added, renamed, moved, retired, dropped) is listed here with its date and source. **This file is updated with every Dewey change**, in the same commit as `dewey.md` / `dewey-proposed.md`. It lists codes; the version history of the documents themselves is the Changelog at the bottom of [`dewey.md`](dewey.md).

Types: **Added** (new code) · **Renamed** (same concept, new code) · **Moved** (code changes layer) · **Retired** (withdrawn, nothing replaces it one-to-one) · **Dropped** (candidate that never shipped, no replacement).

## 10.0.6 (2027-01-01)

Source: Powerline, 2027-01-01 (`CNTRL-F-494`, #1209): lock vault location to the app's built-in data folder and remove Choose location / Vault folder UI; existing custom-folder vaults copy-and-verify into the built-in folder automatically on startup.

| Change | From | To | What it is |
|---|---|---|---|
| Clarified | `SHL.SET.030.001.DSK` Vault entry · Name your vault | Same code (built-in vault folder; #1209) | Folder step removed |
| Retired | `SHL.SET.030.002.DSK` Vault entry · Choose location | — | Fixed to app data folder |
| Retired | `SHL.SET.240.202.DSK` Choose / move vault folder | — | Fixed to app data folder |

## 10.0.5 (2027-01-01)

Source: Powerline, 2026-12-31 (queue item 5, Option A, #1131): rename `space-rail/*` → `left-side-rail/*` across code, docs, wiring map, and live Dewey rows (codes unchanged).

| Change | From | To | What it is |
|---|---|---|---|
| Clarified | `space-rail/*` / Space rail (`SHL.RAL.*`) | `left-side-rail/*` / left side rail (same codes) | Component & prose rename |

## 10.0.4 (2027-01-01)

Source: Powerline, 2026-12-30 (queue item 11, #857, #1126): rename "Agent CC" / "Agent Command Center" to **Agents Central** (label rename only, codes unchanged).

| Change | From | To | What it is |
|---|---|---|---|
| Clarified | `SHL.DOK.120.201.DSK` Agent CC Agent Space button | Agents Central button (same code) | Label rename |
| Clarified | `AGT.CMD.*` Global Agent CC / Multi-agent command center UI | Agents Central (same codes) | Label rename |

## 10.0.3 (2027-01-01)

Source: Powerline, 2026-12-31 (queue item 9, #1132): rename Home "Command Center" dashboard to **Home** (label rename only, codes unchanged).

| Change | From | To | What it is |
|---|---|---|---|
| Clarified | `SHL.DOK.110.201.DSK` Master Command Center Dashboard button | Home Dashboard button (same code) | Label rename |
| Clarified | `SHL.BNT.240.101.DSK` Global Master Command Center view | Home view (same code) | Label rename |

## 10.0.1 (2026-12-30)

Source: Powerline, 2026-12-30: "Rename everything", replacing the leftover "widget" wording with Bento or panel.

| Change | From | To | What it is |
|---|---|---|---|
| Clarified | `SHL.BNT.410.101` `menu-widget-appearance` | `menu-bento-appearance` (same code) | Component rename |
| Clarified | `SHL.RAL.350.101`–`.207` | | "Widget" names read as Bento |
| Clarified | `SHL.RAL.320`, `.330`, `.340` | | Layout, Templates and Properties "widgets" are panels |

## 10.0.0 (2026-12-30)

Source: Powerline, 2026-12-30: Audio, Video and Organization stay in every new vault as default types; Participant is a property pointing at profiles.

| Change | From | To | What it is |
|---|---|---|---|
| Renamed | Audio `ENG.VLT.310.101.COR` | **`ENG.VLT.310.251.COR`** | Default types use the 2xx range |
| Renamed | Video `ENG.VLT.310.116.COR` | **`ENG.VLT.310.252.COR`** | Default types use the 2xx range |
| Retired | Participant type `ENG.VLT.310.108.COR` | `ENG.VLT.320.134.COR` | Now the `participant` property |

## 9.1.0 (2026-12-30)

Source: CNTRL-F-048 (#230), PR #1042; Powerline, 2026-12-30: merge the Timeline fixes, keeping staging's codes.

| Change | From | To | What it is |
|---|---|---|---|
| Added | | `CVS.QRY.290.202` | Timeline: give an undated row dates |

## 9.0.1 (2026-12-30)

Source: Powerline, 2026-12-30: approved the New space mock-up and asked for a Dewey code and a library component. The window already had its code, so none is added.

| Change | From | To | What it is |
|---|---|---|---|
| Clarified | `SHL.DOK.410.201` | | New space window (`new-space-dialog`), now also opened from the account menu |
| Clarified | `SHL.STM.410.005` | | Account menu gains a New space row |

## 9.0.0 (2026-12-29)

Source: Powerline, 2026-12-29: drop the marketplace's Installed tab, since the extension hub covers it.

| Change | From | To | What it is |
|---|---|---|---|
| Retired | `EXT.MGR.210.201` | `EXT.MGR.220.101` | Installed tab in the marketplace window; the hub's installed list replaces it |

## 8.1.0 (2026-12-29)

Source: Powerline, 2026-12-29, on a voice call: take layout 2 (list and details) of the extension hub mockups, keep 1 and 3 as drafts.

| Change | From | To | What it is |
|---|---|---|---|
| Added | | `EXT.MGR.010.001` | Extension hub (Extensions: manager): screen for one installed item |
| Added | | `EXT.MGR.110.101` | Search installed |
| Added | | `EXT.MGR.120.201` | Item header: Remove, on or off |
| Added | | `EXT.MGR.220.101` | Installed list in the left side rail |
| Added | | `EXT.MGR.410.101` | Remove extension dialog |

## 8.0.0 (2026-12-29)

Source: Powerline, 2026-12-29, on a voice call: Extensions is the area, with the extension hub for what is installed and the marketplace for getting new things; the Extension Host becomes `EXH`. Supersedes the 2026-12-12 decision "unified Marketplace, no separate Extensions view" (`MKT.EXT` withdrawn). `TOL`, `PCK`, `PLG`, `APP` and `HUB` are unchanged.

| Change | From | To | What it is |
|---|---|---|---|
| Renamed | `MKT` (layer, Marketplace) | **`EXT`** (layer, Extensions) | |
| Moved | `MKT.STR.010.001`, `.110.101` | **`EXT.MKT.010.001`**, **`.110.101`** | Marketplace frame and search |
| Moved | `MKT.HUB.210.201` | **`EXT.MKT.211.201`** | Marketplace: Hubs tab |
| Moved | `MKT.PCK.210.001`, `.201`–`.203` | **`EXT.MKT.212.001`**, **`.201`–`.203`** | Marketplace: Packs tab |
| Moved | `MKT.PLG.110.101`, `.210.101`, `.210.201`, `.310.101`, `.910.101` | **`EXT.MKT.113.101`**, **`.213.101`**, **`.213.201`**, **`.313.101`**, **`.913.101`** | Marketplace: Plugins tab |
| Moved | `MKT.TOL.210.101`, `.210.201`, `.310.101`, `.910.101` | **`EXT.MKT.214.101`**, **`.214.201`**, **`.314.101`**, **`.914.101`** | Marketplace: Tools tab |
| Moved | `MKT.APP.210.201` | **`EXT.MKT.215.201`** | Marketplace: Apps tab |
| Moved | `MKT.CON.210.201` | **`EXT.MKT.216.201`** | Marketplace: Connectors tab |
| Retired | `MKT.TMP` (module, deferred, no codes) | **`EXT.MKT.217`** reserved | Marketplace: Templates tab |
| Renamed | `MKT.INS.210.201`, `.310.101`, `.910.101` | **`EXT.MGR.210.201`**, **`.310.101`**, **`.910.101`** | Extension hub (manager): installed tab, card, empty state |
| Renamed | `ENG.EXT.*` | **`ENG.EXH.*`** (same numbers) | Extension Host |

## 7.0.0 (2026-12-28)

Source: Powerline, 2026-12-28: everything `CVS.DSH` moves to `SHL.BNT`.

| Change | From | To | What it is |
|---|---|---|---|
| Renamed | `CVS.DSH.210.101` | **`SHL.BNT.240.101`** | Command Center |
| Renamed | `CVS.DSH.220.101` | **`SHL.BNT.240.102`** | Space Overview |
| Renamed | `CVS.DSH.010.001` | **`SHL.BNT.010.002`** | Bento grid canvas and slot router |
| Renamed | `CVS.DSH.110.201` | **`SHL.BNT.110.203`** | Add bento toolbar |
| Renamed | `CVS.DSH.110.202` | **`SHL.BNT.110.202`** | Customize layout |
| Renamed | `CVS.DSH.310.101` | **`SHL.BNT.310.101`** | Quick capture bento |
| Renamed | `CVS.DSH.310.102` | **`SHL.BNT.310.102`** | Today schedule bento |
| Renamed | `CVS.DSH.310.103` | **`SHL.BNT.310.103`** | Pinned objects bento |
| Renamed | `CVS.DSH.310.104` | **`SHL.BNT.310.104`** | Storage health bento |
| Renamed | `CVS.DSH.310.105` | **`SHL.BNT.310.105`** | File backup bento |
| Retired | `CVS.DSH.210.003` (Home Command Center) | **`SHL.BNT.240.101`** | Folded into Command Center |
| Retired | `CVS.DSH` (module) | **`SHL.BNT`** | |
| Renamed | `SHL.SET.080.001` | **`SHL.SET.070.016`** | Types & Properties page (Object types); the old Space settings that shared the code is archived |
| Reworded | `SHL.RAL.210.003` (Pinned Favorites list) | **`SHL.RAL.210.003`** (Favorites list) | Same code; a favorite is not a pin |
| Reworded | `SHL.RAL.210.011` (Pinned section) | **`SHL.RAL.210.011`** | Same code; pins sit at the root folder level at the top of the rail, not fed from saved views |

## Unreleased (2026-12-29)

Source: Powerline, 2026-12-29: Profile has one code everywhere; Book, Item, Movie and Recipe are default types.

| Change | From | To | What it is |
|---|---|---|---|
| Added | — | **`SHL.RAL.210.012.DSK`** (Favorites section heading; the section keeps `SHL.RAL.210.003.DSK`) | Powerline, 2026-12-29, so the heading can be wired |
| Added | — | **`SHL.SET.070.015`**, **`SHL.SET.210.208`**, **`SHL.SET.230.302`**, **`SHL.SET.230.303`**, **`SHL.STM.410.005`**, **`SHL.STM.410.006`**, **`SHL.ENT.011.146`**, **`SHL.ENT.011.147`** (drawn in the library, now listed) | Powerline, settings and Contacts pass, 2026-12-29 |
| Added | — | **`CVS.BLK.420.102.DSK`** to **`420.105.DSK`** (multi-select, text, number and link field, and object pickers) | Powerline, property pickers, 2026-12-29 |
| Renamed | Agent `ENG.VLT.310.201.COR` | **`ENG.VLT.310.250.COR`** | Moved because `201` is Bookmark in the catalog |
| Renamed | Audio `ENG.VLT.310.202.COR` | **`ENG.VLT.310.101.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Bookmark `ENG.VLT.310.204.COR` | **`ENG.VLT.310.201.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Collection `ENG.VLT.310.205.COR` | **`ENG.VLT.310.102.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Dashboard `ENG.VLT.310.209.COR` | **`ENG.VLT.310.103.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Date `ENG.VLT.310.210.COR` | **`ENG.VLT.310.104.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | File `ENG.VLT.310.213.COR` | **`ENG.VLT.310.105.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Goal `ENG.VLT.310.214.COR` | **`ENG.VLT.310.309.DEV`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Image `ENG.VLT.310.215.COR` | **`ENG.VLT.310.106.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Invoice `ENG.VLT.310.216.COR` | **`ENG.VLT.310.555.FIN`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Journal entry `ENG.VLT.310.217.COR` | **`ENG.VLT.310.406.LIF`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Note `ENG.VLT.310.219.COR` | **`ENG.VLT.310.107.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Project `ENG.VLT.310.224.COR` | **`ENG.VLT.310.203.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Property `ENG.VLT.310.225.COR` | **`ENG.VLT.310.110.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Query `ENG.VLT.310.227.COR` | **`ENG.VLT.310.111.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Receipt `ENG.VLT.310.228.COR` | **`ENG.VLT.310.558.FIN`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Space `ENG.VLT.310.232.COR` | **`ENG.VLT.310.112.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Task `ENG.VLT.310.234.COR` | **`ENG.VLT.310.113.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Template `ENG.VLT.310.235.COR` | **`ENG.VLT.310.114.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Time block `ENG.VLT.310.236.COR` | **`ENG.VLT.310.320.DEV`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Transaction `ENG.VLT.310.237.COR` | **`ENG.VLT.310.561.FIN`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Type `ENG.VLT.310.238.COR` | **`ENG.VLT.310.115.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | Video `ENG.VLT.310.239.COR` | **`ENG.VLT.310.116.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | View `ENG.VLT.310.240.COR` | **`ENG.VLT.310.117.COR`** | Type code now matches `docs/catalog/types.md` |
| Renamed | `ENG.VLT.310.223.COR` | **`ENG.VLT.310.109.COR`** | Profile type: `docs/types-and-properties` and the SDK guide now use the code the catalog, the app and Figma already had; 223 is not reused |
| Renamed | Book `ENG.VLT.310.603.MED` (`310.203.COR` in `docs/types-and-properties`) | **`ENG.VLT.310.246.COR`** | Pack type becomes a default type |
| Renamed | Grocery item `ENG.VLT.310.403.LIF` | **Item `ENG.VLT.310.247.COR`** | Default type for shopping lists; "grocery item" stays a synonym |
| Renamed | Movie `ENG.VLT.310.607.MED` (`310.218.COR` in `docs/types-and-properties`) | **`ENG.VLT.310.248.COR`** | Pack type becomes a default type |
| Renamed | Recipe `ENG.VLT.310.411.LIF` (`310.229.COR` in `docs/types-and-properties`) | **`ENG.VLT.310.249.COR`** | Pack type becomes a default type |
| Added | — | **`ENG.VLT.310.103/.104/.108/.116.COR`, `ENG.VLT.320.103 … .224.COR`** (21 properties) | Catalog types and properties the app now seeds into every new vault; codes come from the Figma catalog 3.0.0 |

## Unreleased (2026-12-28)

Source for all rows: Powerline, 2026-12-28. The app still carries `SHL.TTL.410.102` until the Window menu change lands.

| Change | From | To | Source |
|---|---|---|---|
| Added | — | **`SHL.SET.040.002.DSK`** (Vault is ready; 040.001 keeps Setting up your vault) | Powerline, vault entry |
| Retired | `SHL.TTL.410.102` (window menu) | **`SHL.TTL.410.107`** (central menu › Window, now with Show tab bar) | Title bar review |
| Retired | `SHL.TTL.410.104` (central menu › Central submenu) | — | Title bar review |
| Retired | `SHL.STM.410.002` (start menu › Recent submenu) | Recent section of **`SHL.STM.410.001`** | Start menu review |
| Retired | `SHL.STM.410.003` (start menu › Help) | **`SHL.TTL.410.108`** (central menu › Help) | Start menu review |
| Retired | `SHL.RAL.040.301` (canvas Properties button) | **`SHL.ENT.011.203`** (top bar right side rail toggle) | Right side rail review |
| Added | — | **`SHL.RAL.270.003`** (Hidden caret row); `SHL.RAL.270.002` becomes the Local caret row | Right side rail review |
| Added | — | **`SHL.RAL.210.011`** (Pinned section, draft) | Left side rail review |
| Added | — | **`SHL.RAL.410.103`** (Types section menu, draft) | Left side rail review |
| Added | — | **`CVS.BLK.430.105`**, **`.106`** (item context menu, Add to collection; drafts) | Left side rail review |
| Added | — | **`SHL.RAL.210.211`**, **`SHL.RAL.350.208`**, **`SHL.STM.410.004`**, **`SHL.TTL.410.109`** (New type button, Edit types, start menu Recent, Show tab bar) | Gap check after the Home review |
| Added | — | **`SHL.RAL.410.104`**, **`.105`** (rail section menus, drafts) | Left side rail review |
| Added | — | **`SHL.SHR.410.101`** (share modal, draft) | Top bar review |
| Added | — | **`SHL.TTL.420.101`** (About Central modal, draft) | Title bar review |
| Added | — | **`CVS.BLK.440.101.DSK`** (find-in-object, Ctrl+F find in page; draft) | Powerline, key bindings, 2026-12-28 |
| Added | — | **`SHL.SET.080.007.DSK`** (Space settings page · Properties) | Settings pass handoff, #1028 |
| Retired | `SHL.SET.080.005.DSK` (Removal history) | History tab of **`SHL.SET.080.004.DSK`** (Bin) | Settings pass handoff, #1028 |

## 5.1.0 (2026-12-27)

Eleven new codes, each checked for a clash. The labels on the Figma library and screens that still showed an old code are fixed, so the 5.0.0 Figma diff is archived and the next one starts empty.

| Change | From | To | Source |
|---|---|---|---|
| Added | — | **`SHL.RAL.001.302`**, **`SHL.RAL.360.003`** (narrow side rails, draft) | Team Library, `dewey.md` §8.16 |
| Added | — | **`CVS.QRY.010.011`**, **`CVS.QRY.210.207`**, **`CVS.QRY.220.206`**, **`CVS.QRY.240.105`** (view name button, grid header, Kanban column, gallery card) | Team Library, `dewey.md` §8.16 |
| Added | — | **`CVS.SCM.010.102`** (type row) | Team Library, `dewey.md` §8.16 |
| Added | — | **`CVS.BLK.120.303`**, **`CVS.BLK.210.004`** (header property button, block handle) | Team Library, `dewey.md` §8.16 |
| Added | — | **`PLG.TPO.210.202`**, **`PLG.TPO.210.203`** (Tempo unscheduled header and card, draft) | Team Library, `dewey.md` §8.16 |
| Label only | Local MCP Server on the Agent Hub screen, `AGT.MCP.010.101` | **`AGT.CMD.010.501`** | `docs/roadmap.md`; `AGT.MCP` was never a module |

## 5.0.0 (2026-12-27)

`dewey.md`, the Figma Dewey index and the app code use the same codes, and the inbox is empty. Some labels on the Figma library and screens still show an old code; the Figma diff stays open until those are fixed. Source for all rows: Powerline, 2026-12-27, unless a row says otherwise.

| Change | From | To | Source |
|---|---|---|---|
| Renamed | `SHL.WGT.410.101` | **`SHL.BNT.410.101`** | Bento rename, 2026-12-26 |
| Moved | `AGT.ARB.410.501` | **`SHL.CFL.410.501`** | #375 |
| Renamed | `AGT.DRW.010.001`, `.210.501` | **`AGT.CMD.010.001`, `.210.501`** | #375 |
| Moved | `AGT.DRW.110.101`, `.150.301`, `.210.502` | **`PLG.CHT.110.101`, `.150.301`, `.210.502`** | #375, CNTRL-T-048 |
| Moved | `ENG.QAH.060.*` | **`DEV.TST.060.*`** | #375, #248 |
| Moved | `ENG.OPS.060.*` | **`DEV.OPS.060.*`** | #375, #210 |
| Renamed | `SHL.CHN.*` rows in `dewey.md` §4 and `docs/roadmap.md` | **`SHL.DOK.*`**, same numbers | #375 |
| Renamed | `SHL.ARL.*` and `SHL.CRL.*` rows in `docs/sprint-plan.md` | **`SHL.RAL.*`**, as mapped in `dewey.md` | 4.0.0 |
| Moved | `TOL.TMP.*` (Tempo controls in Figma) | **`PLG.TPO.*`**, same numbers | §9.2 |
| Renamed | `CVS.BLK.210.107` (to-do) | **`CVS.BLK.210.201`** | Powerline, 2026-12-25 |
| Renamed | `CVS.BLK.210.201` (code) | **`CVS.BLK.210.202`** | Powerline, 2026-12-25 |
| Retired | `CVS.BLK.210.202` (quote) | part of `CVS.BLK.210.306` | Powerline, 2026-12-25 |
| Retired | `SHL.ENT.011.077`, `.079`, `.084` | `SHL.ENT.011.001`, `.098`, `.016` | same part had two codes |
| Retired | `SHL.ENT.011.007`, `.008`, `.011`, `.073` | `SHL.ENT.011.096`, `.142`, `.074`, `.059` | merged in Figma already |
| Retired | `SHL.ENT.011.012`, `.072`, `.075` | none | parts archived in Figma already |
| Retired | `SHL.SET.070.014`, `CVS.SCM.210.110`, `CVS.SCM.230.110` (old settings pages) | `CVS.SCM.210.203`, `CVS.SCM.230.101` (catalogs) | Powerline, 2026-12-27 |
| Retired | `CVS.SCM.110.201` | `SHL.RAL.260.001` | archived in Figma |
| Renamed | Figma chat header `AGT.PRF.110.405`, message `.210.503` | **`AGT.PRF.110.406`, `.210.505`** | the old numbers are roadmap features |
| Added | — | **`SHL.RAL.001.002`, `.260.203`, `.260.204`, `.360.001`, `.360.002`** | #938 |
| Added | — | **`SHL.SET.080.001`–`.006`** (Space settings pages) | — |
| Added | — | modules **`MKT.CON`**, **`MKT.INS`** (marketplace tabs) | — |
| Added | — | library parts: `SHL.TOP` 110.103; `SHL.ENT` 110.102, 110.103, 410.103, 011.002, 011.003, 011.004, 011.006, 011.013, 011.014, 011.015, 011.016, 011.017, 011.021, 011.022, 011.024, 011.025, 011.026, 011.027, 011.096, 011.098, 011.099, 011.143, 011.144, 011.145, 011.210; `SHL.DOK` 310.101; `SHL.BNT` 010.101, 010.102, 210.101, 410.001; `SHL.SHR` 210.009; `SHL.SET` 410.004; `CVS.BLK` 010.003, 150.101, 160.101, 400.301; `CVS.QRY` 010.003, 010.010, 110.207, 210.206, 280.203, 280.204, 410.206, 220.301, 270.201, 290.101; `CVS.SCM` 110.101, 230.211, 230.212, 310.102, 410.104, 410.105, 210.120, 210.203, 220.205, 230.101, 230.201, 230.209, 250.201, 260.201; `ENG.MBR` 220.009; `AGT.CMD` 110.203, 310.104, 310.105, 310.106, 310.107, 310.202; `AGT.PRF` 110.406, 210.504, 210.505, 310.202; `MKT.APP` 210.201; `MKT.CON` 210.201; `MKT.INS` 210.201, 310.101, 910.101; `MKT.PCK` 210.001; `PLG.TPO` 150.301, 150.302, 310.301, 310.302, 310.303, 310.304, 310.305 | §8.15 |
| Added | — | draft frames: `CVS.QRY` 230.003, 230.004, 230.005; `AGT.CMD` 010.002, 210.002, 210.003, 210.004 | §8.15 |
| Added | — | already used in the app: `ENG.MBR` 220.201.COR; `AGT.RUN` 010.201.DSK; `CVS.BLK` 120.103.DSK, 120.301.DSK; `CVS.QRY` 130.101.DSK, 210.106.DSK, 910.001.DSK; `CVS.SCM` 110.202.DSK, 110.203.DSK, 210.204.DSK, 230.102.DSK, 240.201.DSK; `SHL.ENT` 040.201.DSK, 070.001.LNX, 070.002.LNX, 070.003.LNX, 070.004.LNX, 070.005.LNX, 070.006.LNX, 080.201.LNX, 080.202.LNX, 080.203.LNX, 090.201.LNX, 090.202.LNX, 095.001.LNX, 095.002.LNX, 095.201.LNX, 095.202.LNX, 900.201.LNX; `ENG.SYN` 230.201.COR, 230.202.COR, 230.203.COR, 230.204.COR, 230.401.COR, 230.402.COR, 240.101.COR, 240.201.COR, 240.202.COR, 240.203.COR, 240.204.COR, 240.205.COR; `ENG.VLT` 320.284.COR, 320.285.COR, 320.286.COR, 320.287.COR, 320.288.COR, 320.290.COR, 321.201.COR, 321.202.COR, 330.101.COR, 330.201.COR, 330.202.COR, 330.203.COR, 330.204.COR, 330.205.COR, 330.206.COR, 330.207.COR, 340.101.COR, 340.102.COR, 340.103.COR, 340.201.COR, 340.202.COR, 340.203.COR, 340.204.COR, 340.205.COR, 350.101.COR, 350.201.COR, 350.202.COR, 350.203.COR, 350.204.COR, 350.205.COR, 350.206.COR, 350.207.COR, 350.208.COR; `DEV.TST` 060.101.BLD, 060.201.BLD, 060.202.BLD, 060.203.BLD, 060.301.BLD; `DEV.OPS` 030.101.BLD, 030.201.BLD, 030.202.BLD, 030.203.BLD, 030.204.BLD, 060.101.BLD, 060.102.LNX, 060.103.MAC, 060.104.AND, 060.105.IOS, 060.106.SVR, 060.107.WEB | §8.15 |
| Added | — | from the inbox, not built: `AGT.SKL.210.201.DSK`, `PLG.TPO.410.101.AND`, `PLG.TPO.210.201.MOB`, `DEV.OPS.070.101.BLD`, `PLG.GIT.610.201.DSK` | — |

### Inbox rows closed in 5.0.0

Every row that was still open in `dewey-proposed.md` 3.0.0 and in the Figma diff.

| Row | Outcome |
|---|---|
| `APP`, `AGT.BYK`, `AGT.VCE`, `AGT.SKL`, `HUB.TMP`, `HUB.COM`, `HUB.SWS`, `HUB.PCK`, `HUB.LYT`, `HUB.TOL`, `MKT.APP`, `PLG.GIT`, `SHL.BNT` | Adopted, in `dewey.md` §9.2 |
| `APP.AGT`, `PLG.AIX`, `AGT.CTK`, `APP.TIM`, `APP.GIT` | Retired; successors are in `dewey.md` §9.3 |
| `APP.AGT.210.201` | Now `AGT.CMD.210.209` |
| `APP.HST`, `APP.SRV`, `COM` layer | Dropped |
| `HUB.TMP.DSH.110.201`, `HUB.TMP.CVS.110.201`, `SHL.ENT.010.003.ARC` | Dropped: these don't fit the five-part grammar. Give a new code when one is built |
| `MKT.PCK.210.202`, `.203` | Adopted, in `dewey.md` §4 |
| `ENG.SYN.240.205`, `ENG.VLT.320.284`–`.288`, `.290`–`.299`, `.321.201`, `.321.202` | Added, §8.15 |
| `DEV.OPS.060.101`, `DEV.TST.060.101`, `.201`, `.202`, `.203`, `.301` | Added, §8.15 |
| `CVS.BLK.120.103`, `.120.301`, `CVS.SCM.210.120`, `.210.204`, `.230.102`, `SHL.ENT.040.201` | Added, §8.15 |
| `SHL.RAL.120.201`, `.320.205`, `.350.102`, `.350.207` | Already in §9.4 |
| `SHL.SET.080.101` (Space settings nav row) | Stays in the roadmap |
| `CVS.QRY.010.010`, `CVS.DSH.210.003`, `CVS.QRY.230.003`–`.005`, `AGT.CMD.010.002` | Adopted (`CVS.DSH.210.003` in 3.2.0) |
| Label changes: `SHL.ENT.011.027` `bento/command-card`, `SHL.ENT.011.045` `bento-slot-card`, `PLG.TPO.310.101` `tempo-bento` | Adopted, same codes |
| `SHL.WGT.110.001`, `SHL.WGT.310.001`, the frame of `CVS.DSH.210.101` | Archived in Figma |
| `plugin.toml` `[[surfaces]]` and `distribution`, `library_id`, `packs/unified-library/registry.json`, Unified Library intake, one crate per item | Not Dewey codes. The rules stay in the decision record and the developer docs |
| Other draft numbers in the Figma diff 2.4.0-draft | Kept if a live library part or a roadmap feature uses the number, otherwise dropped. The diff itself is archived on the Dewey index page |

## 4.7.0 (2026-12-27)

| Change | From | To | Source |
|---|---|---|---|
| Added | — | **`CVS.QRY.230.202`, `.301`** (Schedule dragging) | #230 |

## 4.6.0 (2026-12-27)

| Change | From | To | Source |
|---|---|---|---|
| Added | — | **`CVS.BLK.140.201`** (time field in the date calendar) | #230 |

## 4.5.0 (2026-12-27)

| Change | From | To | Source |
|---|---|---|---|
| Added | — | **`CVS.QRY.290.301`** (Timeline drag and resize) | #230 |

## 4.4.0 (2026-12-27)

| Change | From | To | Source |
|---|---|---|---|
| Added | — | **`CVS.QRY.230.101`, `290.102`, `290.302`, `290.901`** (date layouts) | #230 |

## 4.3.0 (2026-12-27)

| Change | From | To | Source |
|---|---|---|---|
| Added | — | **`CVS.QRY.230.102`, `.302`, `.901`** (Schedule view) | #230 |

## 4.2.0 (2026-12-27)

| Change | From | To | Source |
|---|---|---|---|
| Added | — | **`CVS.QRY.260.302.DSK`** (calendar month or week switch, Previous, Today, Next) | #230 |

## 4.1.0 (2026-12-27)

| Change | From | To | Source |
|---|---|---|---|
| Added | — | **`SHL.SET.410.003.DSK`** (sign out dialog) | #627 |
| Added | — | **`SHL.ENT.410.102.DSK`** (key saving warning) | #627 |

## 4.0.0 (2026-12-27)

- `SHL.ARL`, `SHL.CRL` and `SHL.PNL` retired; their codes are now `SHL.RAL` (side rails), `SHL.BNT.050` (plugin panels) and `SHL.SET.420` (plugin setup). Old to new: `dewey.md` §9.4.

## 3.7.0 — 2026-12-27

MINOR (Powerline): five codes added, three renamed, two clarified.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added | — | **`SHL.ENT.110.101.DSK`** (vault entry top bar) | #780, 2026-12-27 |
| Added | — | **`SHL.ENT.410.101.DSK`** (vault entry settings menu, items undecided) | #780, 2026-12-27 |
| Added | — | **`CVS.TBL.410.102.DSK`** (table cells menu) | #780, 2026-12-27 |
| Added | — | **`CVS.SCM.400.101.DSK`** (template picker) | #780, 2026-12-27 |
| Added | — | **`CVS.BLK.230.208.DSK`** (select several table cells) | #780, 2026-12-27 |
| Renamed | `SHL.SPC.420.101.DSK` | **`SHL.ARL.420.101.DSK`** | #780, 2026-12-27 |
| Renamed | `SHL.SPC.420.201.DSK` | **`SHL.ARL.420.201.DSK`** | #780, 2026-12-27 |
| Renamed | `SHL.SPC.420.202.DSK` | **`SHL.ARL.420.202.DSK`** | #780, 2026-12-27 |
| Clarified | `CVS.QRY.410.202.DSK` | Points to `layout-menu` `743:161`, shared with `CVS.QRY.010.002` | #780, 2026-12-27 |
| Clarified | `SHL.SET.030.001.DSK` | Name your vault; the folder is on `SHL.SET.030.002` | #780, 2026-12-27 |

## 3.6.0 — 2026-12-27

MINOR: 26 codes added.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added | — | **`SHL.SET.250.203.DSK`** (Sign out row) | #496, #577, 2026-12-27 |
| Added | — | **`SHL.SET.080.201.DSK`** (Space settings, Name) | #498, 2026-12-27 |
| Added | — | **`SHL.SET.080.202.DSK`** (Space settings, Icon) | #498, 2026-12-27 |
| Added | — | **`SHL.SET.080.203.DSK`** (Space settings, Description) | #498, 2026-12-27 |
| Added | — | **`SHL.SET.080.301.DSK`** (Notification kinds) | #498, 2026-12-27 |
| Added | — | **`SHL.SET.080.302.DSK`** (Mute this Space) | #498, 2026-12-27 |
| Added | — | **`SHL.SET.080.401.DSK`** (Storage used) | #498, 2026-12-27 |
| Added | — | **`SHL.SET.080.402.DSK`** (Sync through) | #498, 2026-12-27 |
| Added | — | **`SHL.SET.080.501.DSK`** (Removal history row) | #498, 2026-12-27 |
| Added | — | **`SHL.SET.010.003.DSK`** (Team size) | #555, 2026-12-27 |
| Added | — | **`SHL.SET.010.004.DSK`** (Team roles) | #556, 2026-12-27 |
| Added | — | **`SHL.SET.010.005.DSK`** (Team permissions) | #557, 2026-12-27 |
| Added | — | **`SHL.SET.010.006.DSK`** (Choose a template) | #558, 2026-12-27 |
| Added | — | **`SHL.SET.010.007.DSK`** (Name your group) | #560, 2026-12-27 |
| Added | — | **`SHL.SET.010.008.DSK`** (Invite members) | #561, 2026-12-27 |
| Added | — | **`SHL.SET.010.009.DSK`** (Community type) | #562, 2026-12-27 |
| Added | — | **`SHL.SET.010.010.DSK`** (Community invite settings) | #563, 2026-12-27 |
| Added | — | **`SHL.SET.010.011.DSK`** (Basic setup, Just me) | #564, 2026-12-27 |
| Added | — | **`SHL.SET.010.012.DSK`** (Setup done) | #559, 2026-12-27 |
| Added | — | **`SHL.SET.020.002.DSK`** (Save your key) | #567, 2026-12-27 |
| Added | — | **`SHL.SET.030.002.DSK`** (Choose location) | #566, 2026-12-27 |
| Added | — | **`SHL.SET.050.002.DSK`** (Verifying your key) | #571, 2026-12-27 |
| Added | — | **`SHL.SET.050.003.DSK`** (Open vault) | #572, 2026-12-27 |
| Added | — | **`SHL.SET.050.004.DSK`** (Recover your key) | #573, 2026-12-27 |
| Added | — | **`SHL.SET.060.003.DSK`** (Set a PIN or password) | #574, #575, 2026-12-27 |
| Added | — | **`SHL.SET.410.005.DSK`** (Lost your key dialog) | #570, 2026-12-27 |

## 3.5.0 — 2026-12-27

MINOR (#554): one code added.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added | — | **`SHL.SET.010.002.DSK`** (Vault entry, Create a new space) | #554, 2026-12-27 |

## 3.4.0 — 2026-12-27

MINOR (Powerline): six codes added. New codes no longer need approval.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added | — | **`CVS.SCM.210.110.DSK`** (Types settings page) | #674, 2026-12-27 |
| Added | — | **`CVS.SCM.010.003.DSK`** (type page) | #676, 2026-12-27 |
| Added | — | **`CVS.SCM.010.004.DSK`** (property page) | #678, 2026-12-27 |
| Added | — | **`CVS.BLK.120.302.DSK`** (property chip) | #646, 2026-12-27 |
| Added | — | **`CVS.QRY.010.009.DSK`** (views bar) | #641, 2026-12-27 |
| Added | — | **`CVS.BLK.110.206.DSK`** (object icon) | #655, 2026-12-27 |

## 3.3.0 — 2026-12-27

MINOR (Powerline, #451, #467): layout width slider added; two descriptions corrected.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added | — | **`CVS.BLK.430.104.DSK`** (layout-width-slider, 60% to 100%) | #451, 2026-12-27 |
| Clarified | `SHL.CRL.320.204.DSK` (728px column) | Note text width is set by `CVS.BLK.430.104.DSK` | #451 |
| Clarified | `SHL.CFL` (top right of the app rail) | Top slot of the app rail, in flow | #467 |

## 3.2.0 — 2026-12-26

MINOR (Powerline, #714, #517, #543): Home Command Center promoted; quick-capture and collection chips menus retired.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added | — | **`CVS.DSH.210.003.DSK`** (Home Command Center) | #714, 2026-12-26 |
| Retired | `SHL.TOP.130.202.DSK` (quick-capture menu) | Nothing replaces it one-to-one; code and tests still use it until removed | #517, 2026-12-26 |
| Retired | `CVS.QRY.430.101.DSK` (collection chips menu) | Nothing replaces it | #543, 2026-12-26 |

## 3.1.0 — 2026-12-26

MINOR (Powerline, #780, #450): notification bell, inbox and row.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added | — | **`SHL.TOP.140.104.DSK`** (notification bell) | #780, #450, 2026-12-26 |
| Added | — | **`SHL.NTF.010.001.DSK`** (Notification Inbox panel) | #780, #450, 2026-12-26 |
| Added | — | **`SHL.NTF.310.001.DSK`** (notification row) | #780, #450, 2026-12-26 |

## 3.0.1 — 2026-12-26

PATCH / MINOR add (Powerline, #449, CNTRL-F-138): All Objects canvas page **`CVS.QRY.210.101.DSK`**; remaps **`SHL.SPC.260.101.DSK`** and unpromoted **`SHL.ARL.260.101`**. Figma `all-objects-page` `993:20861`; S&W `1234:8733`.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added | — | **`CVS.QRY.210.101.DSK`** (All Objects page) | #449, CNTRL-F-138, 2026-12-26 |
| Renamed | `SHL.SPC.260.101.DSK` | **`CVS.QRY.210.101.DSK`** | #449, CNTRL-F-138, 2026-12-26 |
| Renamed | `SHL.ARL.260.101` (unpromoted) | **`CVS.QRY.210.101.DSK`** | #449, CNTRL-F-138, 2026-12-26 |

## 3.0.0 — 2026-12-26

MAJOR (Powerline, CNTRL-T-067, #768): Context rail module **`SHL.CXR` → `SHL.CRL`** (same `CCC.III.PPP`); live `SHL.RSB` / code / tests updated. Catalog directory **`docs/types-and-properties/`** (was `docs/content-model/`). Figma Team Library **3.0.0**.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Renamed | `SHL.CXR` (module) | **`SHL.CRL`** (Context Rail) | CNTRL-T-067, #768, 2026-12-26 |
| Renamed | `SHL.RSB.*` / `SHL.CXR.*` (live slots) | **`SHL.CRL.*`** | CNTRL-T-067, #768, 2026-12-26 |
| Moved | `docs/content-model/` | **`docs/types-and-properties/`** | CNTRL-T-067, #768, 2026-12-26 |

## 2.4.0 — Bundle 1 Buttons (2026-12-26, draft)

Team Library Buttons page export (CNTRL-T-067, #768). Document semver finalizes with the tracker closeout.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added | `SHL.ENT.011.005.DSK` | `button` (unified master) | CNTRL-T-067, #768, 2026-12-26 |
| Added | `SHL.ENT.011.100.DSK`–`011.125.DSK` | `button/action` labels (New … Done) | CNTRL-T-067, #768, 2026-12-26 |
| Added | `SHL.ENT.011.126.DSK`–`011.129.DSK` | Marketplace actions (Installed, View, Open, Join) | CNTRL-T-067, #768, 2026-12-26 |
| Added | `SHL.ENT.011.140.DSK` | Not now (outline secondary) | CNTRL-T-067, #768, 2026-12-26 |
| Added | `SHL.ENT.011.142.DSK` | `icon-button` (global settings / toolbar) | CNTRL-T-067, #768, 2026-12-26 |
| Renamed | `SHL.ENT.011.130–139.DSK` (Figma draft only) | **`SHL.ENT.011.200–209.DSK`** (`button/top-bar`) | CNTRL-T-067, #768, 2026-12-26 |
| Renamed | `SHL.ENT.011.027.DSK` label `widget-card` | **`bento/command-card`** (same code) | CNTRL-T-067, #768, 2026-12-26 |
| Renamed | `SHL.ENT.011.045.DSK` label `dashboard-slot-card` | **`bento-slot-card`** (same code) | CNTRL-T-067, #768, 2026-12-26 |
| Renamed | `PLG.TPO.310.101.DSK` label `tempo-widget` | **`tempo-bento`** (same code) | CNTRL-T-067, #768, 2026-12-26 |
| Renamed | `SHL.SET.070.014.DSK` label `content-model` | **Types & Properties** (same code) | CNTRL-T-067, #768, 2026-12-26 |
| Retired | `SHL.WGT.110.001.DSK` | `widget/header` archived `1088:1719` | CNTRL-T-067, #768, 2026-12-26 |
| Retired | `SHL.WGT.310.001.DSK` | `widget/container` archived `1088:1724` | CNTRL-T-067, #768, 2026-12-26 |
| Dropped | Stale claim `SHL.ENT.011.143.DSK` removed | **`file-dropzone`** live in Team Library | CNTRL-T-067, #768, 2026-12-26 |

## 2.3.0 — 2026-12-25

Codes for shared components that had none. Approved by Powerline, 2026-12-25 (dewey.md §8.7).

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added | `SHL.ENT.011.077.DSK` | avatar | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.078.DSK` | tag-pill | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.079.DSK` | icon-tile | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.080.DSK` | empty-note | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.081.DSK` | key-cap | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.082.DSK` | pin-cells | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.083.DSK` | color-swatch | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.084.DSK` | settings-row | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.085.DSK` | settings-card | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.086.DSK` | section-title | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.087.DSK` | menu-surface | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.088.DSK` | inline-note | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ENT.011.089.DSK` | text-link | CNTRL-T-050, 2026-12-25 |
| Added | `SHL.ARL.420.001.DSK` | New object menu | CNTRL-T-050, 2026-12-25 |

## 2.2.1 — 2026-12-25

Inspector renamed Context Rail, and three 2.2.0 codes renumbered off slots that were already reserved. Approved by Powerline, 2026-12-25.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Renamed | `SHL.INS` (Inspector, retired) | **`SHL.CXR`** (Context Rail); CCC.III.PPP carry over | CNTRL-T-050, 2026-12-25 |
| Renamed | `SHL.INS.110.101.DSK` (inspector-section-header) | **`SHL.CXR.110.101.DSK`** (context-rail-section-header) | CNTRL-T-050, 2026-12-25 |
| Renamed | `SHL.ARL.110.201.DSK` (app-rail/workspace-header) | **`SHL.ARL.110.204.DSK`**; `110.201` stays the Space Overview button | CNTRL-T-050, 2026-12-25 |
| Renamed | `SHL.ARL.230.104.DSK` (widget · Bin) | **`SHL.ARL.230.106.DSK`**; `230.104` stays per-member favorites | CNTRL-T-050, 2026-12-25 |
| Renamed | `CVS.QRY.270.102.DSK` (graph-node) | **`CVS.QRY.270.105.DSK`**; `270.102` stays the Space graph (#229) | CNTRL-T-050, 2026-12-25 |

## 2.2.0 — 2026-12-14

Second Figma component pass on Powerline's approval (dewey.md §8.6).

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added | `SHL.ARL.110.201.DSK` | app-rail/workspace-header (draft) | CNTRL-T-050 |
| Added | `SHL.ARL.230.104.DSK` | widget · Bin | CNTRL-T-050 |
| Added | `SHL.ARL.240.201.DSK` | bin-page | CNTRL-T-050 |
| Added | `SHL.ARL.420.206.DSK` | app-rail/workspace-menu (draft) | CNTRL-T-050 |
| Added | `SHL.ENT.011.074.DSK` | list-item (primitive, replaces menu/base-row) | CNTRL-T-050 |
| Added | `SHL.ENT.011.075.DSK` | app-pin (Start menu; dock stays icons only) | CNTRL-T-050 |
| Added | `SHL.ENT.011.076.DSK` | badge (remote component; tag only, on Row · Badges) | CNTRL-T-050 |
| Added | `SHL.INS.110.101.DSK` | inspector-section-header | CNTRL-T-050 |
| Added | `SHL.SET.070.013.DSK` | settings-window | CNTRL-T-050 |
| Added | `SHL.SET.070.014.DSK` | content-model | CNTRL-T-050 |
| Added | `CVS.BLK.150.102.DSK` | object-row | CNTRL-T-050 |
| Added | `CVS.QRY.260.205.DSK` | calendar-day | CNTRL-T-050 |
| Added | `CVS.QRY.260.206.DSK` | calendar-event | CNTRL-T-050 |
| Added | `CVS.QRY.270.102.DSK` | graph-node | CNTRL-T-050 |
| Added | `CVS.SCM.010.101.DSK` | type-header | CNTRL-T-050 |
| Added | `CVS.SCM.400.103.DSK` | template-card | CNTRL-T-050 |
| Added | `PLG.BNK.410.002.DSK` | bank-option-card | CNTRL-T-050 |
| Added | `PLG.BNK.410.402.DSK` | bank-account-select | CNTRL-T-050 |
| Added | `PLG.BNK.510.102.DSK` | connected-bank-row | CNTRL-T-050 |
| Note | 15 Figma components | Mapped to existing codes, listed in dewey.md §8.6 | CNTRL-T-050 |

## 2.1.0 — 2026-12-14

89 Figma Team Library components get codes (dewey.md §8.5): atoms `SHL.ENT.011.028–073`, `SHL.WGT` widget slots, `SHL.TTL`, `SHL.STM`, `SHL.ARL.420.205`, and `CVS.BLK`/`SCM`/`QRY`/`TBL`/`GPH` menu, editor and layout slots. The full list is the §8.5 table (CNTRL-T-050).

## 2.0.5 — 2026-12-14

`CVS.SHR` slots renumbered (CNTRL-T-049). No new codes.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Moved | `CVS.SHR.110.101`, `110.102`, `210.101` to `210.103`, `210.401`, `230.201`, `250.101`, `250.401`, `270.101`, `410.401`, `420.401`, `910.101` | **`SHL.SHR.*`** (same CCC.III.PPP) | CNTRL-T-049 |
| Moved | `CVS.SHR.220.101`, `220.201`, `220.202`, `230.202` | **`ENG.MBR.*.COR`** (same CCC.III) | CNTRL-T-049, #137 |
| Note | Duplicates | None of the old slots duplicated an existing `SHL.SHR` or `ENG.PRM` slot, so nothing was folded | CNTRL-T-049 |

## 2.0.4 — 2026-12-14

Open decisions approved by Powerline. No new codes.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Approved | `CVS.SHR` split | **`SHL.SHR`** = share dialog (UI); **`ENG.PRM`** = permission rules (security logic). Existing `CVS.SHR.*` slots not renumbered yet | #136, #137, #159, #322 |
| Approved | `ENG.MBR` (Members & Roles) | Space members; `CVS.SHR.220.201` maps to `ENG.MBR.220.201` | #137 |
| Fixed | Organization slot | Stays **`ENG.VLT.310.206`**; `docs/catalog/types.md` corrected from `310.202` | #428 |

## 2.0.3 — 2026-12-14

Agent chat and title bar (CNTRL-T-048). No new codes.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Retired | `AGT.CTK` (Central Talk) | **`PLG.CHT`**: agents join the chat plugin as participants; agent chat depends on `PLG.CHT`. Voice slots `650.101` to `650.105` now `PLG.CHT.650.10x` | CNTRL-T-048 |
| Moved | `SHL.TOP.100.101`, `115.101` to `115.103`, `410.101`, `410.102` | **`SHL.TTL.*`** (same CCC.III.PPP); `SHL.TTL` legend adds the window controls | CNTRL-T-048, #335 |

## 2.0.2 — 2026-12-13

Crosswalk renames applied in code, tests (names and files), registries and docs (#437, #438, #439, PR for CNTRL-T-045 to 047). Codes and CCC.III.PPP numbers follow the 2.0.0 crosswalk; no new codes.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Renamed | `ENG.VEC` | **`AGT.VEC`** applied in code | CNTRL-T-045, #437 |
| Renamed | `PLG.BYK`, `PLG.VCE`, `PLG.CTK` | **`AGT.BYK`**, **`AGT.VCE`**, **`AGT.CTK`** applied in code | CNTRL-T-046, #438 |
| Moved | `TOL.LDG` | **`APP.LDG`** (Ledger) applied in code | CNTRL-T-047, #439 |
| Moved | `TOL.BIL` | **`PLG.INV`** (Invoicing) applied in code | CNTRL-T-047, #439 |
| Renamed | `TOL.VOT` | **`TOL.POL`** (Polls) applied in code | CNTRL-T-047, #439 |
| Renamed | `TOL.CAL` | **`TOL.CLC`** applied in code | CNTRL-T-047, #439 |
| Renamed | Company (type name in code, `ObjectType::Company`) | **Organization** (`ObjectType::Organization`; stored key `organization`, legacy `company` still read). Slot unchanged, see conflict note in the PR | #428 |

## Proposed — 2026-12-13

Proposed only, in `dewey-proposed.md`; not in `dewey.md` until Powerline approves.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Added (proposed) | (none) | **`APP.HME`** Home Assistant app | CNTRL-F-134, #434 |
| Added (proposed) | (none) | **`APP.BRW`** Internal Browser | CNTRL-F-135, #435 |

## 2.0.1 — 2026-12-13

Label rename only, no code changes (CNTRL-T-040, #368, PR #433). Codes are unchanged; titles and one path change.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Renamed | `AGT.CMD` title "Global Pepper HQ Space" | **"Global Agent CC Space"** (code `AGT.CMD` unchanged) | CNTRL-T-040, #368, PR #433 |
| Renamed | `AGT` layer title "Pepper AI & Agent Spaces" | **"Central agent & Agent Spaces"** (layer `AGT` unchanged) | CNTRL-T-040, #368, PR #433 |
| Renamed | `SHL.CHN.120.201`, `SHL.TOP.150.101`, `SHL.TOP.150.201` item titles ("Pepper HQ", "Pepper idle", "Ask Pepper") | **"Agent CC"**, **"Central agent idle"**, **"Ask Central Agent"** (codes unchanged) | CNTRL-T-040, #368, PR #433 |
| Moved | `AGT.RTR` path `plugins/ai/src/agent/pepper.rs` | **`plugins/ai/src/agent/central_agent.rs`** (code unchanged) | CNTRL-T-040, #368, PR #433 |

## 2.0.0 — 2026-12-13

Catalog files added (CNTRL-F-133, #428): `docs/catalog/types.md`, `docs/catalog/properties.md`, and
`docs/catalog/templates.md` (starter templates, 2026-12-27) define the `ENG.VLT.310.<NNN>.<SFX>` and `ENG.VLT.320.<NNN>.<SFX>` codes (suffix in the platform slot: COR, DEV, CRT, LIF, CMB, CRM, FIN, MED, GIG, ORG, LAB, LRN, PLN, PHO, RCP). They renumber the old catalog slots; the old codes in `docs/content-model` and in code stay until #428 aligns them.

Applied in code, tests and docs (#425, PR #376): `SHL.HST`→`SHL.ENT`, `ENG.XRT`→`ENG.EXT`, `TOL.TIM`→`PLG.TPO`, `CVS.PNL`→`SHL.PNL`, `ENG.OPS`→`DEV.OPS`, `ENG.QAH`→`DEV.TST`, `PLG.AIX`→`AGT.RUN`/`AGT.VCE`/`AGT.CTK` (test files renamed to match; registries `v4-modules.yaml` and `v4-platforms.yaml` updated). Not yet applied in code: the other renames and moves in the table (for example `ENG.VEC`→`AGT.VEC`, `PLG.BYK`/`PLG.VCE`/`PLG.CTK`→`AGT.*`, `TOL.LDG`→`APP.LDG`).

Source: CNTRL-T-042 (#375, PR #376). Full legend of every module: [`dewey.md`](dewey.md) §9.2. CCC.III.PPP numbers carry over unchanged on renames and moves.

| Type | Old / code | New / note | Source |
|---|---|---|---|
| Moved | `SHL.APP` (module) | **`APP`** layer + per-app `APP.<MMM>` modules | #366, PR #367 |
| Moved | `MKT.SKL` (module) | **`AGT.SKL` (proposed)** | #366, PR #367; Joshua 2026-12-12 |
| Moved | `APP.SKL` (module) | **`AGT.SKL` (proposed)** | #366, PR #367; **Approved by Joshua (Powerline), 2026-12-12** |
| Retired | `MKT.CNP` (module) | **(withdrawn)** — no separate Connectors tab; list on **`MKT.PLG` (Plugins Tab)** with other plugins | #366, PR #367; decision §1 withdrawn Joshua 2026-12-12 |
| Retired | `MKT.EXT` (module) | **(withdrawn)** — unified Marketplace; no separate Extensions tab/view | #366, PR #367; decision §2 revised Joshua 2026-12-12 |
| Moved | `COM` layer | **`HUB` layer** | #366, PR #367 |
| Renamed | `SHL.HST` (Window Host & Design Tokens, retired) | **`SHL.ENT`** (Vault Entry) | CNTRL-T-042, #375, 2026-12-13 |
| Renamed | `SHL.CHN` (Zone 1 Channels Rail, retired) | **`SHL.DOK`** (Dock) | CNTRL-T-042, #375, 2026-12-13 |
| Renamed | `SHL.SPC` (Zone 2 Space Sidebar, retired) | **`SHL.ARL`** (App Rail) | CNTRL-T-042, #375, 2026-12-13 |
| Renamed | `SHL.TOP` (old title bar meaning) | **`SHL.TTL`** (Title Bar); `SHL.TOP` (Top Bar) is reused for the new top bar | CNTRL-T-042, #375, 2026-12-13 |
| Renamed | `SHL.RSB` (Zone 5 Right Sidebar, retired) | **`SHL.INS`** (Inspector) | CNTRL-T-042, #375, 2026-12-13 |
| Renamed | `CVS.CLD` (stub, never adopted) | **`CVS.CAL`** (Calendar View) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `CVS.SHR` (Privacy & Sharing, retired) | **`ENG.PRM`** (Permissions & Sharing Data) + **`SHL.SHR`** (Share) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `CVS.PNL` (Plugin Panels, retired) | **`SHL.PNL`** (Panels) | CNTRL-T-042, #375, 2026-12-13 |
| Renamed | `ENG.XRT` (Wasm/IPC Host, retired) | **`ENG.EXT`** (Extension Host) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `ENG.VEC` (Vector Store, retired) | **`AGT.VEC`** (Vector Store) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `ENG.OPS` (DevOps & Docs, retired) | **`DEV.OPS`** (DevOps & Docs) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `ENG.QAH` (Smoke QA, retired) | **`DEV.TST`** (Smoke Tests) | CNTRL-T-042, #375, 2026-12-13 |
| Renamed | `TOL.CAL` (Finance & Tax Calculators, retired) | **`TOL.CLC`** (Finance & Tax Calculators) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `TOL.TIM` (Time-Engine, retired) | **`PLG.TPO`** (Tempo, pre-installed plugin) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `APP.TIM` (candidate, retired) | **`PLG.TPO`** (Tempo); watch and phone are platform suffixes | CNTRL-T-042, #375, 2026-12-13 |
| Retired | `PLG.TPO` (Tempo, proposed earlier the same day, withdrawn) | **`PLG.TPO`** (Tempo); `TMP` stays reserved for templates | CNTRL-T-042, #375, 2026-12-13 |
| Retired | `APP.WOS`, `APP.PHN` (proposed earlier the same day, withdrawn) | **`PLG.TPO`** with platform suffix `.AND` / `.MOB` | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `PLG.AIX` (Central AI Plugin, retired) | **`AGT`** (the optional crate itself); old slots re-mapped later | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `PLG.BYK` (Bring-Your-Own Keys, retired) | **`AGT.BYK`** (Bring-Your-Own Keys) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `PLG.VCE` (Voice Providers, retired) | **`AGT.VCE`** (Voice Providers) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `PLG.CTK` (Central Talk, retired) | **`AGT.CTK`** (Central Talk) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `APP.AGT` (Agent CC, deprecated) | **`AGT`** (Agent CC UI is `AGT.CMD`) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `APP.AGT.210.201.DSK` (Agent CC canvas slot, deprecated) | **`AGT.CMD.210.209.DSK`** | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `AGT.ARB` (CRDT Conflict Arbiter, retired) | **`SHL.CFL`** (Conflict Card) | CNTRL-T-042, #375, 2026-12-13 |
| Renamed | `AGT.DRW` (Co-Pilot Drawer, retired) | **`AGT.CTK`** (voice parts) and **`AGT.CMD`** (drawer chrome, object-context chat) | CNTRL-T-042, #375, 2026-12-13 |
| Renamed | `AGT.OBJ` (Agent Object View) | **`AGT.PRF`** (Agent Profile); all `AGT.OBJ.*` sub-codes keep CCC.III.PPP | CNTRL-T-042, #375, 2026-12-13 |
| Dropped | `APP.HST` (Shell App, candidate) | dropped; the shell stays core (`SHL`) | CNTRL-T-042, #375, 2026-12-13 |
| Dropped | `APP.SRV` (Server App, candidate) | dropped; the server stays core (`ENG.SRV`) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `APP.GIT` (GitHub Kanban App, candidate) | **`PLG.GIT`** (GitHub, full plugin) | CNTRL-T-042, #375, 2026-12-13 |
| Renamed | `MKT.THB`, `MKT.TPK`, `MKT.TTL`, `MKT.TPL` (the four old tab codes) | `MKT.HUB`, `MKT.PCK`, `MKT.TOL`, `MKT.PLG` (plugins) or `MKT.TMP` (templates) | PR #367, folded into one row 2026-12-13 |
| Renamed | Company (type, `ENG.VLT.310.206`) | **Organization** (short form Org), same slot | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `CVS.SHR.220.201.DSK` (Members list, #137) | **`ENG.MBR.220.201`** (members, data) with a Members page in Space settings (`SHL.SET`) | CNTRL-T-042, #375, 2026-12-13 (needs approval) |
| Renamed | `SHL.TOP.140.101.DSK` (sync pill, old title bar code) | **`SHL.ARL.140.101.DSK`** (top right of the app rail) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `TOL.LDG` (Ledger-Finance, retired) | **`APP.LDG`** (Ledger) | CNTRL-T-042, #375, 2026-12-13 |
| Moved | `TOL.BIL` (Billbot Invoicing, retired) | **`PLG.INV`** (Invoicing) | CNTRL-T-042, #375, 2026-12-13 |
| Retired | `APP.BIL` (proposed earlier the same day, withdrawn) | **`PLG.INV`** (Invoicing) | CNTRL-T-042, #375, 2026-12-13 |
| Renamed | `TOL.VOT` (Community-Engine Voting, retired) | **`TOL.POL`** (Polls) | CNTRL-T-042, #375, 2026-12-13 |
| Added | `SHL.TUT` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `SHL.TOP(new` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `top` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `bar)` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `SHL.WGT` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `SHL.STM` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `SHL.SHR` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `SHL.NTF` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `CVS.COE` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `CVS.TBL` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `CVS.KAN` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `CVS.CAL` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `CVS.GRD` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `CVS.GPH` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `ENG.PRS` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `ENG.MBR` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `ENG.SWM` | post-MVP | CNTRL-T-042, #375, 2026-12-13 |
| Added | `ENG.RDV` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `ENG.RET` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `ENG.SRH` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `ENG.PRM` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `DEV` | new layer: DEV.OPS, DEV.TST | CNTRL-T-042, #375, 2026-12-13 |
| Added | `TOL.CLK` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `TOL.TMR` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `TOL.POL` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `PLG.INV` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `PLG.PAY` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `PLG.TAX` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `PLG.GIT` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `PLG.CHT` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `PLG.BRD` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `PLG.TPO` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `AGT.RUN` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `AGT.SKL` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `HUB.HST` |  | CNTRL-T-042, #375, 2026-12-13 |
| Added | `MKT.APP` |  | CNTRL-T-042, #375, 2026-12-13 |

## 1.0.0 — 2026-12-12 and earlier

Version history before 2.0.0: see the Changelog at the bottom of [`dewey.md`](dewey.md) (pre-semver history included).
