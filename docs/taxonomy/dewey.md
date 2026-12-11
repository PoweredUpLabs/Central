# Dewey address system (Central-adapted)

> **SUPERSEDED for new work by the Dewey index** — see [`dewey-index.md`](dewey-index.md)
> and `v4-*.yaml` in this folder (`LLL.MMM.SSS.FFF.PPP`). This file remains as
> historical 2-letter law until v4 is approved and Features/Roadmap are rewritten.
>
> Adapted from upstream grounded-rules Dewey constitution and `codes/*.yaml`.
> Segment grammar is preserved. APP rows are remapped to Central’s Spaces /
> packs / crates where the fit is clear.

## Address form

```
APP.PP.AA.SSS.FFF[-III]
N-####                   New feature (per-repo counter)
B-####                   Bug group (per-repo counter)
vYY.MM.DD                Release (date-based)
vYY.MM.DDbX              Batch within that day
```

| Segment | Table | Notes |
|---------|-------|-------|
| **APP** | [`app-registry.yaml`](app-registry.yaml) | Owning product / pack / ecosystem surface |
| **PP** | [`platform-codes.yaml`](platform-codes.yaml) | Where it runs (`DT` desktop Slint, `LX` Linux, `WB` Wasm shell later, `CX` CI, `MC` MCP) |
| **AA** | [`area-codes.yaml`](area-codes.yaml) | Feature area (`UI`, `EN`, `SY`, `AG`, `NF`, …) |
| **SSS** | Per-area section in feature registry | Three digits; seed `001` |
| **FFF** | Feature id | Three digits; seed `001` |
| **III** | Optional incident suffix | `-001`, `-002`, … |

Bootstrap example for docs/governance work in this repo: `CT.CX.DV.001.001`.

Addresses written under Grounded Rules before 2026-10-01 may use the older
six-part form `APP.PP.PR.AA.SSS.FFF`. Those strings stay valid as historical
references; **new Central work uses the five-part form**.

## Cross-repo references

- Prefer current codes from [`app-registry.yaml`](app-registry.yaml).
- Alias codes from Grounded Rules (`ST`, `LO`, `OD`, `MB`, `BB`, `GV`, …) remain
  valid when citing older upstream records; they are **not** folders to create
  in this Cargo workspace.

## Catalog

Machine-oriented pack / surface list: [`catalog.manifest.yaml`](catalog.manifest.yaml).
Mount gating uses Space / visibility concepts from `docs/ARCHITECTURE.md`
(`Private`, `SharedSpace`, `Public`) rather than inventing a third audience label.
