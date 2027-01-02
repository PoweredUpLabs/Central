# Changelog

All notable changes to Central are recorded here, newest first. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

- Build stamps (`vYY.MM.DDbX`) and the public SemVer line are defined in
  [`docs/versioning/versioning.md`](docs/versioning/versioning.md).
- UI kit component versions have their own log:
  [`docs/versioning/ui-kit-changelog.md`](docs/versioning/ui-kit-changelog.md).
- **Agents:** read [`docs/status/current-focus.md`](docs/status/current-focus.md)
  before starting work. It says what is in flight and what not to overwrite.

Every entry names its pull request or branch. "Open" means not merged into
`staging` when the entry was written; check the PR for its current state.

## [Unreleased]

- CNTRL-F-356, CNTRL-F-405, CNTRL-F-358 (#677, #736, #679, `claude/project-thread-smuqjk`): a type's own page (`CVS.SCM.010.003.DSK`, Figma `1678:10544`) opens from Settings as a grid with one row per object, with Reset, Templates, Edit type, a direct Properties menu that shows and hides columns, and a split New button. A property's page (`SHL.RAL.230.002.DSK`, Figma `1678:11337`) shows every object that has it, with Property options (`SHL.RAL.260.001.DSK`) beside it: add, drag or arrow-key move and delete options (`CVS.SCM.230.209.DSK`, `CVS.SCM.230.211.DSK`), open as an object, duplicate (`SHL.RAL.260.204.DSK`), delete. Back and Forward include both pages. Also fixed: the Open button on a type's row in Settings did nothing but open the editor, and the view menus lost the keyboard.
- CNTRL-T: New branch flow (agent branch → batch branch `VYY.MM.DD.BX` → `dev` → `staging`): agents branch from `dev`, open PRs into the current batch branch and never merge; new `branch-flow` check (`.github/workflows/branch-flow.yml`) fails a PR into `dev` unless it comes from a batch branch and into `staging` unless it comes from `dev`.
- CNTRL-F: Rename `rail/space-rail.slint` → `rail/left-side-rail.slint` (inlining `DemoLeftSideRail` in `overhaul-demo.slint` and removing `LeftSideRail` from `screen_reach_allowed.txt`), rename `toggle-space-rail` → `toggle-left-side-rail`, `sync_space_rail` → `sync_left_side_rail`, `shl_ral_020_001_space_rail_anytype_layout` → `shl_ral_020_001_left_side_rail_anytype_layout`, update live `space-rail` / `Space rail` comments, docs, wiring map (`library.json`), and Dewey live rows (**10.0.5**) (#1131, `feat/1131-rename-left-side-rail`).
- CNTRL-T: Rename "Agent CC" / "Agent Command Center" (`AGT.CMD.210.201.DSK`, `SHL.DOK.120.201.DSK`) UI strings, AI plugin chrome, tests, docs, wiring map, and Dewey live rows (10.0.4) to "Agents Central"; internal pin ID `"agent_cc"` unchanged (#1126, `feat/1126-rename-agents-central`).
- CNTRL-F: Rename Home "Command Center" dashboard (`SHL.BNT.240.101.DSK`, `SHL.DOK.110.201.DSK`) UI strings, tests, docs, wiring map, and Dewey live rows (10.0.3) to "Home"; internal scope/pin ID `"command_center"` unchanged (#1132, `feat/1132-rename-home-dashboard`).
- CNTRL-F-395: Rebuild `AllObjectsPage` (`CVS.QRY.210.101.DSK`) 1:1 from Figma `993:20861` / `1234:8733` (28px Bold header, view toolbar with 5 ghost 40px icon buttons and split `+ New ▾` button, 52px filter/sort bar with `Type`/`Status` chips, outlined `+ Filter` / `+ Sort` / `× Clear` pills and `1. Status ↑` sort chip, and 6-column table with 1px hairlines, status chips and 20px owner avatars), wire into `SpaceSidebar` and `CentralShell` with live vault-backed `refresh_all_objects`, remove from `screen_reach_allowed.txt`, and add click-through + screenshot test `cvs_qry_210_101` (#716, `feat/716-all-objects-page`).
- CNTRL-F-490: Add semantic shadow and scrim tokens (`color-shadow-{soft,medium,dark,strong,deep,heavy}`, `color-scrim-{subtle,light,medium,,dark,heavy}`) to `CentralTokens` and replace all 40 non-string raw hex color literals across `apps/central-shell/ui/**/*.slint` while keeping test-asserted hex string literals unchanged (#1196, `feat/1196-replace-raw-hex-tokens`).
- Build `NotificationInbox` (`SHL.NTF.010.001.DSK`, `SHL.NTF.310.001.DSK`) 1:1 from Figma `1322:7419` (in Space rail) and `1362:5024` (collapsed-rail 320px popover), enable the top-bar notification bell (`SHL.TOP.140.104.DSK`) with circular purple unread badge + `accessible-enabled`, add `UiNotification` + Rust mark-read handlers in `topbar.rs`, fix Slint 1.18 zeroed per-corner pill radius on plain `Button` instances caused by `ButtonGroup` overrides (`components/button.slint`), and add headless click-through + screenshot test `shl_ntf_010_001` (#943, `feat/943-notification-inbox`).
- Rebuild `CentralMenu` (`SHL.TTL.410.101.DSK`) 1:1 from Team Library node `313:401` (280px borderless `#18181B` card, 9 `ListItem` rows in 4 groups with Material Symbols icons, `MenuDivider` hairlines, neutral white text, and `Ctrl+,` / `Ctrl+L` / `Ctrl+Q` hints), wire all 9 actions + Escape/click-outside dismiss to the title-bar brand lockup, add headless click-through + screenshot test `shl_ttl_410_101`, and remove it from `screen_reach_allowed.txt` (#694, `feat/694-wire-central-menu`).
- App version is now 0.1.0.
- CNTRL-F-008: adding a property an object already has (`CVS.BLK.120.202`) now does nothing instead of replacing the stored value with an empty one.
- **Template share nits** (#1187, #1137 follow-up): real vault/share data; Join in Share when marketplace off; permissions popover from the template editor; banner switch, button edge and focus-ring contrast; hide full-screen type editor (keep type draft) and close space settings on template open; publish name tracks renames; legacy template lock; `shl_ral_330` / `cvs_scm_220_201_share` tests.
- Editor property/status pickers and Dec 31 Figma alignment (`CVS.BLK.420.101`, `CVS.SCM.420.101`, add-property overlay, table block, conflict card; CNTRL-F-008, #1141, branch `cursor/editor-pickers-1141-c10d`).
- CNTRL-F-008 (#1186): Hide the Pinned bento on Home and Space Overview while pin-to is paused (#1150); Today uses an independent column at bento span 10 (632px); regular bentos keep a 168px minimum and the dashboard scrolls vertically.
- **Buttons** (#1185): the Delete and Cancel buttons in the property edit sidebar have a 1px `CentralTokens.color-border-strong` outline; Cancel was previously borderless (`type-edit-sidebar.slint`, `CVS.SCM.230.210.DSK`, `SHL.RAL.260.001.DSK`).
- Border Rule C (#1184): borderless invoice slash embed card at rest; privacy filter chips borderless (selected fill only); task title checkbox 1px resting border (`tol-bil.slint`, `settings-privacy.slint`, `cvs-blk.slint`).
- **Release script** (#1183): fix listing GitHub release assets, omit the .deb from release notes with `--no-deb`, and stop falling back to the current time for `SOURCE_DATE_EPOCH`; the deprecated release workflow's .deb job installs git and sets that timestamp.
- CNTRL-F-008: Retire Dec 12 colour tokens — Team Library accent/fill `#6E0ACD`, on-fill `#FFFFFF`, focus/border `#6E0ACD`, canvas/surface background `#121214` (replacing `#E0B6FF`, `#481271`, `#070708`); token names unchanged; link and accent **text/icons** on dark surfaces use `color-accent-text-accent` (`#D8B4FE`); fills, borders, focus and selection stay `#6E0ACD`; text on accent fills uses `color-on-accent`.
- **New space flow** on the home page (`SHL.DOK.410.201`, `SHL.SET.010.002`, #1136): Figma-aligned details dialog (400px), template picker step (608px, with Browse marketplace row), and new-vault kind page; outlined Cancel, accent Create, borderless cards.
- **Testing** (`DEV.OPS.020.202.BLD`, #1180): GitHub Actions for checks and releases is deprecated in favour of local, RAM-limited checks on Deandra and Cara; website publishing stays enabled. `dev_ops_020_202` now checks that workflows start only by hand (`workflow_dispatch`), and the docs describe local-only checks.
- **Home Page** rail section menus, item context and catalog search overlays, Settings **New** menu, property format menu, and home type query views (`SHL.RAL.410.105`, `CVS.BLK.430.105/106`, `SHL.RAL.230.003/004`, `SHL.RAL.420.205`, `CVS.SCM.420.101`, `CVS.QRY.210.101`; #1138, `cursor/home-rail-query-overlays-7a88`).
- CNTRL-F-461 (#1134): outlined secondary buttons use `CentralTokens.color-border-strong`; Cancel actions use `ButtonStyle.outline`; Border Rule C drops resting borders on modal cards, the mobile nav bar and avatars in the touched shell files.
- **Agents** (`plugins/ai/ui/agt/`, #1143): Agents Central naming, Google Messages–style chat bubbles (accent/tint right, surface/elevated left, 85% max width), Border Rule C on cards and hub chrome, outlined secondary actions on approval and undo controls.
- Vault entry onboarding Slint parity with Dec 31 Figma (Border Rule C, outlined secondary): `entry-choices.slint`, onboarding screens, and no-key-store dialog (`CNTRL-F-008`, #1140).
- Extension hub, account menu, and switch vault Slint aligned to Dec 31 Figma (Border Rule C, outlined secondaries, extension header on/off switch, floating account menu, switch vault copy and layout) (`EXT.MGR.010.001`, `SHL.STM.410.005`, `SHL.STM.410.006`, #1139).
- **Template share & marketplace** (#1137): Template banner Share, shell-level share/join overlays, Figma copy and purple chips; marketplace publish UI behind `CentralUiBridge.marketplace_enabled` (false for 0.1.0); Join Central Network and honest coming-soon notices (`CVS.SCM.220.201.DSK`).
- **Central Network** (#1129): vault ID and network signing key derive from the wrap key (`ENG.NET.110.201.COR`); opt-in username registration behind `CentralNetworkBridge` and `MockCentralNetworkRegistry` (`ENG.NET.110.202.COR`); bridge API documented for the Join Central Network dialog (#1137).
- CNTRL-F-008: Debian/Ubuntu `central-<stamp>-amd64.deb` (`central-desktop`) via `scripts/release.sh deb`, built in ubuntu:22.04 for glibc 2.35; Arch pacman unchanged (#1181, `cursor/debian-deb-package-271a`).
- CNTRL-F-460: `screen_reach` allowlist — drop `MenuSectionLabel` now that the shell shows it in the new-type flow.
- **Views page 4 Figma parity** (`CNTRL-F-008`, #1142): Space settings Members nav; type page via Open (Templates; no sample rows); filter overlay per `4160:83604` (Operator, Date preset, searchable property labels); property format menu labels + File in `PropertyDialog`; property-options panel closes (button, backdrop, Escape, leaving the page); no sample members; removed dead filter/tab menu components; merged `staging` (#1175) (cursor/cntrl-f-1142-views-parity-c3e3).
- Wiring map refresh from Figma Wiring page trim-and-keep (Dec 31, CNTRL-F-008, #997): 86 wiring rows (TI-2, TI-7 added), 27 ANSWERED notes, left/right side rail labels; regenerated `docs/design/wiring/`.
- **Left / right side rails** (CNTRL-T-077, #905): Slint `LeftSideRail` at `ui/rail/left-side-rail.slint`; Dewey 10.0.2 prose uses Left/Right side rail; wiring data matches Figma (`space-rail/workspace-header`, `space-rail/space-menu`, `right-side-rail*`).
- Docs: Screens & Workflows Figma workflow — drafts on **Drafts** (`4434:4`), approved frames on numbered Dewey pages, empty `---` headers, deprecate drafts to **References** (`AGENTS.md`, `figma-to-slint-pipeline.md`).
- Board cards show their date (red once it has passed), priority, assignee, project and a Done box (`CVS.QRY.220.205`, #662).
- **Grid view** (`CVS.QRY.210.201`, #643 to #645, #648, #649): a saved view's grid now shows its property columns, with a menu on each column header (align, summaries, hide; `CVS.TBL.410.101`), drag or Shift+arrow width, and a row that selects, opens and works by keyboard. The layout button and view settings open **Layout** and **Properties** menus (`CVS.QRY.410.202`, `CVS.QRY.410.203`), and the temporary column, wrap and summary buttons are gone (claude/project-thread-lacre5).
- "Widget" is now **Bento** (dashboards and side rails, `SHL.BNT`, `SHL.RAL.350`) or **panel** (the Layout, Templates and Properties frames, `SHL.RAL.320`–`340`) in the app, code, docs and Dewey 10.0.1. Data saved under the old names still loads. Plugin authors: the proposed surface kind `widget` reads `bento` (claude/project-thread-l53ncd).
- Editing type sidebar, properties (`SHL.RAL.340`, Properties widget, #206): a row drags by its handle with a line showing where it lands (clicking the handle still works); a property added with + or **New property** beside an open object waits for Save; the + list scrolls; an added property leaves Found in objects at once. A mouse drag no longer scrolls that sidebar; the wheel does (claude/project-thread-ff5zpq).
- **Types**: new vaults keep Audio, Video and Organization as default types (Audio is `ENG.VLT.310.251.COR`, Video `ENG.VLT.310.252.COR`, dewey 10.0.0). Participant is now a property that points at profiles (`ENG.VLT.320.134.COR`), not a type (claude/project-thread-d21p90).
- The object tab arrows and × now work (`SHL.TTL.115.101`), leaving Editing type with unsaved changes asks first (`SHL.RAL.250.207`), and installing a type pack no longer makes a hidden second vault (`CVS.SCM.250.201`) (claude/project-thread-d21p90).
- GitHub's app test runs reach the tests again: they build one at a time, so the runner is no longer cut off, and the Arch run has a font to draw with (`DEV.OPS.020.202` workspace tests, claude/project-thread-e757h9).
- **App lock** (`SHL.SET.250.304`, #553): an open dropdown, space menu or left rail section menu now closes when Central locks, instead of staying over the lock screen. Two out-of-date vault tests now unlock with the PIN or password, as launch does (claude/project-thread-e757h9).
- Choosing a vault folder under a file on Linux now says Central can't write there (`SHL.SET.240.202` vault location). Stale tests for the seeded Book, Movie and Recipe types and the catalog Dewey codes are up to date (claude/project-thread-d21p90).
- Design: the marketplace window no longer has an Installed tab; the extension hub lists what is installed and the Tools tile opens it. `EXT.MGR.210.201` is retired (claude/project-thread-pz6uad).
- Extension hub in the app (`EXT.MGR.010.001`, Extensions: manager): Start menu · Extensions now lists what is installed by kind in the side rail, with search, each item's own settings, Remove with a confirm, and an empty state (claude/project-thread-um66pu).
- Extension hub design (Figma): list and details layout with a screen for each kind of extension, turned off, remove and nothing installed; five new `EXT.MGR` (Extensions: manager) codes (claude/project-thread-pz6uad).
- Search window: the arrow keys now scroll the list to the highlighted row (`SHL.TOP.120.301`, claude/project-thread-kl84oy).
- Tests: the plain `agt` run no longer panics with no case, the shared state folder test accepts a re-sealed device file, and the object page test follows Figma, where the type icon starts at the body edge and the title follows it (claude/staging-red-tests).
- Tests: the shell tests that wait for a refresh now wait up to 60 seconds, because a debug build takes about 14 seconds to refresh after a click (claude/scm-250-201-wait).

- Timeline: click the line beside an undated row to date it, drag a bar's left end to change its start, and lanes follow the property's option order. Timeline, Schedule and Calendar say when they show only the first rows (CNTRL-F-048, claude/timeline-leftovers).
- CNTRL-F-016 part 3 (#142, branch `claude/cntrl-f-016-acp-core`, Rust core of PR #328): ACP adapter (`AGT.RTR.210.502.COR`, `plugins/ai/src/agent/acp.rs`) and outside MCP client (`AGT.RTR.210.503.COR`, `plugins/ai/src/agent/mcp_client.rs`, rmcp). Outside tools ask by default. Tool loop (`plugins/ai/src/agent/tool_loop.rs`): `ChatMessage` carries tool calls and results; the OpenAI wire serializes them and joins streamed tool-call fragments; ACP permissions and outside calls land on the run record. No app run path calls the loop yet; the Tool grants screen is not built.
- "I've lost my vault key" now leads to **Recover your vault key**: where this system keeps a saved key and how to get it, with a copyable script on Windows. It says so when there is no saved key or no steps for this system (`SHL.SET.050.004.DSK`, CNTRL-F-300, claude/cleaner-343-552-627).
- **CNTRL-F-437 Gallery view** (`CVS.QRY.240`, #882): cards show tag chips, a tint per card and a readable date, shrink in narrow windows, and scroll to the focused card.
- The host secrets files (`device.secrets`, `vault-key.secrets`) are no longer sealed under a passphrase built into the app. On a computer with a secure key store each is sealed under a random key kept there, and old files are moved over the first time they open. Without a key store they keep the old passphrase and the vault key must be protected by a password (CNTRL-B-027).
- Marketplace is now part of **Extensions**: codes move from `MKT` to `EXT.MKT` (Extensions: marketplace) and `EXT.MGR` (Extensions: installed hub), the Extension Host is `ENG.EXH`, and the app calls the area Extensions (claude/project-thread-f4ueea).
- Templates (#734): a new, empty note shows its type's templates under the first line: pick one by mouse or keyboard, search them, start blank, or make a new template. The "Choose a type" window lists the type's real templates too (`CVS.SCM.400.101`, `CVS.BLK.400.201`, claude/project-thread-smuqjk).
- An object made from a template now gets the template's text, not only its properties (`CVS.SCM.400.103`, claude/project-thread-smuqjk).
- Search bar: its hint text is no longer cut to "…" (`SHL.ENT.011.014`, claude/project-thread-smuqjk).
- Agent pages (#948): with AI on, Agent CC opens on the canvas with your agents, background tasks, what waits on you and procedural memory; from it you reach Waiting on you, one agent run with Undo, Local models, an agent's tool grants and its chat. `Ctrl+J` puts the chat beside the open object in the right side rail. It all lives in the AI plugin; a build without AI is unchanged (`AGT.CMD.210.201`, `.208`, `.205`, `.310.201`, `.010.001`, `AGT.PRF.310.201`, `.110.404`, `.210.501`, claude/project-thread-smuqjk).
- Undo on an agent run now has the run's steps to work from: the list of tool calls was dropped when a run was saved, and the AI plugin could not read its own runs back (`PLG.AIX.510.401.COR`, claude/project-thread-smuqjk).
- Search window: the row of key hints now stays on the bottom edge, however many results are listed (`SHL.TOP.120.301`, claude/project-thread-kl84oy).

- The host secrets files (`device.secrets`, `vault-key.secrets`) are no longer sealed under a passphrase built into the app. On a computer with a secure key store each is sealed under a random key kept there, and old files are moved over the first time they open. Without a key store they keep the old passphrase, and the vault key should be protected by a password. If the key store has lost the key, the file is set aside as `.old-1` and the recovery words open the vault again (CNTRL-B-027).
- Settings page list now follows Figma: General, Notifications, Security, Identity, Appearance, Editor, Language & region, Vault & storage, Devices, APIs & MCPs, Privacy & sharing, Key bindings, Shortcuts & help, Updates; Settings opens on General. New pages: General (Space name, icon, default type, shown for now), Notifications (switches kept for the session), Key bindings (Grouped or A to Z) (SHL.SET.080.006, SHL.SET.080.002, SHL.SET.070.015, claude/project-thread-8h54iv).
- Opening a vault made before encryption at rest now seals what was left readable: old change documents, state files, attached file bytes, thumbnails and the upgrade copies beside the vault. The vault details file, which holds the vault name, is sealed too (CNTRL-B-027, #1022, claude/project-thread-g7pe6c).

- Dewey: the types list and the app's seed data use the catalog's type codes (23 renumbered; Agent moved to `ENG.VLT.310.250.COR`) (claude/project-thread-dotzbo).

- Account menu in the start menu (click your name): Switch vault, which asks for the PIN or password first when one is set, and Sign out. Sign out moved off Settings · Security (`SHL.STM.410.005`, `SHL.STM.410.006`, claude/project-thread-8h54iv).

- Settings now follows the approved Figma changes: the vault key shows only under Security, Remove vault sits under Vault & storage, "API keys" is now "APIs & MCPs", and Shortcuts & help is Key bindings, listed A to Z with Ctrl+P search, Ctrl+F find and Ctrl+E new object (claude/project-thread-8h54iv).


- A new vault now creates every System and Default type and property in the Figma catalog (Audio, Bookmark, Book, Dashboard, Date, Item, Movie, Organization, Participant, Profile, Recipe and Video types; 40 more properties), so the left rail lists all eleven default types with no extra setup (claude/left-rail-default-types).

- Dewey: Book, Item, Movie and Recipe are `ENG.VLT.310.246.COR` to `.249.COR`; their old codes are retired (claude/project-thread-dotzbo).

- Catalog: Book, Item (was Grocery item), Movie and Recipe are default types, and "clip" is a synonym for Video. New vaults now create all four (claude/left-rail-default-types).

- The right rail's Properties panel works from the keyboard: Edit, Shared with, Hidden, Local and the add card take Tab, Enter and Escape, and the panel scrolls to what has the focus. **Who can see this** now opens beside the rail instead of on top of its rows, and stays open while you change a switch (CNTRL-F-319, claude/project-thread-gcypol).
- Setting up a vault: a red name or folder error now goes away as soon as you type again, on Name your vault, Name your group, Basic setup and Choose location (CNTRL-T-079, claude/project-thread-gcypol).
- Dewey: Profile is `ENG.VLT.310.109.COR` everywhere; `ENG.VLT.310.223.COR` is retired and not reused (claude/project-thread-dotzbo).

- Editing type follows its approved design: Cancel and Save on one line, menus for each Layout setting, template cards, and one `⋯` menu per property. It works from the keyboard alone and scrolls in small windows (CNTRL-F-400, claude/project-thread-smuqjk).
- Editing a type from the Object types list now opens the type's page: the canvas previews its layout as you change it, Editing type takes the right rail, and the left rail stays in view (CNTRL-F-404, claude/project-thread-smuqjk).
- Find in the open object: Ctrl+F opens a find bar (search field, "n of N" count, previous and next arrows, Esc or X to close). Ctrl+P and Ctrl+K open the search palette; Ctrl+F no longer does. The block holding the current match is highlighted as you step; matches are not marked word by word (CVS.BLK.440.101, claude/find-bar).
- Property catalog: Properties opens one A to Z list of every property in the catalog, with its property type and Add or Added, a jump strip and New property. Clicking an added property opens it (CNTRL-F-402, claude/project-thread-gcypol).
- Object type catalog: Object types opens one A to Z list of every type in the catalog, with its pack and Add or Added, a jump strip on the right, and New type. It works from the keyboard too. Clicking an added type opens it (CNTRL-F-354, claude/project-thread-gcypol).
- The object page now follows its type's Normal / Full width setting, and **Set layout width** in the object menu opens the 60% to 100% layout width slider (`CVS.BLK.430.104.DSK`, built from `standard-slider` `SHL.ENT.011.033.DSK`, as in the Team Library). The slider width lasts for the session; storing it needs a percentage property (claude/layout-width-slider).
- A computer with no secure key store now sees a plain warning on the save-your-key step: Central protects the key with a password or PIN instead, and says to update the system or hardware. Added `SHL.ENT.410.104.DSK` (CNTRL-B-027).
- A PIN or password now protects the vault key itself: the key leaves the OS credential store and is kept wrapped under it (Argon2id + AES-256-GCM). Central shows a lock screen at launch and opens the vault only after the password is entered (CNTRL-B-027).
- Settings · Security now follows Figma: App lock (PIN or password · Add, Auto-lock select, Lock Central now, Sign out) and Vault key · View, built from the library settings-row, Button and menu/select parts. "Lock now" locks Central (CNTRL-F-304, claude/signout-dialog).
- Settings · Security has a Sign out row. It opens the Sign out dialog with "Forget key on this device" (not ticked by default); signing out closes the vault, and Central restarts on Enter your key (CNTRL-F-304, #616, claude/signout-dialog).
- Agent rule: whoever takes a ticket says so on it, and a ticket nobody is actively working on goes back to To Do (claude/take-and-release-rule).
- Dewey: added `SHL.SET.080.007` (Space settings page · Properties) and retired `SHL.SET.080.005` (Removal history, now the History tab of the Bin page) (CNTRL-F-459, claude/project-thread-awas7w).

- Dewey 7.0.0: `CVS.DSH` is retired; dashboards are `SHL.BNT` in the taxonomy, docs, app, tests and wiring map (`cvs-dsh.slint` is now `shl-bnt.slint`) (claude/project-thread-kgnuag).
- Object types moves to its own code: `SHL.SET.080.001` is retired and the Types & Properties page is `SHL.SET.070.016` (claude/project-thread-kgnuag).
- The unused Home page (`home-page.slint`) is removed; the overhaul demo shows All Objects only (claude/project-thread-kgnuag).
- The Dock's host is named for the Dock: `channels.slint` is now `dock-host.slint`, `ChannelSidebar` is `DockHost`, and the channel-named ids that meant the Dock follow. Plugin channel pins keep their names (claude/project-thread-kgnuag).
- Gallery thumbnails and per-space backups are now sealed under a key derived from the vault key, and imported text runs from memory instead of a temp file. Older plain files still load (CNTRL-B-027, claude/vault-seal-thumbs-backups).

- JSON state files in the vault folder (device display, Space homes, property library and scopes, open Spaces, device session, recent items, device property values, file index, picker files) are now sealed under a key derived from the vault key. Older plain files still load and are sealed on the next write (CNTRL-B-027, claude/vault-seal-json-files).

- Agent rule: whoever takes a ticket says so on it, and a ticket nobody is actively working on goes back to To Do (claude/take-and-release-rule).

- Bin page follows its Figma frame: a toolbar and a grid with tick boxes, so several objects can be restored or deleted together; deleting several asks first (#884, claude/ral-bin-884).
- Docs: `docs/status/current-focus.md` brought up to 2026-12-28 (claude/current-focus-refresh).

- Tests: the window baseline knows the overhaul demo, and the screen reachability test runs inside the `smoke` binary, so both repo checks pass again (the rest of #260 still needed; claude/shell-test-leftovers).

- People are one Profile type: the old Person and Human types fold into it and stored objects carry over. Profiles gain Kind (Human or Bot) and a read-only Account that marks a real signed-in user (Owner or Member); merging duplicates keeps the one with the Account, and Contacts is a saved view (ENG.VLT.310.109.COR, claude/project-thread-x3qi10).
- Files, change payloads and key files are now sealed with AES-256-GCM (XAES-256-GCM) instead of XChaCha20-Poly1305. Data sealed before still opens; an older build can't read the new format (CNTRL-B-027, claude/vault-at-rest-aes).
- Left side rail: the default types (Bookmarks, Books, Collections, Files, Images, Items, Movies, Notes, People, Queries, Tasks) are always listed, A to Z, each with its icon, as in Figma; a new vault does not create Bookmarks, Books, Items, Movies or People yet (#377).
- Left side rail: a Pinned block at the top lists objects pinned at the rail root, apart from favorites; the Saved views section is hidden (#377).
- Left side rail tests now follow the Figma rail: sections Favorites, Types and Recent, a 256 px rail, and the Bin row code. A window with no vault bound now draws the default sections instead of none (#377).
- Left side rail: the Bin stays at the foot, level with the apps button; rows line up on new indents; types no longer show a count; the default space is called "Personal Space" (#377).
- A vault made before database encryption is now encrypted the first time it opens. The encrypted copy is checked against the original and a second encrypted backup is kept beside the vault before the plaintext database is replaced (CNTRL-B-027, claude/vault-at-rest-migration).

- A new vault's database, search index included, is now encrypted on disk and only the vault key opens it. Vaults made before this stay unencrypted until their migration ships; some side files are still readable (CNTRL-B-027, claude/vault-at-rest-encryption).

- Vault Entry explains on the vault key screen what the key does, and says so when this computer has no keychain to save it in (#377).

- Vault Entry no longer offers Journal as a template or the Daily notes switch, and the vault key shows at 17px while its words are visible (#377).

- The app icon is the white Central mark on a clear background, with no frame, for the Linux and Windows installs.

- The "Vault is ready" screen has its own Dewey code, `SHL.SET.040.002.DSK`; `040.001` is now only "Setting up your vault" (#377).

- Vault Entry's base background is `surface/background` on every screen, as the Figma frames draw it; the "Your vault now has a key" page was darker (#377).

- A wrong PIN or password on the lock screen now clears the field, so the next try starts empty (#553).
- The Properties panel is one list on a floating card, with Hidden and Local rows you can open, and a plus under Local to add a property to one object. Empty values say what to add instead of "Empty" (#377).
- With a PIN or password set, Central now opens locked, showing nothing of the vault until it is entered. "Forgot? Use vault key" asks for the vault key, then for a new lock. Before, a lock set in vault entry was never asked for on reopen (#553).
- The context rail is now the right side rail in the app, and the left button is named "Left side rail toggle" (#377).
- Vault Entry follows the wired Figma prototype on every path: each way to create a space, restoring with a vault key, and a new Add login security step that sets a PIN or password before Central opens. "Not now" skips Team size and Choose a template (#377, #574, #575).


- Right rail panels now run full height under the title bar, beside the top bar, on the canvas colour; the top bar narrows to make room (#377).
- The right rail no longer shows the Local and Backlinks sections, for now; properties added to one object list under All properties (#377).
- The context rail is now called the right side rail in the Dewey index; codes are unchanged (#997).

- The left rail's sections sit closer together, in the app and on the library `space-rail/default` (#377).

- The Dock is the Team Library one: canvas colour, slim only. The wide channel list behind the dock toggle is gone; the toggle now shows or hides the Dock. Settings and new spaces open from the Start menu and the left rail (#377).

- The top bar is the Team Library one: it spans the window, has no breadcrumbs, search box, New, sync pill or timer pill, and shows the open item's icon and title centred over the page. Click the title or press Ctrl+F to search. Recently opened moved into the More menu, and "New from template…" into the left rail's create menu (#377).

- A wiring map (`docs/design/wiring/`) compares every Dewey code with the Team Library, the screens and the app, listing duplicates and quick fixes first (#997).

- The status bar along the bottom is gone (#377).

- The slash menu lists its blocks again (it opened empty), laid out like the Block Editor frame with a filter field and icons (#377).

- A block kind picked from the slash menu stays when you type in the block; it used to fall back to plain text (#377).

- A new note's empty body says "Type text or / for commands" (#377).

- The object page follows the Block Editor frame: the icon sits beside the title, smaller title and type row, body text indented under it, and the text column is 80% of the canvas by default (#377).

- The properties rail opens from the top bar's panel button only, the breadcrumb reads "Untitled" for a new object, and the tab bar is off unless turned on in the window menu (#377).

- Clicking a property's name in the right side rail opens Property options, restyled to the library part with Delete, Cancel and Save (#377).

- The right side rail is built from the Team Library `context-rail` parts and replaces the old Inspector, with a resize grip (320 or 256 wide) (#377).

- The Properties rail follows the Home frame: no divider, the white Edit pill, Featured and All properties sections (#377).

- The canvas, top bar and full-page views use the Home frame's background, #121214 (#377).

- The Dock's apps grid opens the Start menu from the Team Library: pinned apps, All apps, Marketplace, Plugins and Settings. Entries with no view yet are dimmed (#377).

- The Space rail follows the Home frame: 256px card, avatar header with the New split button, the frame's icons and section style; Overview, Conversation, Shared data and Space settings are off the rail, and Bin is last (#377).

- The top bar follows the Home frame: 40px, the frame's Back, Forward and rail icons, Share by name, Favorite, More and the context rail toggle (#377).

- The app draws the title bar from the Home frame, with minimize, maximize, close and drag (#377).

- Vault entry screens use the frames' background (#121214) and keep their content in the upper part of the window at any height (#377).

- A new "Just me" vault's first space now takes the name you give the vault, instead of "Personal Vault" (#377).

- CNTRL-F-313 (#632): the app opens with the slim Dock from the Home frame: Command Center, your spaces and the apps grid, which opens the full sidebar.

- CNTRL-F-299 (#611): after a good vault key the app shows "Verifying your vault key", then the vault's name with "Open vault".

- CNTRL-F-296 (#608): "Enter your 12-word vault key" matches its frames, with "That key isn't right" and "Lost your vault key". It no longer says "your 0 words".

- #377: the gear on the vault entry screens opens Preferences: network (Central, Local only or Self-hosted with its server file) and where the vault is stored.

- CNTRL-F-295 (#607): "<your vault> is ready" now shows after setup, with "Open vault".

- CNTRL-F-294 (#377): "Setting up your vault" now matches its frame, with the vault's name and a new progress ring (SHL.ENT.011.065).

- CNTRL-F-293 (#605): "Save your vault key" follows "Your vault key". The new vault now keeps your vault name, template, daily notes choice and key setting.

- CNTRL-F-292 (#604): "Your vault key" follows "Choose location", with the key hidden, reveal, and copy. The key field now matches the Team Library component everywhere it is used.

- CNTRL-F-291 (#603): "Choose location" follows "Name your vault". The vault is made in the folder you pick, and Central opens it from there next time.

- CNTRL-F-290 (#602): "Name your vault" is now the step after "You're set up" on "Just me", and an unusable name says why.

- CNTRL-F-289 (#601): "You're set up" now follows "Basic setup" on "Just me".

- CNTRL-F-288 (#600): "Basic setup" (your name, daily notes) now follows the template step on "Just me".

- CNTRL-F-287 (#599): "Choose a template" now follows "Just me", with "Not now". Outline buttons on vault entry are white, as in Figma.

- CNTRL-F-286 (#598): "Create a new space" now shows after "I am new here" on the Welcome screen. Only "Just me" continues (to the vault key); Team, Friends and family and Community say they are not ready.

- CNTRL-T-083 (#966): a test now fails when a Slint component cannot be shown by the running app. `tests/screen_reach_allowed.txt` lists the 102 that could not on 2026-12-27; it should only shrink.

- CNTRL-B-026 (#964): text typed just before quitting is no longer lost; first launch opens the welcome screen again until the #937 screens are finished.

- CNTRL-F-085 follow-up (branch `cursor/material-icon-rename-b947`): rename privacy/kind icon assets from `lucide_*` to Material Symbol file names (`shield`, `group`, `layers`, `smart_toy`, `power`, `public`); plugin kind uses `extension.svg`; update `CentralIcons` and Privacy UI references.

- CNTRL-T-082: `dewey.md` 5.1.0 adds eleven codes for library parts that had
  none (narrow side rails, grid header, Kanban column, gallery card and others).
  Branch `claude/project-thread-j5kt7r`.
- CNTRL-T-081: the 14 clickable parts and text fields of the Pass 1 screens that
  had no Dewey code now carry one, so the Dewey check
  (`dev_ops_010_101`) passes again. Branch `claude/project-thread-j5kt7r`.
- CNTRL-T-080: `dewey.md` 5.0.0, the Figma Dewey index and the app code use the
  same Dewey codes, and the proposed inbox is empty. Some Figma labels still
  show an old code. Branch `claude/project-thread-j5kt7r`.
- CNTRL-F-048: on the Schedule, drag over empty time to create, drag a block to
  move or resize it, and drag an all-day or unscheduled row onto the hours.
- CNTRL-F-048: date properties have an "Include time" switch, and the date
  picker shows hour and minute for properties that have it on. Dates saved
  before it was switched on stay whole days.
- CNTRL-F-048: a date with no time no longer shows as 05:00 (or similar) in
  Calendar week or Schedule after being dragged or created there.
- CNTRL-F-048: Timeline bars can be dragged to new days and, with an End
  property, resized; rows can be grouped into lanes by Status or a select
  property.
- CNTRL-F-048: Calendar reads the month or week on screen by date, so busy
  views no longer drop objects past the first 100.
- CNTRL-F-048: a Timeline layout with bars from start to end, Day, Week, Month
  and Quarter scales, a Today line and a No dates tray; Calendar, Schedule and
  Timeline views pick their Start and End properties in the view menu. The old
  hour-strip tab is now called Schedule. Dragging is not built yet.
- CNTRL-F-048: a Schedule layout for one day: hour ticks, timed blocks side by
  side when they overlap, an all-day strip, an Unscheduled tray, Previous,
  Today, Next and a now line. Dragging is not built yet.
- CNTRL-F-048: Calendar views can show a week (Monday first) as well as a month,
  with timed items first; dragging a timed item keeps its time.
- CNTRL-T-053 (#627): Dewey 4.1.0 adds `SHL.SET.410.003` and `SHL.ENT.410.102`.
- CNTRL-F-286 to CNTRL-F-311: the eleven new-space setup screens carry their
  `SHL.SET.010` codes, and four stale vault entry tests pass again.
- CNTRL-T-078: Dewey 4.0.0. Both side rails are now `SHL.RAL`; `SHL.ARL`,
  `SHL.CRL` and `SHL.PNL` are retired; plugin panels are `SHL.BNT.050` (old to new list in `dewey.md` §9.4).
- CNTRL-F-446 (#893): the graph settings menu follows the design, with a Local
  graph switch and type check boxes (branch `claude/cntrl-f-446-graph-settings`).
- CNTRL-F-444 (#889): sidebar widgets have an appearance menu ("…" or
  right-click) to pick a layout or remove them (branch
  `claude/cntrl-f-444-widget-menu`).
- CNTRL-T-030 (#248): headless visual regression harness (`ENG.QAH.060.101`–`301`),
  Roboto UI font pinning, `testing/fixtures/visual/`, and
  `scripts/export-figma-visual-fixtures.sh`; strict Figma layout check (`060.201`)
  gated until reference frames align.
- CNTRL-F-442 (#887): a Recently opened menu in the top bar (branch
  `claude/cntrl-f-442-recently-opened`).
- CNTRL-F-441 (#886): window menu in the top bar (previous and next tab, show
  tab bar, full screen; branch `claude/cntrl-f-441-window-menu`).
- CNTRL-F-443 (#888): the search window has type tabs, date headers on recent
  objects, the type under each title and key hints (branch
  `claude/cntrl-f-443-search-palette`).
- CNTRL-F-438 (#883): the calendar view is a month grid with titles, previous,
  Today and next, hover "+", and drag to another day (branch
  `claude/cntrl-f-438-calendar-view`).
- CNTRL-F-445 (#892): the "Who can see this" popover follows the approved
  design: icon rows, a visible switch and keyboard focus (branch
  `claude/cntrl-f-445-who-can-see`).
- CNTRL-F-440 (#885): plugin setup modal restyled to the approved design: pill
  buttons on the right, accent primary button, larger step title (branch
  `claude/cntrl-f-440-plugin-setup-modal`).
- CNTRL-F-447 (#894): the table block draws as a grid, and Copy, Color and
  Clear moved into a cells menu (right-click or Menu key; branch
  `claude/cntrl-f-447-table-cells-menu`).
- CNTRL-F-437 (#882): the gallery view follows the approved drawing: wrapping
  cards with cover, description, status and date; the development options bar
  is gone (branch `claude/cntrl-f-437-gallery-view`).
- CNTRL-F-085 (branch `cursor/material-symbols-icons-b947`, PR #374): Shell UI icons are Material Symbols Outlined (weight 400, 24 px), not Material 3 / Material You; Lucide archived under `apps/central-shell/ui/icons/archived-lucide/`; policy updated in `AGENTS.md`, `agent-guide.md`, and `docs/rules/design-system.md` (2026-12-12, Joshua Paroline); voice-tray icons in shell and `plugins/ai/ui/icons` (`SHL.ENT.010.003.DSK`).

- CNTRL-T-076 (#881): rustc/clippy hygiene — shell test `label_count` uses `.len()`,
  drop duplicate `#[allow(dead_code)]` in `plugins/ai` harness, remove unused
  `ext-runtime` crate deps, inherit workspace lints on `vault-keys` and
  `conn-github-projects`, trim unused workspace dependency entries.
- CNTRL-T-072 (#780): `dewey.md` 3.7.0 adds five codes, renames three
  `SHL.SPC.420` codes to `SHL.ARL.420` and updates two entries (branch
  `claude/dewey-370`).
- CNTRL-T-075 (#880): mechanical sweep of retired `SHL.CHN`→`SHL.DOK` and `SHL.SPC`→`SHL.ARL`
  in source, tests and current docs; `SHL.SPC.210.101/.201/.202` left for Powerline; parked
  #260/#326 files skipped.
- CNTRL-F-133 (#428): add `docs/catalog/templates.md` documenting starter templates
  (Blank, Projects, Wiki, Journal) from `starter_templates.rs` (branch
  `cursor/cntrl-f-133-catalog-templates-67db`).
- #226 (branch `cursor/getting-started-up-across-67db`): getting-started tutorial section on
  **Up** (`parent`) and **Across** (`across`) for notes.
- CNTRL-T-027 (#210): refresh `docs/developers/README.md` (plugins-first, catalog paths, board
  stages) and add `ENG.OPS.060.101.BLD` gate `eng_ops_060_101_developer_guide_sections_and_links`
  (branch `cursor/cntrl-t-027-developer-guide-67db`).
- #554 (branch `claude/dewey-vault-new-space`): `SHL.SET.010.002.DSK` added; `dewey.md` **3.5.0**.
- Branch `claude/auto-merge-rule`: until the MVP and GUI boards are cleared, agents merge their own
  PRs into `staging` without asking (`AGENTS.md`).
- Branch `claude/dewey-new-codes-rule`: agents may create new Dewey codes without asking;
  six codes added (#641, #646, #655, #674, #676, #678); `dewey.md` **3.4.0**.
- CNTRL-B-020 (#770): when the vault folder is gone but `{vault}.secrets` remains, a new vault
  renames it to `{vault}.secrets.old-1` instead of copying its keys on every start (branch
  `cursor/cntrl-b-020-legacy-secrets-aside-1f19`).

- #467 (branch `claude/dewey-proposed-conflict-card`): `dewey-proposed.md` now places the conflict
  card (`SHL.CFL`) in the top slot of the app rail, in flow, matching `dewey.md` 3.3.0.
- #451, #467 (branch `claude/dewey-layout-width-slider`): `CVS.BLK.430.104.DSK` layout-width-slider
  added; note width and conflict card placement corrected; `dewey.md` **3.3.0**.
- CNTRL-B-022 (#800): batch release stamps no longer outrank stable non-0.x app SemVer in
  `release_is_newer` (branch `cursor/tech-debt-800-97e0`).

- CNTRL-B-017 (#758): empty query table view no longer shows a placeholder row above the
  empty message (`cvs-qry.slint`; branch `cursor/tech-debt-758`).

- CNTRL-B-016 (#757): new vault status bar shows offline local vault, not a bogus peer
  (`shell-bridge.slint`, `lib.rs`, `ui-bridge` snapshot default; branch `cursor/tech-debt-757`).

- CNTRL-B-011 (#742): backup restore compares object count from restored `vault.sqlite`
  before `VaultManager::init_or_load`, so open-time migrations do not fail the manifest check
  (branch `cursor/tech-debt-742`).

- #714, #517 (branch `claude/dewey-home-quick-capture`): `CVS.DSH.210.003.DSK` (Home Command
  Center) approved and `SHL.TOP.130.202.DSK` (quick-capture menu) retired; `dewey.md` **3.2.0**.
- #543 (same branch): `CVS.QRY.430.101.DSK` (collection chips menu) retired.
- CNTRL-T-055 (#633): app rail (`SHL.ARL`) accessible labels replace retired `SHL.SPC` in listed
  shell Slint, matching tests, and cross-file sidebar/plugin labels (branch `cursor/tech-debt-633`).

- CNTRL-T-058 (#720): Sprint 23 delete-space panel `SHL.CHN.410.202.DSK` → `SHL.DOK.410.202.DSK` in
  `sprint-23.slint` and `shl_chn_410_202` test (branch `cursor/cntrl-t-058-sprint23-5612`).

- CNTRL-T-057 (#719): widget-section dock labels `SHL.CHN.230.201.DSK` → `SHL.DOK.230.201.DSK` in
  `widgets-rail-sections.slint`, `sprint-19.slint`, and matching shell tests (branch
  `cursor/cntrl-t-057-widget-sections-5612`).

- CNTRL-T-054 (#631): dock (`SHL.DOK`) accessible labels replace retired `SHL.CHN` in channels,
  shell and space-sidebar Slint plus listed shell tests; Agent CC pin `120.201` updated in the AI
  plugin (branch `cursor/tech-debt-631`).

- #780, #450 (branch `claude/dewey-notification-codes`): notification codes `SHL.TOP.140.104.DSK`,
  `SHL.NTF.010.001.DSK` and `SHL.NTF.310.001.DSK` added to the taxonomy; `dewey.md` **3.1.0**.
- CNTRL-F-138 (#449): promote **`CVS.QRY.210.101.DSK`** as the canonical Dewey code for the All
  Objects canvas page (`all-objects-page`, Figma `993:20861`), replacing `SHL.SPC.260.101.DSK`
  and unpromoted `SHL.ARL.260.101`; taxonomy `dewey.md` **3.0.1**.
- CNTRL-F-136, CNTRL-F-137: the home dashboard shows real vault size and file counts, and Command Center keeps its layout after a restart. Today and Pinned data is ready in `ui-bridge` (`dashboard_data`), not on screen yet (#447, #448).

- CNTRL-T-073: multi-agent swarm and conservative-usage rules adapted from `ai-dev-playbook` in
  `docs/rules/swarm-playbook.md`, with pointers from `AGENTS.md`, `docs/rules/agent-guide.md`, and
  `docs/README.md` (branch `cursor/cntrl-t-073-swarm-playbook-7e78`).

- CNTRL-T-067 (#768, #769): Figma Screens & Workflows page map — **`--- Screens`**, **`--- Apps`**
  / Agent Hub, **`References`** under **`--- Powerline's World`**; deleted Production / Staging /
  Dev pages documented across design process docs.

- CNTRL-T-067 (#768, Bundle 1): Team Library **Buttons** Dewey band in `docs/taxonomy/dewey.md`
  (§8.8) — `SHL.ENT.011.005`, `button/action` `.100–.140`, `icon-button` `.142`, top-bar
  `.200–.209` (renumbered from Figma draft `.130–.139`).

- CNTRL-T-067 (#768, Dewey 3.0.0): **`SHL.CXR` → `SHL.CRL`** across code, tests and
  docs (Powerline, 2026-12-26); **`docs/types-and-properties/`** rename (was
  `docs/content-model/`). PR #769.

- CNTRL-T-067 (#768, audit follow-up): 2026-12-26 Team Library Dewey audit in
  `docs/taxonomy/dewey-proposed.md`; Bento (`SHL.BNT`) and **Types & Properties** label
  parity in `dewey.md`; retired `SHL.WGT.110.001` / `310.001`; terminology sync in
  `docs/` (`DEV.OPS` Dewey index `342:10`).

- CNTRL-F-305 to CNTRL-F-311: the team, friends and family, and community setup screens, made from their Figma frames:
  "Team size", "Roles", "Permissions", "Name your group", "Invite members", "Community type" and "Invite settings".
  Tab now scrolls to a button below the edge of a small window. The app does not open them yet
  (#617 to #623, branch `claude/cntrl-f-305-group-screens`).

- CNTRL-F-287, CNTRL-F-288, CNTRL-F-289: the "Choose a template", "Basic setup" and "You're set up" screens, made from their
  Figma frames. The shared text field, switch and button match the Team Library. The app does not open them yet
  (#599, #600, #601, branch `claude/cntrl-f-287-just-me-screens`).

- CNTRL-F-286: the "Create a new space" screen, made from Figma frames 207:18849 and 207:19020, and `EntryPage`, the page
  frame every vault entry step can use. The app does not open it yet (#598, branch `claude/cntrl-f-286-create-space`).

- CNTRL-F-285: the vault Welcome page is rebuilt from its Figma frame (207:18815), with the shared top bar and pill buttons in `ui/components/entry-chrome.slint`. The Roboto font is bundled (#597, branch `claude/cntrl-f-285-welcome`).

- Marketplace wording: the app now says "Marketplace" instead of "Extension Library", and the naming rule is in `docs/developers/sdk/extension-types.md` (branch `claude/marketplace-wording`).

- CNTRL-T-052: `AGENTS.md` cut from 285 to under 40 lines, following the AI Dev Playbook. The detail moved to
  `docs/rules/agent-guide.md`, with new rules for small tasks, handoffs and QA gates. Branch
  `claude/cntrl-t-052-short-agents-md`.

- `tools/figma-to-slint`: turns a Figma frame into Slint through the Figma connector, using Slint's own converter (branch `claude/figma-to-slint`).

- CNTRL-B-018: a new vault can be made where a deleted one was. The old vault's device keys are kept as
  `device.secrets.old-1` in the state folder, never deleted (branch `claude/cntrl-f-270-create-from-answers`).

- CNTRL-B-019: vault folders whose names differ only after the last dot, such as `Home 1.a` and
  `Home 1.b`, no longer share one state folder. A vault that is already there gets its own copy
  (branch `claude/cntrl-f-270-create-from-answers`).

- CNTRL-F-282 (#594): `sign_out` in `ui-bridge` saves, closes the vault and asks for the key again, also
  after a restart. The saved key stays on the device, unless "Forget key on this device" is ticked: then
  it is removed (#595). No UI yet.

- CNTRL-F-274 (#586): a vault's name shows only after its key is accepted; before that it is "My Vault".

- CNTRL-F-270 (#582): `create_vault_from_answers` in `ui-bridge` makes the vault once from the vault entry
  answers, for all four setups, no UI yet. A failure leaves nothing behind and can be retried. Creation in
  `db-core` (`vault_creation`) is now all or nothing for the existing first-run screen too. Team role
  and permissions, invites and community settings are saved too (#588, #589, #590); no invite is sent.

- CNTRL-F-278: community type (Public, Private, Invite only), invite link, approval and members can invite, enforced in `db-core` (`team_access`), no UI yet (#590) (branch `claude/cntrl-f-276-team-access`).

- CNTRL-F-277: email addresses from setup are checked and saved as pending invites in `db-core` (`team_access`). Nothing is sent: Central has no mail sending yet (#589) (branch `claude/cntrl-f-276-team-access`).

- CNTRL-F-276: five Space roles (Admin, Editor, Member, Viewer, Guest), a default role and three team permissions, enforced in `db-core` (`team_access`), no UI yet. A member's role and access can no longer be changed by editing the member object (#588) (branch `claude/cntrl-f-276-team-access`).

- CNTRL-F-312: each vault's key is saved under its own name, so a second vault no longer replaces the
  first one's saved key. A key saved under the old name still opens its vault (#624).
  Choosing not to save the key no longer removes a key from the old `.secrets` file.

- CNTRL-F-283: remove a vault's saved key from this device, in `db-core` (`forget_saved_key`), no UI yet (#595).

- CNTRL-F-167: vault setup backend in `ui-bridge` and `db-core`: vault name and folder, display name and picture, and a choice to save the key on this device, no UI yet (#478, PR #747).

- CNTRL-T-066: Figma → Slint three-stage GUI pipeline for coding agents
  (`docs/design/figma-to-slint-pipeline.md`), linked from `AGENTS.md`, `CLAUDE.md`,
  and design doc indexes.

- CNTRL-F-272: starter templates (Blank, Projects, Wiki, Journal) that fill a new Space, in `db-core` (`starter_templates`), no UI yet (#584).

- CNTRL-F-273: daily notes on/off setting for a vault, in `db-core` (`daily_notes`), no UI yet. Opening today's journal after a restart no longer makes a second page (#585).

- CNTRL-F-275: a Space remembers its team size, or that it was not answered, in `db-core` (`space_setup`), no UI yet (#587, branch `claude/cntrl-f-271-channel-type`).

- CNTRL-F-271: a Space remembers its channel type (just me, team, friends and family, community) in `db-core` (`space_setup`), no UI yet (#583, branch `claude/cntrl-f-271-channel-type`).

- CNTRL-B-010: vault entry switches start as the Figma frames show them, so saving the key starts on.

- CNTRL-F-268, CNTRL-F-269 (#580, #581): shared vault entry parts in `apps/central-shell/ui/components`:
  text field with a placeholder and an error line, choice list, and switch row. No screen uses them yet.

- CNTRL-F-267: vault entry step order and saved answers in `ui-bridge` (`vault_entry`), no UI yet (#579, PR #628).

- CNTRL-B-009 (#718): tests can no longer reach the real saved vault key or plugin settings, and
  opening a vault no longer deletes a key from the old `.secrets` file unless the saved key is the
  same.

- CNTRL-T-050: Dewey 2.3.0. 13 shared components (`SHL.ENT.011.077` to `011.089`) and the New object
  menu (`SHL.ARL.420.001`) get codes. PR #446.

- CNTRL-T-050: Dewey 2.2.1. The inspector is now the Context Rail (`SHL.INS` → `SHL.CXR`), and three
  component codes move off reserved slots: `SHL.ARL.110.204`, `SHL.ARL.230.106`, `CVS.QRY.270.105`. PR #446.

- CNTRL-T-050: Dewey 2.2.0. 19 more Figma components get codes (`dewey.md` §8.6),
  including the new `list-item` and `app-pin` primitives; 15 map to existing codes.

- CNTRL-T-050: Dewey 2.1.0. 89 Figma Team Library components get Dewey codes
  (`docs/taxonomy/dewey.md` §8.5), and 4 more map to existing codes; matches
  the new Figma Dewey index page. Branch `claude/project-thread-29kkuh`.

- CNTRL-T-049: Dewey 2.0.5. `CVS.SHR.*` slots renumbered: share UI to `SHL.SHR.*`, member slots to `ENG.MBR.*.COR` (code, tests `shl_shr_*` / `eng_mbr_*`, docs).

- Dewey 2.0.4: share split approved (`SHL.SHR` share dialog UI, `ENG.PRM` permission rules), `ENG.MBR` approved (#137), Organization keeps `310.206` and `docs/catalog/types.md` corrected (#428).

- CNTRL-T-048: Dewey 2.0.3. `AGT.CTK` retired in favour of `PLG.CHT` (agents join chat as participants; voice tests `agt_ctk_650_10x` are now `plg_cht_650_10x`). Title bar slots moved from `SHL.TOP` to `SHL.TTL` (tab strip test and accessible labels renamed); `SHL.TTL` legend adds window controls.

- CNTRL-T-045 to 047 (#437, #438, #439) and #428 (branch `claude/dewey-align`): Dewey crosswalk renames applied in code, tests and docs: `ENG.VEC` to `AGT.VEC`; `PLG.BYK/VCE/CTK` to `AGT.*`; `TOL.LDG` to `APP.LDG`, `TOL.BIL` to `PLG.INV`, `TOL.VOT` to `TOL.POL`, `TOL.CAL` to `TOL.CLC`. `ObjectType::Company` is now `ObjectType::Organization` (stored key `organization`; `company` still read). Dewey 2.0.2.

- CNTRL-F-134 and CNTRL-F-135 (#434, #435, branch `claude/dewey-proposed-hme-brw`): two post-MVP epics on Pass 4 and two proposed Dewey modules in `dewey-proposed.md`, `APP.HME` (Home Assistant app) and `APP.BRW` (Internal Browser). Proposed only; not promoted into `dewey.md`.

- CNTRL-T-040 (#368, PR #433): code identifiers renamed too: `pepper.rs` to `central_agent.rs`, `PepperError` to `CentralAgentError`, `CMD_PEPPER` to `CMD_CENTRAL_AGENT` (command id `central_agent`), `pepper_hq` to `agent_cc`, token `color-accent-pepper-ai` to `color-accent-agent-ai`. Dewey **2.0.1** (labels only, codes unchanged); see `docs/taxonomy/CHANGELOG.md`.

- Project guard (branch `claude/deny-project-close`): new `.claude/settings.json` denies `gh project close/delete/unlink/mark-template` and the GraphQL `closeProjectV2`, `deleteProjectV2` and `unlinkProjectV2` mutations for agents. Matches the AGENTS.md rule (#431).

- AGENTS.md (branch `claude/agents-md-guards`): agents never close, delete, unlink or change visibility of a GitHub Project and link new projects to the repo; a rebase that conflicts in Dewey or catalog files stops and is flagged to Powerline. Projects 3, 4 and 5 were linked to `PoweredUpLabs/Central` (they had never been linked).

- CNTRL-T-042 (PR #376): merge fixes. Six `SHL.CRL.320.*` Layout widget codes documented in `dewey.md`; `dev_tst_030_101` counts `dev_` tests; vault key text input carries its `SHL.ENT.040.201.DSK` label; `AGENTS.md` asks agents to fetch and rebase on `staging` before work and before opening a PR.

- CNTRL-F-133 (#428, PR #376): catalog Notes fixed to match the tables: up and across are System properties (no core Library, no key migration), the every-object list uses only System-table properties, *permissions / where shared* replaces "Shared with", and the older `ObjectType` names map to Project, Task, Grocery item and Note.

- CNTRL-F-133 (#428, PR #376): new locked catalog `docs/catalog/types.md` and `docs/catalog/properties.md` (Dewey `ENG.VLT.310` / `320`, added as given), each ending with a short Notes section summarized from the old `docs/content-model` files, which stay until #428 moves them.

- CNTRL-T-042 (#375, PR #376): **Dewey 2.0.0** promoted from `dewey-proposed.md` into `dewey.md` (§9 core vs extensions, X-ID grammar, full legend, old-to-new crosswalk); new Dewey changelog `docs/taxonomy/CHANGELOG.md`; Company type renamed Organization in `types.md`. Docs only; code and tests still use some old module letters.
- Dev and test builds bind to 127.0.0.1 (branch `claude/loopback-dev-binds`): `.cargo/config.toml` sets `CENTRAL_BIND_LOOPBACK=1`; `db_sync::apply_bind_policy` then binds iroh endpoints (db-sync, server-node, AI remote relay) to loopback and skips LAN discovery, and the server-node default listen becomes `127.0.0.1:8080`. Installed builds are unchanged. Windows firewall settings are untouched; the installer firewall rule is a tech-debt line in #159.

- Docs (#226): new user-facing `docs/getting-started.md` with "Types vs properties: a rule of thumb".

- CNTRL-T-040 (#368, branch `claude/cntrl-t-040-central-agent-rename`): User-facing rename of the built-in AI agent from Pepper to **Central agent** / **Central Agent**, and global command surface labels from Pepper HQ / Agent HQ to **Agent CC**, in shell and AI plugin UI, docs (plus `dewey.md` / `dewey-proposed.md` **0.2.1** PATCH label rename approved by Powerline), Design notes, and comments. Code identifiers (`pepper.rs`, `pepper_hq`, …) unchanged pending Powerline (#368).

- CNTRL-T-041 (#370, branch `grok/cntrl-t-041-app-dewey-layer`): Add **`APP`** Dewey layer (dock applications); taxonomy document semver **0.2.0** on `dewey.md` and `dewey-proposed.md` (baseline after v4 grammar + APP refactor); full pending proposals inbox; update `v4-layers.yaml` and taxonomy README. Overlaps PR #367 — rebase #367 on this branch.
- CNTRL-T-039 (#366, branch `grok/cntrl-t-039-extension-taxonomy`, PR #367): Central developer
  guide `docs/developers/sdk/extension-types.md` — **seven** extension types including **Skill**
  (`APP.SKL.*` **proposed** — **Central agent** playbooks vs **Tool** capabilities; **`APP.*` App
  layer** #370 and **Agents App** #369 in guide), **Tool**
  (`TOL.*`, no UI); **Community Templates** (subtypes, **portability spec**, Pack **`contents`**
  kinds — Pack container + **`dependencies[]`** (`type` open-ended, incl. `skill`), exhaustive
  **`install_summary`** / **`MANIFEST.md`** one-source rule, bundlable-above-core principle, and
  schema `contents`), **Unified Object Type and Property Library** (§9 — canonical `lib:*` ids,
  aliases, reuse rules; full catalogue is follow-up), and **`HUB.TMP.*` (proposed)**; tiers; six
  surfaces; decision tree (content/Pack/Community Template, then
  App→Plugin→**Skill**→Tool→Connector→Pack→Extension); updated grids; Tempo/Billbot Tool vs
  surface split; **crate-per-item** marketplace rule (§1.9) + `PLG` `localPath` audit;
  **`HUB`** scope + Unified Library (§9.7); **`MKT`** storefront (§8.1–§8.2); **`PLG`** connectors as
  plugin subtype; **`PLG.AIX` → `APP.AGT` Agent CC** (annotation only — **MAJOR** follow-up for code
  move); proposed **`PLG.BYK`/`VCE`** connector companions and **`PLG.CTK`** Central Talk full
  plugin with **`binary_distribution`** **(proposed)**; **`AGT.SKL`**; Joshua Marketplace
  decisions 2026-12-12 (§1 Connectors filter withdrawn; §2 unified Marketplace, no
  **`MKT.EXT`**; §3 deferred Templates tab **`MKT.TMP`** formerly **`MKT.HCT`**; Skills not on
  `MKT`); **strict Marketplace tab scoping** (Joshua 2026-12-12): **`MKT.PLG`** plugins-only tab
  adopted (`MKT.TPL`→`MKT.PLG` code + tests); **`MKT.TMP`** templates-only *(deferred)*; violation
  audit in `dewey-proposed.md`; **`MKT.TOL`** tools tab adopted and Tools chip removed from
  **`MKT.PLG.110.101`** (`MKT.TTL` retired #213 → TOL reinstated, Joshua 2026-12-12); taxonomy **`dewey.md` /
  `dewey-proposed.md` 1.0.0** — **`MKT.THB`→`MKT.HUB`**, **`MKT.TPK`→`MKT.PCK`** (code + tests);
  proposed **`HUB.CTM`→`HUB.COM`**, **`HUB.WSP`→`HUB.SWS`**,
  **`HUB.UPK`→`HUB.PCK`**, **`HUB.UTL`→`HUB.TOL`** (Joshua 2026-12-12 code-reuse rule; reconcile #372
  `0.2.1` at merge); withdraw **`COM` layer** (there is still no COM layer; **`HUB.COM`** is a HUB
  module); **`TPL`→`TMP`** retired; **`TUL` withdrawn** (Joshua 2026-12-12).
- CNTRL-F-082 (#362, branch `grok/cntrl-f-082-accent-m3-seed`): Default accent from Material 3 seed `#3D0066` (`color-accent-primary` / focus `#E0B6FF`, `color-on-accent` `#481271`); Central Shell foundation greys (Q2 option B) on canvas, rails, cards, elevated inner rail, and active surface (`SHL.HST.010.002`).
- CNTRL-T-038 (#363): Document Figma MCP rules in `AGENTS.md` §7 (`### Figma automation: batch tool calls`): Queue / Wait / Confirm before each job, batch into single calls, rate-limit context, backups, no Team Library publish without Powerline; pointer in `docs/rules/design-system.md`.
- CNTRL-T-037 (#360): Rename canonical Dewey segment labels SSS→**CCC** (component) and FFF→**III** (implementation) in taxonomy docs and Figma PREFIX LEGEND mirror (`dewey.md` §8.1); incident suffix label `-NNN`; YAML `segment:` keys unchanged; Dewey IDs unchanged.
- CNTRL-T-036 (#358): Replace `AGENTS.md` §7 `### Field labels (inputs)` with `### Input fields (placeholders)` (placeholder-only inputs, red error line below with fixed 20px reserve, no label row above) and update icon-spacing text to say placeholder instead of label. Supersedes #352 and #355 wording.
- CNTRL-F-081 (#351, PR #357): `VaultKeyField` (`SHL.HST.040.201.DSK`, proposed) Gaussian-style word-shape blur (rounded bars sized per word, gaps preserved) with eye reveal and copy on restore, phrase, notice and Settings verification screens.
- CNTRL-T-035 (#355): Revise `AGENTS.md` §7 `### Field labels (inputs)` to in-field placeholder-style labels (no above-field row or reserved space) and add `### Icon spacing in fields` (12px gaps). Supersedes #352 wording.
- CNTRL-F-080 (#350, branch `grokbot/cntrl-f-080-credential-store`): vault key in the OS credential manager (Windows Credential Manager / Linux Secret Service) via `PartitionedSecretStore` in `crates/vault-keys`; device secrets and app-lock material stay in host `state/device.secrets`, never under vault data. Missing credential entry returns `VaultError::MissingVaultKey` and opens the vault key entry screen. Docs: `docs/developers/vault-key-storage.md`. Dewey (proposed): `ENG.SYN.240.205.COR`.
- CNTRL-T-034 (#352): Document field label rules in `AGENTS.md` §7 (`### Field labels (inputs)`): label above the field, static, empty-only visibility, reserved space, one shared Empty/Filled field component.
- CNTRL-T-033 (#344): Remove stale **Needs Attention** GitHub Projects Status from `status-vocabulary.md`, `AGENTS.md`, `grok_bridge`, and `kanban-pull.json` after the option was dropped on all Central boards.
- CNTRL-F-019 (#145, branch `grok/dewey-eng-srv-040-206`): Record approved Dewey `ENG.SRV.040.206.SVR` for `POST /v1/agent/ask` in `dewey.md` (phone agent-ask relay, CNTRL-F-019 Part B).
- CNTRL-F-019 Part B (#145, branch `grok/issue-145-scheduled-runs-partb`): `POST /v1/agent/ask` on `apps/server-node`, Iroh `central/agent-ask/1` relay, desktop listener in `plugins/ai/src/agent/remote_relay.rs`, phone grantee on Privacy & sharing, `central-node agent ask`, and shared wire types in `crates/db-sync/src/agent_ask.rs`.
- CNTRL-F-019 Part A (#145, branch `grok/issue-145-scheduled-runs`): Schedule and Trigger pack types, `plugins/ai/src/agent/schedule.rs` (repeat parsing, one-minute tick on the Run-on device, trigger baseline, hub dispatcher hook), Pepper HQ Schedules list (`AGT.CMD.220.201.DSK`) and Run on device picker (`AGT.CMD.210.204.DSK`).
- CNTRL-F-017 (#143, branch `grok/issue-143-hub-dashboard`): Agent Hub dashboard and delegation in the AI plugin. Adds `delegate` as the 14th MCP tool (`PLG.AIX.510.502.COR`), task properties `task_agent`, `task_conversation` and `task_agent_run`, hub modules (`plugins/ai/src/agent/hub/`) for delegate refusals, a task dispatcher, and usage totals; Pepper HQ cards for front-desk picker (`AGT.CMD.110.202.DSK`), agents, task board, usage, and front-desk chat; delegated-task hook on the conversation view (`AGT.PRF.210.502.DSK`). Command Center dashboard widget waits on #213 (not built). Figma screens-page frames for the new GUI codes logged as #159 tech debt.
- CNTRL-F-015 part 2 (#141, branch `grok/issue-141-part2-screens`): Agent Hub safety screens in `plugins/ai/ui/agt/` — Tool grants allow/ask/never picker (`AGT.PRF.110.404.DSK`), inline approval card (`AGT.PRF.310.201.DSK`), Pepper HQ Waiting on you (`AGT.CMD.210.208.DSK`), Stop all in the header (`AGT.CMD.110.201.DSK`) wired to `AgentSafety::stop_all`, and Agent run trace with Undo (`AGT.CMD.210.205.DSK`). Slint tests in `plugins/ai/tests/agt.rs`; removed the `agt_cmd_210_205` roadmap stub from `apps/central-shell`.
- CNTRL-F-008 (#129, branch `claude/cntrl-f-008-review-fixes`): review fixes from PR #253. Only a new untitled note opens with the caret in the title, the editor holds the stored (empty) name with "Untitled" as placeholder only, and note cards show no Status / Priority defaults (`CVS.BLK.140.003.DSK`).
- CNTRL-F-015 part 1 (#141, branch `claude/project-thread-gyjt4o`): agent policy gate, runs and Undo. `plugins/ai/src/agent/policy.rs` decides allow, ask or never per tool call from its effect class, the agent's Spaces and Tool grants overrides that only tighten (`PLG.AIX.510.401.COR`). `run.rs` saves an Agent run (`system/agent_run`, `ENG.VLT.310.242.COR`) for any turn that wrote, tried an outside call or asked for approval, with private Tool calls and Approvals and credentials removed; Undo reverts writes newest first and bins created objects, or says "Turn the provider back on to undo" when the provider is off; an approval queue backs Waiting on you, and Stop all cancels every session and declines what waits. `rules.rs` adds Rules (`system/rule`, `ENG.VLT.310.243.COR`) to every session after the agent's prompt (`PLG.AIX.510.501.COR`). SDK: additive `Host::move_to_bin` (checked as a write) and `ContributedProperty::private`. The screens (approval card, Waiting on you, Stop all, run trace) follow in part 2.
- CNTRL-F-025 (#172, branch `claude/project-thread-gyjt4o`): epic closed. `Design/design-process/design-gates.md` and `README.md` name the screens page (`55:9349`), the same-PR rule for GUI code frames, the Team Library as the component source, and Production updates once per main release. Figma: the three batch codes without a layer on the screens page (`CVS.QRY.120.202`, `CVS.QRY.120.203`, `CVS.BLK.140.002`) now have one.
- CNTRL-F-046 (#218, branch `claude/cntrl-f-046-arch-doc-fix`): `docs/ARCHITECTURE.md` now gives Shared with its approved code `ENG.VLT.320.289` (was the stale `320.287`, which Full width owns).
- CNTRL-F-056 (#299): Agent type and sidebar section move to the AI plugin (`TypeRegistration`, `SpaceSection` seams, `PLG.AIX.110.201.COR`).
- Settings now has Object types and Properties pages with **View catalog** (all 154 types and 122 properties with their synonyms, from the Figma catalog), a Spell check switch, a Date format select, a laptop+phone Devices icon, and a shortcut look-up on Key bindings (SHL.SET.070.016, SHL.SET.080.007, SHL.SET.070.015, claude/project-thread-8h54iv).
- Spell check, Date format and the Notifications switches in Settings are now saved on this device and kept after a restart. The date format applies at once to every date Central shows. Spell check and the Notifications switches are stored only: the editor has no underlines yet and there is no notification inbox yet (SHL.SET.070.004, SHL.SET.070.005, SHL.SET.080.002, claude/project-thread-8h54iv).

### Added

- CNTRL-F-016 part 2 (#142, PR #323): one-shot CLI fallback in the AI plugin (`AGT.RTR.210.504.COR`, `plugins/ai/src/agent/oneshot.rs`). Runs a CLI agent with no ACP mode once per turn from a template like `claude -p {prompt}` (the prompt is one argument, never parsed by a shell; with no `{prompt}` it goes to stdin), returns stdout as one reply, stops it at 120 s, and never offers tools. New `ProviderWire::OneShotCli`.

- CNTRL-F-016 part 1 (#142, PR #316): child-process supervisor in the AI plugin (`PLG.AIX.660.201.COR`, `plugins/ai/src/agent/children.rs`). Starts CLI agents and outside MCP servers with piped stdio, tracks them, cancels, kills and kills all; each child leads its own process group on Unix (SIGTERM, then SIGKILL after 2 s) and sits in a kill-on-close Job Object on Windows, with `PATHEXT` lookup so npm `.cmd` shims launch.

- **CNTRL-F-050 / #263** (PR #314, branch `claude/project-thread-1rvztx`, replaces draft PR #267):
  bank setup modal. Plugins can show a setup panel in a centred modal with steps and a Back,
  Next, Cancel, Done footer (`CVS.PNL.030.001`, `CVS.PNL.030.201`); installed plugins' commands
  show in Ctrl+K. The Finance plugin's Connect a bank is now three steps (choose SimpleFIN or
  Plaid, log in with the bank, map accounts, `PLG.BNK.410.*`) and a connected banks list with
  Add bank, Sync and Disconnect (`PLG.BNK.510.*`).
- **CNTRL-F-055 / #298** (`grok/issue-298-mcp-effect-classes`): SDK `EffectClass` on MCP tools;
  AI plugin MCP server lists and runs plugin registry tools behind the same key gate, rate limit
  and audit as built-ins.

### Changed

- **CNTRL-F-054 / #297** (`grok/issue-297-pepper-memory-plugin`): Moved Pepper agent
  runtime (`crates/agent-pepper`) and vector memory (`crates/memory-vector`) into
  `central-plugin-ai` as `src/agent/pepper.rs` and `src/memory/`; core shell no
  longer lists those workspace crates. Tech debt: `central-plugin-ai conn-anytype-mcp`
  added to `plugin-core-deps-exceptions.txt` (logged in #159).

### Added

- **Central Talk live voice pipeline** (`CNTRL-F-018` / #144, branch
  `grok/issue-144-live-pipeline`): Host contributed-grantee API (#218), live
  PTT STT → agent → TTS in `plugins/ai`, conversation turn persistence via
  `conversation_message`, and shell `PluginHost` binding for async turns;
  tests `voice_live_pipeline`, `voice_grantees_host`.

- **Central Talk voice phases C–D** (`CNTRL-F-018` / #144, branch
  `grok/issue-144-copilot-voice`): Central Talk drawer voice bar, Alt+V push-to-talk,
  optional `mic`/`cpal` capture stubs, AI settings rows for `voice.env` and sealed
  STT/TTS keys via `Host::set_secret`; Dewey UI tests `AGT.DRW.110.101`,
  `150.301`, `210.502`.

- **Co-Pilot voice phase B** (`CNTRL-F-018` / #144, branch
  `grok/issue-144-copilot-voice`): `voice/app` turn loop, audio focus, grantee stubs,
  stop phrase and private-content TTS rule; integration tests without `cpal`.

- **Co-Pilot voice phase A** (`CNTRL-F-018` / #144, branch
  `grok/issue-144-copilot-voice`): OpenAI-compatible HTTP STT and TTS adapters in
  `plugins/ai` with mock tests; remote TTS prepends Edge/Piper when `TTS_BASE_URL`
  is set; remote STT wins when `STT_BASE_URL` is set.

### Changed

- **Pepper UI in AI plugin** (`CNTRL-F-053` step 6 / #282, branch
  `grok/issue-282-step6`): `ui/agt` and assistant logic move to `plugins/ai`;
  shell plugin slots for top bar, status, and channel pins; core drops embedded
  Pepper chrome and `sprint33` vault prefs.

### Changed

- **AI plugin scaffold and voice relocation** (`CNTRL-F-053` / #282, branch
  `grok/issue-282-ai-plugin`): `extensions/ai-hub` → `plugins/ai`
  (`central-plugin-ai`); voice stack and shell voice UI under
  `plugins/ai/src/voice/`; core shell drops `voice-server` and embedded voice
  spawn; `plugin-ai` feature replaces `ai`.

### Fixed

- **Elastic desktop shell resize** (`CNTRL-B-007` / #277, branch
  `grok/issue-277-elastic-resize`): drop `preferred-width` / `preferred-height` on
  `CentralShell` (Win32 winit max-inner-size cap), apply 1680×920 initial size from
  Rust, document the window-sizing contract for shipping and future platforms.

### Changed

- **ViewLayout and ObjectLayout naming** (`CNTRL-T-029` / #232, branch
  `cursor/viewlayout-objectlayout-naming-19e4`): `LayoutType` → `ObjectLayout`
  (checkbox layout is `Task`, stored as `action`), `ViewLayoutMode` →
  `LegacyViewMode`, merged Sprint 15 per-object chrome into `ObjectLayout`,
  `saved_view_layout` returns `ViewLayout`, and the type sidebar shows one
  Layout section (Basic, Profile, Task).

### Added

- **Note as sole base text type (no Page type) and New object row menu**
  (`CNTRL-F-034` / #196, branch `antigrav/cntrl-f-034-note-base-type`):
  removed the Page type from `catalog.rs` and `SYSTEM_TYPE_KEYS`; Note (`note`)
  is a User default type with Basic layout and the Space default fallback;
  `resolve_type_from_key` maps `page`, `note`, and `page / note` to
  `ObjectType::Note`; `reconcile_schema_tiers` idempotently renames legacy
  "Page / Note" to "Note" / "Notes", moves any `ObjectType::Page` objects to
  `ObjectType::Note`, and bins any `"page"` type object; `bin_type_object`
  refuses the Space default type with `VaultError::DefaultTypeInUse`; retired
  the Sprint 23 wiki UI panels (`SHL.SPC.260.201`/`301`); and added the New
  object menu row "⋯" menu (`SHL.SPC.420.101.DSK`) with **Set as default**
  (`SHL.SPC.420.201.DSK`) and **Open type** (`SHL.SPC.420.202.DSK`).
- **User properties flow in Space settings** (`CNTRL-F-033` / #195, branch
  `antigrav/cntrl-f-033-user-properties`): made every property's format
  fixed once created (`set_property_object_format` returns `FormatFixed` for
  both System and User properties; `PropertyEditSidebar` shows format as
  read-only text); added User-only **Delete property** (`CVS.SCM.230.210.DSK`)
  with a confirmation dialog that keeps stored values on bin/restore; opened the
  new property's sidebar after `save_property_dialog` from Space settings; and
  resolved Objects allowed types against the active Space's non-hidden types.
- **User types flow in Space settings** (`CNTRL-F-032` / #194, branch
  `antigrav/cntrl-f-032-user-types`): retired the old `ContentModelScreen`
  and routed Type library directly to Space settings > Object types; added the
  Default type dropdown (`CVS.SCM.240.201.DSK`), Type icon picker
  (`SHL.CRL.310.202.DSK`), and Delete type action (`SHL.CRL.220.202.DSK`,
  hidden on System types, disabled on the Space default); New type now opens the
  edit-type sidebar without featuring Status/Priority and auto-suffixes
  duplicate keys; removed hardcoded `SPACE` in `schema_ui.rs` so Space settings
  tracks the active Space.
- **System properties and unified catalog seeding** (`CNTRL-F-031` / #193, branch
  `antigrav/cntrl-f-031-system-properties`): added all 47 Alpha property seeds
  to `crates/db-core/src/catalog.rs` matching `docs/types-and-properties/properties.md`,
  deleted the three legacy property seed lists (`SYSTEM_PROPERTY_SPECS`,
  `central_system_properties` / `CENTRAL_SYSTEM_PROPERTY_NAMES`,
  `seed_default_space_properties`), derived `is_system_property_key` from the
  catalog, added `hidden` flag filtering for 17 internal plumbing System
  properties, added System property rename and legacy alias merging
  (`created`/`modified`/`modified_by`/`last_opened`) in `reconcile_schema_tiers`,
  recoded colliding Sprint 35 engine rows `ENG.VLT.320.202`–`204` →
  `390.208`–`210`, and added 41 catalog tests in `eng_vlt_320_catalog.rs`.
- **System types and unified new-Space seed** (`CNTRL-F-030` / #192, branch
  `antigrav/cntrl-f-030-system-types`): added canonical `crates/db-core/src/catalog.rs`
  for the 14 Alpha type objects matching `docs/types-and-properties/types.md`, unified
  `seed_fresh_vault` and `create_space` on `install_central_seed_library`, added
  `ensure_type_object` for on-demand pack/later types (Agent, Invoice,
  Transaction), stored `hidden` flag on meta System types (filtered from New
  object, sidebar, and Space settings), recoded colliding Sprint 35 engine rows
  `ENG.VLT.310.202`–`206` → `390.203`–`207`, and added 12 catalog tests in
  `eng_vlt_310_catalog.rs`.
- **Release draft upload after Windows build** (`CNTRL-T-031` / #274, branch
  `grok/issue-274-release-draft-upload`): `scripts/release.sh windows` creates or
  updates the GitHub draft when `gh auth status` succeeds; `--no-upload` skips it.
  Documented `gh auth login` in `docs/releases.md` and the script header.
- **Plugin-scoped reads and Shared with inspector** (`CNTRL-F-046` / #218, branch
  `grok/issue-218-remaining`): plugin host queries run through
  `plugin:{id}` grantee checks (`ENG.XRT.010.402`), the properties sidebar shows
  a Shared with row and popover from the access ledger (`SHL.CRL.210.401`,
  `SHL.CRL.410.401`, `ENG.VLT.320.289`), and the Space sidebar Shared data link
  opens Privacy & sharing filtered to that Space (`SHL.SPC.230.105`).
- **Windows 11 build, NSIS installer, and 0.1.0 release pipeline** (`CNTRL-F-001`
  / #133, branch `antigrav/cntrl-f-001-windows-release`). Static CRT
  (`.cargo/config.toml` `+crt-static`), embedded icon and `VERSIONINFO`
  (`packaging/windows/central.ico`, `central.rc`), parent-console attach for CLI
  flags (`--version`, `--print-paths`), Windows app folders
  (`%APPDATA%\Central` and `%LOCALAPPDATA%\Central\{config,state,cache}` with
  crash reports on every OS), per-user NSIS installer (`packaging/windows/central.nsi`),
  local `scripts/release.sh` steps (`windows`, `verify`, `upload`, `promote`,
  `--no-windows`, `--with-ai`), and the per-OS release smoke checklist
  (`docs/testing/release-smoke.md`). Dewey: `SHL.HST.030.001.WIN`,
  `SHL.HST.030.002.WIN`, `ENG.OPS.100.101.BLD`, `ENG.OPS.100.102.BLD`,
  `ENG.OPS.100.201.BLD`, `ENG.QAH.050.101.BLD`.
- **Templates widget in the editing type sidebar** (`CNTRL-F-041` / #205, branch
  `claude/issue-198-27eee5`): the type's templates as cards with the start of
  each body (`SHL.CRL.330.101`), a plus that adds and opens "New ‹type›"
  (`330.201`), and a default pick that waits for Save (`330.202`). The Default
  template property (`ENG.VLT.320.217`) is read from the type object first.
  Retires `CVS.SCM.410.202` and the Zone 4 template list.
- Bank sync in the finance plugin (CNTRL-F-044 / #212). `plugins/finance` connects a bank
  through SimpleFIN (paste a setup token) or Plaid with your own keys (Hosted Link), and books
  each transaction as a ledger entry on a BudgetAccount: outflows to `Expenses:Uncategorized`,
  inflows to `Income:Uncategorized`, no floats, deduped per account. Sync runs on Sync now and
  at most 6 calls a day per connection over a 90-day window. Bank secrets go to the OS secret
  store (Secret Service on Linux) through the plugin host, never into object properties. The
  old bank code in core (`extensions/conn-banking-sync`, `installed-surfaces` banking and its
  sample panel) is removed. Codes `PLG.BNK.410.001`, `410.201`, `420.201`, `610.101`,
  `610.201`, `610.401`.
- **Editing type sidebar** (`CNTRL-F-039` / #203, branch
  `claude/project-thread-wxmg97`, [#262](https://github.com/PoweredUpLabs/Central/pull/262)). Edit type in the properties
  sidebar now shows the editing type sidebar in its place (`SHL.CRL.220.101.DSK`);
  the Types panel's Edit opens the same sidebar with its preview. Name and plural
  are a draft until Save; Cancel, × or a click outside drops them and puts back
  any Layout or Description change (`SHL.CRL.220.201.DSK`). A System type's name
  is read-only and its plural can change (`SHL.CRL.310.201.DSK`). The old Sprint
  15 "Type settings" row and `CVS.SCM.410.101.DSK` are retired.
- **Widgets rail: Edit widgets / manage sections** (`CNTRL-F-047` / #233). Edit widgets
  (`SHL.SPC.280.201.DSK`) opens manage-sections (`SHL.SPC.280.101.DSK`) to reorder, hide,
  and restore widget-rail sections; widget rows can be reordered and removed in edit mode.
  Section order persists in Space channel preferences.

- **Packs as plugin dependencies** (`CNTRL-F-043` / #217, branch
  `claude/project-thread-wxmg97`, [#256](https://github.com/PoweredUpLabs/Central/pull/256)). A plugin that lists type packs in
  `plugin.toml` (`[requires] packs`) gets an offer card on Install for the packs
  the Space lacks; confirming installs the packs, then the plugin
  (`MKT.PCK.210.203.DSK`). New Freelance & 1099 Financial Ops type pack (Time
  block, Invoice, Transaction, Receipt) on the Packs tab. The plugin SDK rejects
  pack ids that aren't lowercase kebab case.

- **Every shell control carries a Dewey code** (`CNTRL-T-024` / #185, branch
  `claude/issue-198-27eee5`). About 145 clickable areas and text fields under
  `apps/central-shell/ui` that had no `accessible-label`, and about 50 that
  used a phrase in its place, now carry their draft code, with sub-actions told apart by
  `accessible-value`. `eng_ops_010_101` now fails on an uncoded control or a
  phrase label; backdrops are marked `dewey-exempt`. The New Type dialog
  (`SHL.SPC.220.202.DSK`) now looks like the New space dialog.

- **Kanban exports use CNTRL- ids** (`PLG.GIT`, branch
  `claude/issue-204-layout-widget-n4t544`, [#255](https://github.com/PoweredUpLabs/Central/pull/255),
  supersedes #239). `conn-github-projects` reads legacy `CEN-` work item ids
  and always exports `CNTRL-` (`normalize_cntrl_token`); the Grok id
  `cancelled` maps to Canceled. The Canceled status itself was already on
  `staging`.
- **Link notes and tasks** (`CNTRL-F-010` / #131, branch
  `claude/issue-204-layout-widget-n4t544`, [#254](https://github.com/PoweredUpLabs/Central/pull/254),
  supersedes #209). Object properties show linked objects as chips in the
  properties sidebar, with a search popover picker; backlinks show in the right
  sidebar and the Links panel. Codes `CVS.SCM.230.201`, `230.207`, `230.101`,
  `CVS.BLK.150.101`, `ENG.VLT.320.208`, `320.246`, `ENG.VLT.230.202`.
- **Layout widget in the editing-type sidebar** (`CNTRL-F-040` / #204, branch
  `claude/issue-204-layout-widget-n4t544`, [#247](https://github.com/PoweredUpLabs/Central/pull/247)). The sidebar's layout controls
  move into `ui/rsb/layout-widget.slint` (`SHL.CRL.320.001`, with #198's
  Description switch inside it) and show Bookmark, Set and Collection layouts
  read-only. The object page header now follows the type's header position,
  properties view and full width. Catalog rows `ENG.VLT.320.231` (now Alpha),
  and proposed `320.287` Full width and `320.288` Properties view.
- **Agent provider layer MVP** (`CNTRL-F-014` / #140): unified `AgentProvider` /
  `ProviderRegistry` in `extensions/ai-hub/src/agent/` with cloud presets
  (OpenAI, Anthropic, Gemini, xAI, OpenRouter, Together, Fireworks, Groq,
  Mistral, Cohere, Perplexity, DeepSeek, Azure OpenAI, Hugging Face), local
  runtimes (Ollama, llama.cpp, LM Studio), and a plugin SDK runtime seam.
- **A note's header: Description switch and Up, Across, Library** (`CNTRL-F-035` /
  #198, [#244](https://github.com/PoweredUpLabs/Central/pull/244)). The editing
  type sidebar has a Description Show / Hide switch (`SHL.CRL.320.205.DSK`); hiding
  keeps each object's text. Notes get Up (`parent`), Across (`across`) and Library
  as default User properties in their header (`ENG.VLT.320.284`–`286.COR`), with
  hover tips on Up and Across (`CVS.BLK.120.301.DSK`). Vaults that used the early
  `up` / `x` keys migrate to `parent` / `across` on open.

### Fixed

- **Channel rail width docs match code** (`CNTRL-B-004` / #127,
  [#188](https://github.com/PoweredUpLabs/Central/pull/188)). Token mapping
  and current-focus now say 200 / 64 / 0 for the channel sidebar and 200 / 0
  for widgets, matching `design-tokens.slint`.

### Changed

- **Slint `material-dark` build style removed** (`CNTRL-T-004`).
  `apps/central-shell/build.rs` now uses `fluent-dark`, because
  `ui/sprint-21-editor.slint` imports `Palette` from `std-widgets` and an unset
  style would follow the OS light/dark theme. Follows #77, which left that leftover on purpose
  (branch `cursor/cntrl-t-004-remove-material-dark-cf2b`,
  issue [#124](https://github.com/PoweredUpLabs/Central/issues/124)).
- **App version is now `0.0.2`** (Powerline's choice). The Cargo workspace,
  `central --version`, the status bar and Settings show `0.0.2`; release names
  keep the date stamp, so build `v26.12.03b3` carries `0.0.2`.
- **Versioning doc defines both numbers** (`docs/versioning/versioning.md` §0):
  the date stamp (`vYY.MM.DDbN`) is the release tag and file name; SemVer
  (`0.0.2`) is the app's own version shown inside the app.

### In review (open pull requests, top priority, do not redo)

- **Properties panel, block views and editor primitives in Slint, with Dewey
  codes** ([#72](https://github.com/PoweredUpLabs/Central/pull/72), branch
  `claude/slint-properties-panel-9fxf84`, opened against `main`). Adds
  `ui/inspector.slint` (ObjectInspector, 320px, Properties /
  History tabs; the Relations tab was folded into Properties later), `ui/blocks.slint` (BlockView: paragraph, heading, to-do, code,
  callout, hover gutter), `ui/primitives.slint` and `ui/editor-layout.slint`
  (EditorLayoutPreview), exported from `central.slint` but not yet mounted in
  the shell. New tokens `layout-inspector-width`,
  `layout-editor-content-width`, `color-accent-primary-soft`. Puts Dewey v4
  codes in `accessible-label` on the new controls and on the older shell
  controls that had plain labels, told apart by `accessible-value`. Adds the test helper
  `tests/support/dewey_select.rs` and proposes codes for nine uncoded controls
  in `docs/taxonomy/dewey-proposed.md`. At the time of writing it was being
  brought up to date with `staging` (not yet confirmed on GitHub).
- **SemVer for public releases** ([#76](https://github.com/PoweredUpLabs/Central/pull/76),
  draft, branch `claude/project-thread-w5hdly`). New §1b in
  `docs/versioning/versioning.md`: public releases use `MAJOR.MINOR.PATCH`
  from `0.1.0`; each batch stamp maps to a pre-release such as
  `0.1.0-nightly.20261203.1`; candidates use `-rc.N`. The
  `design-tokens.slint` header now points at the Figma file "Central — Screens
  & Workflows (Dewey v4)" and its `CentralTokens` collection. Lists three
  follow-ups (release script, update-notice ordering, PKGBUILD `epoch=1`).
- **Material Design removed** ([#77](https://github.com/PoweredUpLabs/Central/pull/77),
  merged 2026-12-03, branch `claude/project-thread-7opxyb`). About 45 mentions
  in 33 files reworded or renamed: `docs/rules/material-design.md` becomes
  `docs/rules/design-system.md`; `MATERIAL_DARK_*` / `material_dark()` become
  `CENTRAL_DARK_*` / `central_dark()`; `material-dark-*` tokens become
  `central-dark-*`; two tests renamed. Adds a work-tracking rule to
  `docs/rules/agent-mandate.md` (New task template plus the Central tag).
  The leftover Slint `material-dark` build style is removed in `CNTRL-T-004`.
  Still left on purpose: the 17 placeholder Material Symbols icons
  (`CNTRL-T-005`), and two Material comments that #72 adds.
- **`architecture.md` moved into `docs/`.** The architecture doc is
  [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md). Design-process guides are in
  `Design/design-process/`.

### Added

- `scripts/release.sh` and a manual-only *Central release (draft)* workflow
  that put every versioned build in a draft GitHub Release with the full set
  of files (pacman package, tarball, binary, `SHA256SUMS`, Windows exe from
  Actions). `docs/releases.md` explains where releases live and how to cut,
  install and test one
  ([#74](https://github.com/PoweredUpLabs/Central/pull/74), merged).
- Design-process guides, now in `Design/design-process/`: rewritten design gates,
  plus `labeling.md`, `screen-inventory.md`, `token-mapping.md`, `findings.md`
  and a README that names the Figma file and the source-of-truth order
  ([#75](https://github.com/PoweredUpLabs/Central/pull/75), merged).
- This changelog and the agent handoff note
  [`docs/status/current-focus.md`](docs/status/current-focus.md).

### Changed

- **Properties supersede relations.** Code, UI text, Dewey titles, docs and the
  agent rules now say "property" only. `PropertyValue::Relation` /
  `PropertyKind::Relation` become `Object`, the UI type "relation" becomes
  "object", the inspector's Relations tab is folded into Properties, and the
  `relations` index table becomes `property_links` (migration 5901; older
  builds will refuse an upgraded vault). Older vaults still load: serde
  aliases and legacy tokens read the old names
  (branch `claude/project-thread-zebedj`).
- The Linux release workflow no longer runs on pushed tags and no longer
  publishes on its own; publishing a draft creates its tag
  ([#74](https://github.com/PoweredUpLabs/Central/pull/74), merged).
- `.gitignore` ignores local `releases/` build output
  ([#73](https://github.com/PoweredUpLabs/Central/pull/73), merged).

### Builds

- `v26.12.03b1`: draft GitHub Release built on Deandra from `staging` at
  `6159768` (after #73, #74, #75). Linux files only; not published.
- `v26.12.02b3`: draft re-uploaded with the missing tarball. Not published.
- `v26.12.03b2` is planned once #72 and #76 are merged.

### Design files (outside this repo)

Figma work from the same day. Listed here so code agents know it exists; the
details are in [`docs/status/current-focus.md`](docs/status/current-focus.md).

- "Central — Screens & Workflows (Dewey v4)" is the working file. Its
  Dev / Staging page now holds the vault login and setup screens
  `SHL.SET.010`–`SHL.SET.060` (`.DSK`), the Settings window pages
  `SHL.SET.070.001`–`070.010` and the Set a PIN dialog `SHL.SET.410.001`.
  Page 4, "Merged from older files", holds 12 Anytype-style menus, three
  shadow styles and three MVP screens carried over from older files.
- The two older files, "Central — v4 Dewey Wireframes" and "Central — Anytype
  / Sovereign OS Design System", are retired; Powerline is deleting them.
- A "Central — Team Library" Figma file (components, colours, text styles,
  icons) is being built.
- The new `SHL.SET` codes still need rows in `docs/taxonomy/` after the
  `staging` merge.
- Settings pages: the Security page has the Figma header (lock icon, 28px bold title) and every Settings page now fills the canvas 24px in from its edges instead of stopping at 680px (CNTRL-F-304, claude/settings-page-frame).
- On a computer with no secure key store, the vault entry flow no longer lets the owner skip login security while saving the key: a password or PIN is required (CNTRL-B-027).
- The dock's Command Center button is the dashboard icon from the Team Library (`dock-command-center`), with "Command Center" shown on hover instead of the letter C (`SHL.DOK.110.201.DSK`, claude/dock-command-center).
- A computer with no secure key store now gets a pop-up on the Save your vault key step (`SHL.ENT.410.104.DSK`, `no-key-store-dialog.slint`): Central will use a password or PIN instead, which is less secure; update the system or hardware. Back or continue (CNTRL-B-027).
- Left rail: each section heading has an ellipsis (shown on hover) that opens the Team Library section menu: Types has New type, Edit types, Hide section and Manage sections; Favorites, Saved views, Tools and Recent have Hide section and Manage sections (`SHL.RAL.410.103.DSK`, `SHL.RAL.410.104.DSK`, claude/left-rail-section-menus). The heading's "+" and Show empty buttons now also appear on hover only.
- Left rail edit mode (`SHL.RAL.020.002`): "Edit widgets" now turns the rail into the Space bentos list, where sections are reordered, taken out or switched off, each type has its own show/hide eye kept per space, and "+ Add bento" brings a section back (#940, claude/space-bentos-940).
- Left rail: the space name has a menu on its chevron (Space settings, Manage sections, Delete space; Mute left off until there is a mute setting; `SHL.RAL.410.102.DSK`). A "+" tile in the dock was tried and taken out; New space stays in the space switcher.
- Left rail: Up and Down on a rail row move the focus to the previous or next stop (`SHL.RAL.360.001.DSK`); the left rail keeps its 256 width and hides when dragged narrower (`SHL.RAL.001.301.DSK`, now tested).
- The Bin has Bin and History tabs, drawn as the library Button Group (the open tab filled with the accent, the other outlined), and the same search, filter and sort buttons as the query views. Search matches the name or type, the filter keeps one type, and the sort has deleted date, name and type. History lists everything ever removed from the space, newest first, and says whether it was moved to the Bin or deleted forever (SHL.RAL.240.001, #884). Restore, Delete and Select all only act on the rows you can see.
- Left rail: Delete space in the space menu shows the type-the-name box (`SHL.RAL.410.201.DSK`); now covered by a test.
- New space is now in the account menu of the start menu (`SHL.STM.410.005.DSK`), opening the New space window (`SHL.DOK.410.201.DSK`); the row is gone from the space switcher.
