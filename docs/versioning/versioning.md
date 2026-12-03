# Versioning (Central)

> Adapted from upstream grounded-rules versioning constitution, then extended for
> Dewey immutability and the shared Slint / Figma UI kit.
> Related: [`ui-kit-changelog.md`](ui-kit-changelog.md) · [`../taxonomy/dewey-draft.md`](../taxonomy/dewey-draft.md).

Central uses **three orthogonal tracks**. Do not mix them.

| Track | What it versions | Format |
|-------|------------------|--------|
| **Release / batch** | Implementation sessions, `/NF` work | `vYY.MM.DD` / `vYY.MM.DDbX` |
| **UI kit** | Shared Figma page 3 components ↔ Slint kit parts | Semver (`MAJOR.MINOR.PATCH`) |
| **Dewey feature ID** | Product address only — **not versioned** | Immutable `LLL.MMM.SSS.FFF.PPP[-III]` |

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

App binaries and release labels use the release/batch stamp (`vYY.MM.DD` / `vYY.MM.DDbX`). The UI kit semver stays on its own track.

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
  - m3-filled-button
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
