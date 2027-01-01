# Versioning (Central)

> Adapted from upstream grounded-rules versioning constitution, then extended for
> Dewey immutability and the shared Slint / Figma UI kit.
> Related: [`ui-kit-changelog.md`](ui-kit-changelog.md) · [`../taxonomy/dewey.md`](../taxonomy/dewey.md).

Central uses **four orthogonal tracks**. Do not mix them.

| Track | What it versions | Format |
|-------|------------------|--------|
| **Release / batch** | Implementation sessions, `/NF` work; every quick test build | `vYY.MM.DD` / `vYY.MM.DDbX` |
| **App version** | The version the app itself reports (status bar, Settings, `central --version`) | SemVer `MAJOR.MINOR.PATCH` (§1b) |
| **UI kit** | Team Library GUI components ↔ Slint kit parts | Semver (`MAJOR.MINOR.PATCH`) |
| **Dewey feature ID** | Product address only — **not versioned** | Immutable `LLL.MMM.CCC.III.PPP[-NNN]` |

## 0. The two numbers on every build

Powerline's decision (2026-12-03): every Central build carries two numbers, and
each has one job.

| Number | Scheme | Where it appears | Example |
|--------|--------|------------------|---------|
| **Build / release name** | Date stamp `vYY.MM.DD` / `vYY.MM.DDbN` (§1) | Staging/dev GitHub Release tag, release file names, pacman `pkgver` | `v26.12.03b3` |
| **App version** | SemVer `MAJOR.MINOR.PATCH` (§1b) | Inside the app: status bar, Settings › Updates, `central --version`; Cargo workspace `version` | `0.0.2` |
| **Production release tag** | SemVer `vMAJOR.MINOR.PATCH` + build metadata | **Production only** GitHub Release tag; must record which batch was promoted | `v1.0.0+build.v26.12.08b2` |

How they relate:

- The date stamp says **which build** it is and when it was made. A new one is
  cut for every build (new day → `b1`, each batch → next `bN`).
- The app version says **which version of the app** it is. It changes only when
  Powerline decides the app has moved on (a bump in `Cargo.toml`), so many
  builds in a row can carry the same app version. **`0.x` in `Cargo.toml` is not
  a GitHub release tag** for staging or dev — do not pass `v0.1.0` to
  `scripts/release.sh` on those channels.
- **Staging and dev** (`RELEASE_CHANNEL` / `--channel staging|dev`, default
  `staging`): GitHub Releases are tagged and titled with the **date/build stamp
  only** (`vYY.MM.DD` / `vYY.MM.DDbX`). Notes name the app version they carry,
  for example "Staging release v26.12.03b3 · app version 0.0.2".
- **Production** (`--channel production`): the **SemVer tag is canonical** on
  GitHub (for example `v1.0.0`). Every production cut must also record the
  **build stamp it came from** (`--build-stamp` / `RELEASE_BUILD_STAMP`, e.g.
  `v26.12.08b2`). `scripts/release.sh` embeds that in SemVer **build metadata**
  (`v1.0.0+build.v26.12.08b2`) and in release notes so production is traceable
  back to the tested staging/dev batch.

---

## 1. Release / batch stamps

**Channels:** `scripts/release.sh` and the *Central release (draft)* workflow use
`RELEASE_CHANNEL` or `--channel` with default **`staging`**. Only **`production`**
may use SemVer git tags; **`staging`** and **`dev`** require date/build stamps below.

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

Staging and dev builds (and their GitHub Releases) use the release/batch stamp
(`vYY.MM.DD` / `vYY.MM.DDbX`) as the git tag. Production GitHub Releases use
SemVer (§0) with required build-metadata / notes pointing at the promoting batch.
The app version (SemVer, §1b) is what the app shows inside it (§0). The UI kit
semver stays on its own track.

Windows release files:

| Artifact | Name |
| --- | --- |
| Per-user NSIS installer (main download) | `Central-<stamp>-INSTALL-win11-x64.exe` |
| Portable zip (`Central/Central.exe`, `LICENSE`, `README.txt`) | `Central-<stamp>-PORTABLE-win11-x64.zip` |
| Smoke-test executable (no install) | `Central-<stamp>-SMOKE-win11-x64.exe` |

Do not put `-shell` in release filenames.

Linux (Arch / Omarchy) release files:

| Artifact | Name |
| --- | --- |
| Pacman package (`central-desktop`) | `Central-<stamp>-INSTALL-pacman.pkg.tar.zst` |
| Portable tarball (contains `central`, `central.desktop`, `icons/central.svg`, `icons/central-256.png`, `LICENSE`) | `Central-<stamp>-PORTABLE-tarball.tar.gz` |
| Smoke-test binary (no install) | `Central-<stamp>-SMOKE-binary` |

Debian / Ubuntu release files (binary built on **ubuntu:22.04** for glibc 2.35 compatibility):

| Artifact | Name |
| --- | --- |
| `.deb` package (`central-desktop`) | `central-<stamp>-amd64.deb` |

The Arch Linux / Omarchy packages live under [`packaging/arch/`](../../packaging/arch/) (`central-desktop`, `central-desktop-bin`, `central-desktop-git`). Decision D9: pacman package `central-desktop`, binary and Wayland app id `central`. Inside a pacman build the version is `epoch:YY.MM.DDbX-1` with **`epoch=1`**
(see §1b). A promoted production release copies the tested batch's pacman package
byte-for-byte, so it keeps its batch `pkgver` (`1:YY.MM.DDbX-1`) rather than
rebuilding with SemVer `pkgver` (under one epoch, `1:0.1.0` would sort below
every dated batch and pacman would treat it as a downgrade).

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

1. Pick a smoke-tested batch (for example `v26.12.11b1`) built after bumping the workspace version to the target SemVer.
2. Promote it without rebuilding:
   `scripts/release.sh promote v0.1.0 --build-stamp v26.12.11b1`.
   The script downloads the batch files, verifies `SHA256SUMS` and the smoke binary's `--version`, copies every file byte-for-byte under `Central-v0.1.0-...`, and creates a non-prerelease draft tagged `v0.1.0+build.v26.12.11b1` with the traceability note.
3. Bump the workspace `version` to the next planned app version after publishing.

The **production** git tag is SemVer; the **build stamp** in metadata and notes
ties it to the staging/dev batch that was tested. The app version is what people
see inside the app (§1b).

### Not wired yet (follow-ups)

- Release notes can still grow richer marketing copy; identity fields are wired.
- `central --version`, the status bar, and the update notice read the **batch stamp**
  (`CENTRAL_RELEASE_STAMP` set by `scripts/release.sh` at compile time) plus app
  SemVer (`docs/versioning/versioning.md` §0). Update ordering uses
  `db_core::release_stamp::release_is_newer` (batch stamps + SemVer pre-releases).
- Arch/Omarchy packages set **`epoch=1`** in `packaging/arch/*/` PKGBUILDs and in
  `scripts/release.sh` when building the release pacman package. Without an epoch,
  pacman ranks batch `pkgver` strings like `26.12.02b3` above app SemVer `0.1.0`;
  `1:0.0.2-1` must sort above `0:26.12.02b3-1` when production moves to SemVer
  `pkgver` under the production tagging policy (§0).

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

One semver covers **Team Library** reusable GUI components and the matching
**Slint** kit pieces (tokens, shared controls under `apps/central-shell/ui/`,
and future extracted kit modules).

| | |
|---|---|
| **Current kit version** | **`0.1.0`** (seeded; no prior kit semver existed) |
| **Changelog** | [`ui-kit-changelog.md`](ui-kit-changelog.md) |
| **Figma** | Components in **Central — Team Library**; screens in **Screens & Workflows** `--- Screens` (see §4) |

### Bump rules

| Bump | When |
|------|------|
| **patch** | Color, type, or spacing only — **no** layout move |
| **minor** | New component or new variant |
| **major** | Rename, removal, or **layout-contract** change; every **`--- Screens`** frame that uses the component must be **reviewed in Figma** before release |

Rules:

- Bump the **kit** version, not Dewey IDs.
- Slint and the Team Library kit stay on the **same** kit semver; do not let them drift.
- A major bump is incomplete until dependent **`--- Screens`** frames are reviewed
  (use `kit_components` on Dewey rows when present to find them).

### Per-component changelog

History for parts that churn lives in [`ui-kit-changelog.md`](ui-kit-changelog.md).

Each entry:

1. **Stable component slug** (kebab-case), e.g. `channels-rail-settings-button` —
   **not** a Dewey feature ID.
2. **What changed** (one short note).
3. **Kit version** after the change (`0.1.0`, `0.2.0`, `1.0.0`, …).

Slugs are the join key between Team Library component names, changelog rows,
optional Dewey `kit_components`, and Slint identifiers / file names where practical.

---

## 4. Design-change flow (Figma ↔ kit)

**Screens & Workflows** file layout (restructured 2026-12-26, file `6VXAVTK9pJc1hTw0nyKvhu`):

| Page | Node | Role |
|------|------|------|
| **`--- Screens`** | `154:45763` | **Canonical** active screen & wireframe builds (Dewey-coded frames) |
| `1 ∙ Vault Entry` | `154:45767` | Vault login, setup, settings vault surfaces |
| `2 ∙ Home Page` | `264:41266` | Home, dashboards, inbox |
| `3 ∙ Object & Block Editor` | `1100:15042` | Object editor, blocks, rail |
| `4 ∙ Views` | `1112:15041` | Query / view sets |
| **`--- Apps`** | `234:17620` | In-app product surfaces (e.g. Agent Hub) |
| `Agent Hub` | `234:17237` | Agent Hub screens (`AGT.*`) |
| **`--- Powerline's World`** | `167:17237` | Owner reference section |
| **`References`** | `154:27755` | **Archive only** (formerly `3 · Development`; 27 merged Production frames) — do not build new screens |
| *Deleted* **`2 · Staging`** | `1:2` | Gone from file |
| *Deleted* **`1 · Production`** / Archive · 1 · Production (merged) | `55:9349` | Gone from file |
| *Deleted* **`· Dev`** | `158:17242` | Gone from file |

Reusable GUI kit pieces live in **Central — Team Library** (semver’d with Slint per §3).

**Flow:**

1. **Change kit atoms** in the **Team Library** (duplicate or branch a variant in Figma if needed).
2. When the change is **accepted**:
   - Update the Team Library component definition.
   - **Bump** the UI kit semver (patch / minor / major per §3).
   - Append a per-component changelog row (slug + note + kit version).
   - Port the accepted look into the matching **Slint** kit / shell pieces in the same bump.
3. **Touch `--- Screens` frames only if layout changed** (layout-contract /
   major, or any accepted layout move). Pure color/type/spacing patch may leave
   screen frames as-is when instances inherit from the library.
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
