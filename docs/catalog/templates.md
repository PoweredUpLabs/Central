# Central catalog: starter templates

Default **starter templates** ship in core (`crates/db-core/src/starter_templates.rs`, CNTRL-F-272 / #584). When you create a Space you can pick one; it seeds stable pages (fixed keys per Space) without duplicating pages you already edited or deleted.

Dewey: templates are **Template** objects (`ENG.VLT.310.114.COR`); starter packs below are documentation groupings, not separate type codes.

## Blank

No pages. The Space stays empty.

## Projects (2 pages)

| Page key | Title | Object type | Purpose |
|---|---|---|---|
| `projects-home` | Projects | Note | Home note with a link to the sample project and short “how to run a project” bullets. |
| `projects-first` | My first project | Project | Goal, next-step todos, and a notes area. |

**Home blocks (summary):** intro sentence; link to *My first project*; heading *Running a project* with three checklist-style bullets (goal, small steps, weekly review).

**First project blocks (summary):** headings *Goal*, *Next steps* (three todos: write goal, list steps, choose due date), *Notes*.

## Wiki (3 pages)

| Page key | Title | Object type | Purpose |
|---|---|---|---|
| `wiki-home` | Wiki home | Note | Index with links to the writing guide and glossary. |
| `wiki-writing` | How to write a page | Note | Five bullets on one-topic pages, searchable titles, answer-first structure, linking, and maintenance. |
| `wiki-glossary` | Glossary | Note | Prompt to define terms newcomers may not know. |

## Journal (3 pages)

| Page key | Title | Object type | Purpose |
|---|---|---|---|
| `journal-home` | Journal | Note | Intro plus links to daily and weekly layouts. |
| `journal-daily` | Daily log | Note | Headings *Intention*, *Log*, *Grateful* (matches journal pack daily layout). |
| `journal-weekly` | Weekly review | Note | Headings *Wins*, *Stuck*, *Next* with a todo to pick next week’s focus. |

## Behavior

- Page ids are deterministic from the Space id and page key, so re-applying a template does not fork duplicate pages.
- A second apply keeps user edits (including renamed titles) and skips pages the user purged.
- Internal links between pages use the page keys above (`Link("projects-first")`, etc.).

## Related docs

- Types: [`types.md`](types.md) — includes **Template** (`ENG.VLT.310.114.COR`).
- Properties: [`properties.md`](properties.md).
- Implementation tests: `crates/db-core/tests/cntrl_f_272_starter_templates.rs`.

## Notes

- UI to choose a template on Space creation is not wired yet; the vault API and tests exist.
- **Journal** daily/weekly headings mirror the journal pack’s installed surfaces; `db-core` keeps the strings locally to avoid a pack dependency.