# Dewey codes for the nine formerly uncoded shell controls

> **Status: approved by Powerline on 2026-12-03 and applied to the controls (📋 until tested and reviewed, like every v4 ID).** These nine controls had no fitting code in
> `dewey-draft.md` or `docs/sprint-plan.md`. Each proposal below follows the v4 grammar
> (`LLL.MMM.SSS.FFF.PPP`) and the `SSS` / `FFF` matrices in `dewey-draft.md` §3.4, and
> none collides with a code already used in `docs/` or `apps/`.
>
> Each control's accessible-label is now its code. These IDs still need to move into the
> code tree in `dewey-draft.md` / `docs/sprint-plan.md`.

| Proposed code | Control (where) | What it covers | Why this slot |
|---|---|---|---|
| `SHL.CHN.130.201.DSK` | Open settings (`shell.slint`, gear button in the channel sidebar) | Settings button in the channel sidebar that opens Settings | The button sits in Zone 1; `1xx` holds rail pins and buttons (`110`, `120` are the two global pins), so `130` is the next slot. Kept out of `SHL.SET.010`–`070` and `410`, which the Figma work uses for the vault and settings screens. |
| `SHL.SPC.220.204.DSK` | New object (`space-sidebar.slint`, "+ New ‹type›") | Create an object of the type selected in the Object Types section | `220` is the Object Types section (`220.202` is "+ New Type"); `2xx` write. Kept apart from the topbar's `SHL.TOP.130.201.DSK`. |
| `SHL.SPC.230.105.DSK` | Shared data (`space-sidebar.slint`) | Sidebar link to the Shared Data ledger (`CVS.SHR`), with its badge count | `230` holds the sidebar nav links (`230.101`–`230.104`); next free slot. |
| `CVS.SCM.010.001.DSK` | Open types (`cvs-scm.slint`, "Types" button) | Schema & types panel frame and the button that opens it | `SCM` module; `010` region frame. `CVS.SCM` has no frame code yet. |
| `CVS.SCM.010.002.DSK` | Close library (`sprint-16.slint`) | Templates and property library overlay frame and its close button | The overlay hosts several `CVS.SCM` features (`230.101` library, `400.101` template picker), so its close belongs to the frame, not one feature. |
| `CVS.BLK.010.002.DSK` | Open editor marks (`sprint-21-editor.slint`, "Marks" button) | Editor tools surface frame and the button that opens it | The surface holds many `CVS.BLK` features (marks `210.313`, layouts `140.00x`, and more), so its opener belongs to a frame code. |
| `CVS.BLK.120.102.DSK` | Featured properties (`sprint-15-object-chrome.slint`) | Featured properties row under the title, read-only display | `120` is the properties header; `1xx` read. Placement is set by `CVS.SCM.410.201.DSK`. |
| `CVS.BLK.110.401.DSK` | Object Private / Shared toggle (`inspector.slint`) | Object-level visibility switch between private and shared | `110` is the object header (title, icon, type); `4xx` privacy. The per-property lock stays `CVS.BLK.120.401.DSK`. |
| `CVS.BLK.210.201.DSK` | To-do checkbox (`blocks.slint`) | To-do block checkbox marks the block done or not done | `210` is block editing; `2xx` write. `210.2xx` is unused (`210.3xx` is keys and other micro-interactions). |

## How each control is labelled

Sub-actions keep the existing convention: they share the code and are told apart by
`accessible-value`.

- Open settings: `SHL.CHN.130.201.DSK`, value `open`
- New object: `SHL.SPC.220.204.DSK`, value `create`
- Shared data: `SHL.SPC.230.105.DSK`, value `open`
- Open types: `CVS.SCM.010.001.DSK`, value `open`
- Close library: `CVS.SCM.010.002.DSK`, value `close`
- Open editor marks: `CVS.BLK.010.002.DSK`, value `open`. The Sprint 21 editor surface that held this button was removed on `staging` (Sprint 59), so no control carries the code now; it stays reserved for the editor tools surface.
- Featured properties: `CVS.BLK.120.102.DSK`, value is the featured line, as today
- Object visibility: `CVS.BLK.110.401.DSK`, value `private` or `shared`, as today
- To-do checkbox: `CVS.BLK.210.201.DSK`, checked state as today

# Dewey codes for the status bar

> **Status: approved by Powerline on 2026-12-04 and applied to the status bar
> (`apps/central-shell/ui/status-bar.slint`; 📋 until tested and reviewed, like every v4
> ID). Powerline chose `SHL.SET.270.101.DSK` for the version, so a click opens
> Settings › Updates.** The Team Library
> component `shell-status-bar` (Figma node 29:403, 1180×24) has one coded part, Sync
> status `SHL.TOP.140.101.DSK`, and four parts named `UNCODED`. None of the codes
> below is used in `docs/`, `apps/` or `crates/`.
>
> The whole bar goes in `SHL.TOP` (Zone 3), because the Figma component already puts its
> sync status there, so every part of the bar is found under one module.

| Code | Part (Figma layer) | What it covers | Why this slot |
|---|---|---|---|
| `SHL.TOP.020.001.DSK` | `shell-status-bar` | The 24px status strip along the bottom of the canvas | `0xx` region frame; `010.001` is the topbar's frame, so the bottom strip takes `020.001`. |
| `SHL.TOP.140.101.DSK` | Sync status (already coded) | "Synced to Deandra · 2 min ago" with its dot | Existing code; the status bar copy is told apart by value `status-bar`. |
| `SHL.TOP.140.402.DSK` | Vault privacy ("Private vault") | Shows whether the vault is private or shared | `140` is sync and sharing (`140.401` is Share); `4xx` privacy. |
| `SHL.TOP.150.101.DSK` | Agent activity ("Pepper idle") | What Pepper is doing now: idle, thinking, running a task | `150` is Pepper (`150.201` opens the drawer); `1xx` read. |
| `SHL.TOP.180.101.DSK` | Object stats ("412 words · 2 tasks open") | Counts for the open object | `180` is the next free group; `1xx` read. |
| `SHL.SET.270.101.DSK` | Version ("v26.12.03b2") | The running build's version; a click opens Settings › Updates | Sits with Updates (`SHL.SET.270.201.DSK` is the new-version notice); `1xx` read. Chosen over `SHL.TOP.190.101.DSK` so the click belongs to Updates. |

# Dewey codes for the properties sidebar and editing type sidebar

> **Status: proposed 2026-12-10, waiting on Powerline's OK.** One issue per component under epic #122. Codes follow the v4 grammar and the `SSS` / `FFF` matrices in `dewey-draft.md` §3.4 and don't collide with codes used in `docs/` or `apps/`. `CVS.BLK.130.101.DSK` and `CVS.SCM.210.202.DSK` already exist and are reused.

| Proposed code | Control | Issue |
|---|---|---|
| `CVS.BLK.130.301.DSK` | Properties toggle button (eye icon) and Ctrl+Shift+R | #200 |
| `CVS.BLK.130.103.DSK` | Local section of the object properties sidebar (`CVS.BLK.130.101.DSK`, #201) | #202 |
| `CVS.SCM.310.201.DSK` | Type name and plural name, in the editing type sidebar (`CVS.SCM.210.202.DSK`, #203) | #203 |
| `CVS.SCM.310.202.DSK` | Layout widget | #204 |
| `CVS.SCM.310.203.DSK` | Layout type | #204 |
| `CVS.SCM.310.204.DSK` | Header position | #204 |
| `CVS.SCM.310.205.DSK` | Properties view | #204 |
| `CVS.SCM.310.206.DSK` | Full width | #204 |
| `CVS.SCM.310.207.DSK` | Templates widget | #205 |
| `CVS.SCM.310.208.DSK` | Properties widget | #206 |
| `CVS.SCM.310.209.DSK` | Header section | #206 |
| `CVS.SCM.310.210.DSK` | Properties panel section | #206 |
| `CVS.SCM.310.211.DSK` | Hidden section | #206 |
| `CVS.SCM.310.212.DSK` | Found in objects section | #206 |
| `CVS.SCM.310.301.DSK` | Drag a property between sections | #206 |
