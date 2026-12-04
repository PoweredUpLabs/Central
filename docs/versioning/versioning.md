# Versioning (Central)

> Adapted from upstream grounded-rules versioning constitution, then extended for
> Dewey immutability and the shared Slint / Figma UI kit.
> Related: [`ui-kit-changelog.md`](ui-kit-changelog.md) · [`../taxonomy/dewey-draft.md`](../taxonomy/dewey-draft.md).

Central uses **four orthogonal tracks**. Do not mix them.

| Track | What it versions | Format |
|-------|------------------|--------|
| **Release / batch** | Implementation sessions, `/NF` work; every quick test build | `vYY.MM.DD` / `vYY.MM.DDbX` |
| **App version** | The version the app itself reports (status bar, Settings, `central --version`) | SemVer `MAJOR.MINOR.PATCH` (§1b) |
| **UI kit** | Shared Figma page 3 components ↔ Slint kit parts | Semver (`MAJOR.MINOR.PATCH`) |
| **Dewey feature ID** | Product address only — **not versioned** | Immutable `LLL.MMM.SSS.FFF.PPP[-III]` |

## 0. The two numbers on every build

Powerline's decision (2026-12-03): every Central build carries two numbers, and
each has one job.

| Number | Scheme | Where it appears | Example |
|--------|--------|------------------|---------|
| **Build / release name** | Date stamp `vYY.MM.DD` / `vYY.MM.DDbN` (§1) | GitHub Release tag and title, release file names, pacman `pkgver` | `v26.12.03b3` |
| **App version** | SemVer `MAJOR.MINOR.PATCH` (§1b) | Inside the app: status bar, Settings › Updates, `central --version`; Cargo workspace `version` | `0.0.2` |

How they relate:

- The date stamp says **which build** it is and when it was made. A new one is
  cut for every build (new day → `b1`, each batch → next `bN`).
- The app version says **which version of the app** it is. It changes only when
  Powerline decides the app has moved on (a bump in `Cargo.toml`), so many
  builds in a row can carry the same app version.
- GitHub Releases are always tagged and titled with the date stamp, never with
  the SemVer number. Each release's notes name the app version it carries, for
  example "Staging release v26.12.03b3 · app version 0.0.2".

---

## 1. Release / batch stamps (unchanged)

| Layer | Format | Example |
|-------|--------|---------|
| Release | `vYY.MM.DD` | `v26.10.24` |
| Batch | `vYY.MM.DDbX` | `v26.10.24b1` |
| Cargo / crate display (optional) | `YY.M.D-bX` | `26.10.24-b1` |

Rules:

- New calendar day → batch resets to `b1`.
- One `/NF` · `/NB` · `/RD` implementation session → one batch.
- Do not rebuild the same `vYY.MM.DDbX` without an explicit force override.
- Batch stamps stay orthogonal to Dewey IDs — never embed a batch in a Dewey address.

### Build artifacts and release labels

App binaries and every GitHub Release, test or public, use the release/batch stamp (`vYY.MM.DD` / `vYY.MM.DDbX`). The app version (SemVer, §1b) is what the app shows inside it (§0). The UI kit semver stays on its own track.

Windows release files are named `central-win11-vYY.MM.DDbX.exe` (for example `central-win11-v26.10.24b1.exe`). Do not put `-shell` in release filenames.

Linux release files:

| Artifact | Name |
| --- | --- |
| Release tarball (CI / AUR `-bin`) | `central-YY.MM.DDbX-x86_64-linux.tar.gz` (contains `central`, `central.desktop`, `icons/central.svg`, `icons/central-256.png`, `LICENSE`) |
| Plain binary (legacy / tooling) | `central-x86_64-linux` and smoke-test copies `central-linux-vYY.MM.DDbX` |
| Pacman package (published copy) | `central-vYY.MM.DDbX-x86_64.pkg.tar.zst` |

The Arch Linux / Omarchy packages live under [`packaging/arch/`](../../packaging/arch/) (`central-desktop`, `central-desktop-bin`, `central-desktop-git`). Decision D9: pacman package `central-desktop`, binary and Wayland app id `central`. Inside a pacman build the version is `YY.MM.DDbX-1`.

Dewey IDs are not version strings and do not appear in artifact names or release labels.

Every build for testing goes into a **draft GitHub Release** named by its stamp (tag `vYY.MM.DDbX`, created when the draft is published). Build and upload with `scripts/release.sh` or the *Central release (draft)* workflow; see [`../releases.md`](../releases.md).

### Branches (Central)

| Branch | Role |
|--------|------|
| `cursor/*` (or date stamp branches) | Active feature / batch work |
| `cursor/central-dev-cloud` | Current continuing-dev branch |
| `main` | Production default for Central (forge: `PoweredUpLabs/Central`) |

### Locked (C3)

Default branch is **`main`**. Upstream grounded-rules historically used `master`;
that lock is **not** applied here.

---

## 1b. App version — SemVer

Date stamps say **which build** it is and when it was made. The app version says
**what changed for the person using it**. Both stay (§0); a release is a tested
build, still tagged with its date stamp, that carries the current app version.

### Format

| Kind | Format | Example |
|------|--------|---------|
| App version | `MAJOR.MINOR.PATCH` | `0.0.2` |
| Quick build (every batch), for update ordering | `MAJOR.MINOR.PATCH-nightly.YYYYMMDD.X` | `0.0.2-nightly.20261203.3` |
| Release candidate | `MAJOR.MINOR.PATCH-rc.N` | `0.0.2-rc.1` |

The pre-release forms are for comparing builds (the update notice), not for tags
or release names, which always use the date stamp (§0). Their numbers are the app
version the build is heading for, so a quick build reads as "on the way to 0.0.2".

### Bump rules

| Bump | When |
|------|------|
| **major** | Breaking change: vault or data format that needs a migration, a removed feature, or an extension API break |
| **minor** | New features, backward compatible |
| **patch** | Fixes only |

- The app's own version is **`0.0.2`** (Powerline's choice, 2026-12-03). The
  Cargo workspace (`Cargo.toml`, `version.workspace`), `central --version` and
  the status bar report it. Release names keep the date stamp (§1), so build
  `v26.12.03b3` shows `0.0.2` inside the app.
- While on `0.x`, SemVer treats the API as unstable: a breaking change may bump
  **minor** instead of major. `1.0.0` is a deliberate call, not a side effect.
- After a public release, bump the workspace `version` to the next planned
  version so quick builds carry it (for example `0.0.3` or `0.1.0` once `0.0.2`
  ships).
- A public version is never reused or rebuilt, same as a batch stamp.

### How a batch stamp maps to a pre-release tag

Every batch stamp has exactly one pre-release version: take the next public
version and add `-nightly.` + the full date + `.` + the batch number.

| Batch stamp | Next public version | Pre-release version |
|-------------|---------------------|---------------------|
| `v26.12.03b3` | `0.0.2` | `0.0.2-nightly.20261203.3` |
| `v26.12.04b1` | `0.0.2` | `0.0.2-nightly.20261204.1` |
| `v26.12.04b2` | `0.0.2` | `0.0.2-nightly.20261204.2` |
| `v26.12.04` (no batch) | `0.0.2` | `0.0.2-nightly.20261204.0` |

SemVer compares the date and batch numerically, so quick builds sort by date
and then batch, and every one sorts **below** the public release it leads to:

`0.0.2-nightly.20261203.3` < `0.0.2-nightly.20261204.1` < `0.0.2-rc.1` < `0.0.2`

`rc` is used for candidates instead of `beta` because SemVer compares
pre-release labels alphabetically, and `beta` would sort before `nightly`.

### Promoting a batch to a public release

1. Pick a tested build (for example `v26.12.03b3`).
2. Publish its GitHub Release under its date stamp, as a normal (not pre-)
   release, and name the app version it carries in the release notes.
3. Bump the workspace `version` to the next planned app version.

The date stamp stays the release tag and file name (§1); the app version is
what people see inside the app.

### Not wired yet (follow-ups)

- `scripts/release.sh` does not yet write the app version into the release notes.
- The update notice (`version_is_newer` in `apps/central-shell/src/host_linux.rs`)
  compares digits only, so it would read `0.0.2-nightly.20261203.3` as newer
  than `0.0.2`. It needs SemVer pre-release ordering before tagged quick builds
  ship.
- pacman sorts `26.12.02b3` above `0.0.2`. The first SemVer package needs
  `epoch=1` in the PKGBUILDs so installed batch packages upgrade to it.

---

## 2. Dewey feature IDs — no per-ID version

**Decision (Joshua, provisional):** do **not** put a version on each Dewey feature ID.

- A Dewey ID is an **immutable address** for a product capability.
- It does **not** bump when UI chrome, tokens, or kit parts change.
- **Status** still moves only on a **passing Rust test + review**
  (Roadmap 📋 → Features ✅). See [`../features.md`](../features.md) and
  [`../sprint-plan.md`](../sprint-plan.md).
- If a capability is replaced or removed, retire or supersede the ID in the
  taxonomy docs — do not invent `ID@version`.

### Optional kit linkage (spec field — not backfilled)

Dewey feature rows **may** list which UI kit components they use, so a **major**
kit bump can show which roadmap / feature rows to recheck on Figma Staging.

Optional field (YAML / table / comment — any one form is fine):

```yaml
# Example only — do not require on every row today
id: SHL.TOP.130.201.DSK
kit_components:
  - topbar-primary-new-button
  - filled-button
```

- Field name: `kit_components` (list of **stable component slugs**, not Dewey IDs).
- **Optional.** Do **not** backfill all 138 roadmap rows now.
- Add the field when a feature sprint wires or rechecks that surface.

---

## 3. Shared UI kit semver

One semver covers **Figma page 3** reusable GUI components and the matching
**Slint** kit pieces (tokens, shared controls under `apps/central-shell/ui/`,
and future extracted kit modules).

| | |
|---|---|
| **Current kit version** | **`0.1.0`** (seeded; no prior kit semver existed) |
| **Changelog** | [`ui-kit-changelog.md`](ui-kit-changelog.md) |
| **Figma** | Page 3 = reusable components; page 2 = Staging; page 1 = Production (see §4) |

### Bump rules

| Bump | When |
|------|------|
| **patch** | Color, type, or spacing only — **no** layout move |
| **minor** | New component or new variant |
| **major** | Rename, removal, or **layout-contract** change; every Production / feature screen that uses the component must be **reviewed on Figma Staging** before Production is updated |

Rules:

- Bump the **kit** version, not Dewey IDs.
- Slint and Figma page 3 stay on the **same** kit semver; do not let them drift.
- A major bump is incomplete until Staging review of dependent screens is done
  (use `kit_components` on Dewey rows when present to find them).

### Per-component changelog

History for parts that churn lives in [`ui-kit-changelog.md`](ui-kit-changelog.md).

Each entry:

1. **Stable component slug** (kebab-case), e.g. `channels-rail-settings-button` —
   **not** a Dewey feature ID.
2. **What changed** (one short note).
3. **Kit version** after the change (`0.1.0`, `0.2.0`, `1.0.0`, …).

Slugs are the join key between Figma page 3 component names, changelog rows,
optional Dewey `kit_components`, and Slint identifiers / file names where practical.

---

## 4. Design-change flow (Figma ↔ kit)

Wireframe file layout (locked preference):

| Page | Role |
|------|------|
| **1 — Production** | Mono wireframe + flows + GUI pages; Dewey-coded feature frames |
| **2 — Dev / Staging** | 1:1 detached copy for experiments; promote by replacing matching Production frames when accepted |
| **3 — Components** | Reusable GUI kit (semver’d with Slint) |

**Flow:**

1. **Experiment** by duplicating the component (or screen) on **page 2 Staging**.
2. When the change is **accepted**:
   - Update the **page 3** component definition.
   - **Bump** the UI kit semver (patch / minor / major per §3).
   - Append a per-component changelog row (slug + note + kit version).
   - Port the accepted look into the matching **Slint** kit / shell pieces in the same bump.
3. **Replace Production (page 1) frames only if layout changed** (layout-contract /
   major, or any accepted layout move). Pure color/type/spacing patch may leave
   Production frames as-is when instances inherit from page 3.
4. Dewey feature status is unchanged by a kit bump alone — still requires
   **passing Rust test + review** to leave the roadmap.

---

## 5. Fleet dashboard (N2 = B)

Upstream Grounded Rules used Node (`pnpm versions:fleet`) for a sibling-repo
version dump. That tool is **not** ported here.

**Locked:** later, add a small **Rust or shell** script that prints crate /
pack / extension versions into [`fleet.md`](fleet.md) (create the file when the
script lands). No Node / pnpm. The script is **not** implemented yet — this
section is the placeholder until then.

When that script lands, it may also print the **current UI kit semver** from
this doc / changelog header; it must **not** invent per-Dewey versions.
