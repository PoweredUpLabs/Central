# Screen inventory

> Every screen in **Central — Screens & Workflows (Dewey v4)**
> (<https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu>). Active builds live under
> **`--- Screens`** (`154:45763`): Vault Entry `154:45767`, Home Page `264:41266`,
> Object & Block Editor `1100:15042`, Views `1112:15041`. Frame links below are from
> the 2026-12-03 Production draw (now migrated or mirrored on **`--- Screens`**; legacy
> copies on **`References`** `154:27755` under **`--- Powerline's World`**). Built 2026-12-03 (America/Denver).

Shell chrome uses Team Library instances; shell parts carry their own IDs:

- **Channel sidebar** (was Channels rail) `shell-channels-rail`: SHL.DOK.110.201 (Command Center), 120.201 (Agent CC), 210.101 / 210.201 (Spaces), 220.101 (Community Hubs), 410.201 (New Space). The Settings row is `UNCODED`.
- **Space sidebar** `shell-space-sidebar`: SHL.RAL.210.009, 210.101, 210.201, 220.101, 220.201, 230.101, 230.102, 230.103, 240.201.
- **Topbar** `shell-topbar`: SHL.TOP.110.101 (breadcrumb), 110.102 (back/forward), 120.101 (search), 130.201 (New), 140.101 (sync), 140.401 (Share), 150.201 (Ask Central Agent).
- **Co-Pilot drawer** `copilot-drawer`: AGT.CMD.210.501.

Codes in the last column sit on regions inside the screen (all `.DSK` unless shown).

## 1 · Home, dashboards and inbox

| Screen ID | Screen | Also inside | Figma |
|---|---|---|---|
| `SHL.BNT.240.101.DSK` | Global Command Center | SHL.BNT.110.203, 310.101–104 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=5-2) |
| `SHL.BNT.240.102.DSK` | Space Overview dashboard | SHL.BNT.010.002, 110.202–203, 310.101, 310.103; tool widgets APP.LDG/BIL/TIM/VOT .310.101 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=9-220) |
| `CVS.QRY.210.101.DSK` | All Objects (`all-objects-page`) | — | [open](https://www.figma.com/design/NBPi6LZ9HKe2En69WBqo7N?node-id=993-20861) (was `SHL.SPC.260.101`; S&W `1234:8733`) |
| `SHL.DOK.240.101.DSK` | Notification inbox | — | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=9-888) |

## 2 · Object editor

| Screen ID | Screen | Also inside | Figma |
|---|---|---|---|
| `CVS.BLK.010.001.DSK` | Object editor | Editor body: CVS.BLK.110.201–203, 120.101, 120.201–202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=9-1021) |
| `CVS.BLK.210.303.DSK` | Slash menu | Editor body, plus PLG.INV.350.201 (`/invoice`) | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=9-1318) |
| `SHL.RAL.270.001.DSK` (was `CVS.BLK.130.101.DSK`) | Properties and backlinks | Editor body, plus CVS.BLK.150.101 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=9-1641) |
| `CVS.BLK.410.001.DSK` | Object menu | Editor body, plus CVS.BLK.160.101, CVS.SHR.410.401, SHL.ENT.040.203 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=9-1980) |
| `CVS.BLK.400.201.DSK` | New object: type, then template | Editor body, plus CVS.SCM.400.101–102 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=9-2306) |
| `CVS.BLK.160.101.DSK` | Version history | Editor body | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=9-2670) |

## 3 · Sets and views

| Screen ID | Screen | Also inside | Figma |
|---|---|---|---|
| `CVS.QRY.210.201.DSK` | Table | Set chrome: CVS.QRY.010.001, 010.201, 110.201–203; plus CVS.QRY.210.202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=11-2352) |
| `CVS.QRY.220.201.DSK` | Kanban | Set chrome, plus CVS.QRY.220.202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=11-2768) |
| `CVS.QRY.230.201.DSK` | Timeline | Set chrome, plus CVS.QRY.420.001 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=11-3132) |
| `CVS.QRY.240.101.DSK` | Gallery | Set chrome, plus CVS.QRY.240.102 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=11-3475) |
| `CVS.QRY.250.101.DSK` | List | Set chrome, plus CVS.QRY.250.103 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=11-3823) |
| `CVS.QRY.260.201.DSK` | Calendar | Set chrome, plus CVS.QRY.260.202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=11-4194) |
| `CVS.QRY.270.101.DSK` | Graph | Set chrome, plus CVS.QRY.270.202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=11-4605) |

## 4 · Schema

| Screen ID | Screen | Also inside | Figma |
|---|---|---|---|
| `CVS.SCM.210.203.DSK` | Type library | CVS.SCM.210.201 (New type) | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=12-4116) |
| `SHL.RAL.250.001.DSK` | Editing type sidebar (was `CVS.SCM.410.101`, retired) | CVS.SCM.210.202, 410.201, SHL.RAL.330.101, 330.201, 330.202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=12-4400) |
| `CVS.SCM.230.101.DSK` | Property library | — | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=12-4691) |
| `CVS.SCM.220.201.DSK` | Template editor | CVS.SCM.220.202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=12-4979) |

## 5 · Agents

| Screen ID | Screen | Also inside | Figma |
|---|---|---|---|
| `AGT.CMD.210.201.DSK` | Agent CC (multi-agent center) | AGT.CMD.210.202, 210.203, 310.201 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=12-5231) |
| `AGT.PRF.210.501.DSK` | Space agent chat | AGT.PRF.110.401–404 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=12-5425) |
| `AGT.CMD.010.001.DSK` | Co-Pilot drawer on an object | CVS.BLK.010.001 (the object behind it) | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=12-5711) |
| `SHL.CFL.410.501.DSK` | Conflict arbiter | CVS.BLK.010.001 (the object behind it) | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=12-6001) |
| `AGT.CMD.310.201.DSK` | Local model manager | AGT.RTR.210.201.COR | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=12-6254) |

## 6 · Sharing, Spaces and Bin

| Screen ID | Screen | Also inside | Figma |
|---|---|---|---|
| `CVS.SHR.210.101.DSK` | Shared data | CVS.SHR.210.102, 210.103, 210.401 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=13-5888) |
| `CVS.SHR.220.201.DSK` | Members | — | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=13-6194) |
| `SHL.DOK.410.201.DSK` | New Space modal | SHL.DOK.410.203 (sandbox) | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=13-6464) |
| `SHL.RAL.240.001.DSK` | Bin | SHL.RAL.240.202, 240.203 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=13-6618) |

## 7 · Marketplace and Settings

| Screen ID | Screen | Also inside | Figma |
|---|---|---|---|
| `EXT.MKT.010.001.DSK` | Marketplace overlay | EXT.MKT.110.101; type tabs HUB · PCK · TMP (deferred) · PLG · TOL (TTL→TOL reinstated 2026-12-12) | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=13-6924) |
| `EXT.MGR.010.001.DSK` | Extension hub (list and details) | `.110.101` search, `.120.201` header, `.220.101` side rail list, `.410.101` remove dialog, `.910.101` nothing installed | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=4313-1584) |
| `UNCODED` | Settings · Appearance | SHL.SET.210.201, 210.202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=13-7140) |
| `UNCODED` | Settings · Identity and vault | SHL.SET.220.101, 220.201, 220.202, 230.201, 240.101 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=13-7307) |

## 8 · Tools

| Screen ID | Screen | Also inside | Figma |
|---|---|---|---|
| `APP.LDG.210.201.DSK` | Ledger (double-entry) | APP.LDG.220.201, 310.101; PLG.INV.310.101 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=15-7038) |
| `PLG.INV.210.201.DSK` | Invoice board | — | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=15-7350) |
| `PLG.TPO.210.201.DSK` | Time auto-scheduler | PLG.TPO.350.201 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=15-7619) |
| `TOL.POL.210.201.DSK` | Voting roadmap board | TOL.POL.310.101 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=15-7889) |

## 9 · Mobile

| Screen ID | Screen | Also inside | Figma |
|---|---|---|---|
| `SHL.ENT.020.001.MOB` | Mobile bottom navigation (390×844) | — | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=15-8164) |

## 10 · Workflows

Twelve flow boards in the [Workflows section](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=18-7881). Each step card links to its screen and shows the IDs it touches.

| Flow | IDs in order |
|---|---|
| First launch | SHL.BNT.240.101 → SHL.DOK.410.201 → SHL.DOK.410.203 → SHL.BNT.240.102 |
| New Space | SHL.DOK.410.201 → SHL.DOK.210.201 → CVS.SHR.220.201 |
| Create a type, then objects, then views | CVS.SCM.210.203 → 210.201 → SHL.RAL.250.001 / CVS.SCM.410.201 / 210.202 → 230.101 → CVS.QRY.210.201 → 220.201 |
| Create an object: type, then template | SHL.TOP.130.201 → CVS.BLK.400.201 → CVS.SCM.220.201 / 220.202 → CVS.BLK.010.001 |
| Edit an object | CVS.BLK.010.001 → 210.303 → SHL.RAL.270.001 → CVS.BLK.410.001 → 160.101 |
| Share, then revoke | SHL.TOP.140.401 → CVS.SHR.220.201 → 210.101 → 210.102 / 210.103 → 210.401 |
| Ask Central Agent three ways | SHL.TOP.150.201 + AGT.CMD.010.001 · SHL.RAL.210.203 + AGT.PRF.210.501 · SHL.DOK.120.201 + AGT.CMD.210.201–203 · AGT.CMD.310.201 + AGT.RTR.210.201.COR |
| Dashboards and widgets | SHL.BNT.240.101 → 240.102 → APP.LDG.310.101 / PLG.INV.310.101 |
| Install from the marketplace | EXT.MKT.010.001 → EXT.MKT.113.101 → EXT.MKT.213.201 → SHL.RAL.210.005 → APP.LDG.210.201 |
| Conflict resolution | SHL.TOP.140.101 → SHL.CFL.410.501 → CVS.BLK.010.001 |
| Delete, restore or purge | CVS.BLK.410.001 → SHL.RAL.240.001 → 240.202 / 240.203 |
| Settings and the vault | Settings (UNCODED) → SHL.SET.210.201 / 210.202 → 220.101 / 220.202 → 230.201 / 240.101 → 220.201 |

## 11 · Vault and settings (`1 ∙ Vault Entry`)

Drawn 2026-12-03 (originally Dev / Staging; now built under **`--- Screens` → `1 ∙ Vault Entry`**, `154:45767`) in three sections: vault setup and unlock, Security and the app lock, and all Settings pages. They replace the two `UNCODED` Settings rows in section 7 once reviewed.

| Screen ID | Screen | Also inside | Figma |
|---|---|---|---|
| `SHL.SET.010.001.DSK` | Vault · Welcome | SHL.ONB.010.201, 010.202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=22-7959) |
| `SHL.SET.020.001.DSK` | Vault · Your vault key | SHL.ONB.010.201 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=22-8015) |
| `SHL.SET.030.001.DSK` | Vault · Make it yours | SHL.SET.220.204, 240.202, 240.203 (not built) | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=23-7994) |
| `SHL.SET.040.001.DSK` | Vault · Setting up your vault | SHL.ONB.010.201 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=23-8047) |
| `SHL.SET.040.002.DSK` | Vault · Vault is ready | SHL.ONB.010.201 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=207-21525) |
| `SHL.SET.050.001.DSK` | Vault · Open your vault with its key | SHL.ONB.010.202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=24-8017) |
| `SHL.SET.060.001.DSK` | Vault · Unlock with PIN | SHL.SET.250.202, 250.303 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=24-8094) |
| `SHL.SET.060.002.DSK` | Vault · Unlock with password | `SHL.SET.250.202`, `SHL.SET.250.305` | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=41-10069) |
| `SHL.SET.070.001.DSK` | Settings · Security | SHL.SET.250.202, 250.301, 250.303, 250.304 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=29-8255) |
| `SHL.SET.410.001.DSK` | Lock Central · PIN | SHL.SET.250.202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=29-8443) |
| `SHL.SET.410.002.DSK` | Lock Central · Password | `SHL.SET.250.202`, `SHL.SET.250.305` | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=41-9851) |
| `SHL.SET.070.002.DSK` | Settings · Identity | SHL.SET.220.101, 220.201–220.204 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=32-8436) |
| `SHL.SET.070.003.DSK` | Settings · Appearance | SHL.SET.210.201, 210.202, 210.205, 500.801 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=32-8710) |
| `SHL.SET.070.004.DSK` | Settings · Editor | SHL.SET.210.203, 210.204 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=32-8980) |
| `SHL.SET.070.005.DSK` | Settings · Language & region | SHL.SET.800.801, 210.206 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=32-9228) |
| `SHL.SET.070.006.DSK` | Settings · Vault & storage | SHL.SET.240.102, 240.202, 240.203 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=32-9470) |
| `SHL.SET.070.007.DSK` | Settings · Devices | SHL.SET.240.101, 240.201, 250.201 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=33-9182) |
| `SHL.SET.070.008.DSK` | Settings · API keys | SHL.SET.230.201, 230.202 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=33-9441) |
| `SHL.SET.070.009.DSK` | Settings · Shortcuts & help | SHL.SET.800.301, 260.101 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=33-9696) |
| `SHL.SET.070.010.DSK` | Settings · Updates | SHL.SET.270.201 | [open](https://www.figma.com/design/6VXAVTK9pJc1hTw0nyKvhu?node-id=33-9991) |

Flows on that page: "Vault · first run" (010 → 020 → 030 → 040), "Vault · new device" (010 → 050), "Vault · returning with PIN login on" (060.001, then the dashboard) and "Settings · all pages" (070.001–010).

## Not drawn yet

Matrix view, mind-map view and range timeline, PLG setup screens, and mobile screens beyond SHL.ENT.020.001. See [`findings.md`](findings.md).
