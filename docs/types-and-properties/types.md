# Central object types

> **Types & Properties** catalog (`docs/types-and-properties/`).

> **Source of truth** for every object type Central knows about: which ones are
> locked into the app, which ones ship as editable defaults, and which ones wait
> for an installable pack. Properties live in the companion file
> [`properties.md`](properties.md). Code, docs, issues and agents follow these
> two files; when they disagree with code, these files win and the code gets an
> issue.

## Layout names

Central uses two layout names in code and docs, and the UI says **Layout** in both places. **`ViewLayout`** is how a view lays out its rows (Grid, List, Gallery, Kanban, Calendar, Graph). **`ObjectLayout`** is how an object opens (Basic, Profile, Task, Bookmark, Set, Collection). Stored type JSON still uses the `layout_type` key; the checkbox layout is stored as the slug `action`.

## Classes

People see **two tiers** only: System and User (owner decision, Dec 10, issue #122). This matches Anytype, where Note and Task ship pre-installed but belong to the user.

| Class | Tier in the app | Meaning | Delete? | Rename / edit? |
|---|---|---|---|---|
| **system** | System | The app depends on it, so it is locked (`ENG.VLT.300.201.COR`). | No | No (only its icon and plural label where noted) |
| **user (default)** | User | Ships pre-installed in a new Space so people can start working. Nothing in the app depends on it. | Yes | Yes |
| **pack** | User, once installed | Installable. Not needed for the core app; arrives with a marketplace pack, either because a tool depends on it or as a quick-add for a use case. | Yes (uninstalling keeps stored values, see `ENG.VLT.230.204`) | Yes |

**Default** is a backend-only flag (`is_default` on the type or property object), never a third tier in the UI. It marks User items that shipped pre-installed. Types and properties people make are User with no default flag.

In code the tier lives in `crates/db-core/src/schema_tier.rs`: `SYSTEM_TYPE_KEYS` and `SYSTEM_PROPERTY_KEYS_LOCKED` list the System keys that exist today, and `reconcile_schema_tiers` keeps every Space in line with them on open and after seeding. The one lock check, `reject_locked_schema_change`, refuses delete, rename and format changes on System items for the user, agents and packs alike.

**Target** says when the entry ships:

- **Alpha**: must exist and work in the alpha release. Every `system` and `user (default)` entry marked Alpha is listed on the roadmap under *Alpha release: built-in types and properties*.
- **Later**: part of the core app but scheduled after alpha. It takes its class (usually `system`) when it ships.
- **With pack**: ships only when the suggested pack is installed. Packs marked *(proposed)* don't exist yet; the others are in [`packs/`](../../packs/) or the Dewey registry.

The core release stays as light as possible: anything a person might not need goes to a pack, not to `user (default)`.

## Dewey codes

Each type has one code, `ENG.VLT.310.<III>.<SFX>`, and it is the same here and in [`docs/catalog/types.md`](../catalog/types.md) (owner decision, 2026-12-29):

- `ENG.VLT` (vault core) owns type definitions; section `310` is the type catalog. Properties use `320` in [`properties.md`](properties.md).
- System types are `1xx`, default types `2xx`, and pack types keep their pack block and suffix.
- A type listed only here keeps its number. A new type takes the next free number in its block; codes are never reused.

UI and engine work on a type keeps its own feature codes (for example `CVS.SCM.210.201.DSK` for creating a custom type); a catalog code names the definition itself, so a broken seed or a wrong lock can be traced to one row.

## Rules for code, agents and issues

1. Before adding or changing a type in code (`crates/db-core/src/types.rs`, `schema/`, seeds, packs), check this file. Add or update the row in the same pull request.
2. A new type gets class `pack` unless the core app cannot work without it. Moving an entry to `system` or `user (default)` needs the owner's review.
3. Never reuse or renumber a Dewey code. A retired entry stays in the table with class and target struck through and a note.
4. Names in this file are Central's names. The *Anytype equivalent* column is a reference to Anytype's bundled definitions so behavior can be compared; it is not a promise to match Anytype.
5. `In code today` names the current Rust symbol. `—` means nothing exists yet. A symbol listed here does **not** mean the entry is done: promotion still follows [`docs/roadmap.md`](../roadmap.md) (passing Rust test plus review).

## Types

Sorted by name.

| Name | Dewey code | Class | Opens as | Description | Anytype equivalent | Suggested pack | Target | In code today |
|---|---|---|---|---|---|---|---|---|
| Agent | `ENG.VLT.310.250.COR` | pack | Profile | An AI helper scoped to one Space, with its own instructions, model choice and tool grants. Registered by the AI plugin when it is on; hidden when the plugin is off. | — | AI plugin (`plugins/ai`) | With pack | `ObjectType::Agent` |
| Agent run | `ENG.VLT.310.242.COR` | pack | Page | One agent turn that wrote, tried an outside call or asked for approval: which agent and provider, the tool calls (private), what changed, the approvals and the tokens used. Undo reverts its writes while the provider is still allowed. Registered by the AI plugin (#141). | — | AI plugin (`plugins/ai`) | With pack | `system/agent_run` (`plugins/ai/src/agent/run.rs`) |
| Audio | `ENG.VLT.310.101.COR` | pack | File | A sound file with a player and track details. Until the pack is installed, audio is kept as a File. | `audio` | Media files (proposed) | With pack | `ObjectType::Audio` |
| Book | `ENG.VLT.310.246.COR` | user (default) | Page | A book to read or already read, with author and status. | `book` | — | Alpha | `ObjectType::Book` |
| Bookmark | `ENG.VLT.310.201.COR` | user (default) | Bookmark | A saved web address that fetches a title, description and preview picture. Locked in Anytype; Central adds it after alpha. | `bookmark` | — | Later | `ObjectType::Bookmark` |
| Collection | `ENG.VLT.310.102.COR` | system | Collection | A hand-picked, ordered list of objects of any type. | `collection` | — | Alpha | `ObjectType::Collection` |
| Organization | `ENG.VLT.310.206.COR` | pack | Page | An organization, client or vendor. Was Company; short form Org. The code enum is `ObjectType::Organization`. | — (Anytype has only a Company property) | Sovereign CRM (`PCK.CRM`) | With pack | `ObjectType::Organization` |
| Connector | `ENG.VLT.310.207.COR` | system | System | A link to an outside service, such as mail or a calendar, installed from the marketplace. Bank connections (finance plugin, #212) keep only the provider, the secret's name, status and sync counts; the bank secret itself is in the OS secret store, never a property. | — | — | Later | `ObjectType::Connector` |
| Conversation | `ENG.VLT.310.208.COR` | system | Chat | The message thread that belongs to a Space. | `chatDerived` | — | Later | — |
| Dashboard | `ENG.VLT.310.103.COR` | system | Dashboard | A Space's home board of Bentos. | `dashboard` | — | Later | — |
| Date | `ENG.VLT.310.104.COR` | system | Date | One calendar day that gathers every object dated that day. Locked in Anytype; Central adds it when days get their own pages. | `date` | — | Later | — |
| Discussion | `ENG.VLT.310.211.COR` | system | Chat | Comments on one object, kept apart from the Space conversation. | `discussion` | — | Later | — |
| Event ticket | `ENG.VLT.310.212.COR` | pack | Page | A ticket for a show or event, checked at the door. | — | `pack-community-events` | With pack | `ObjectType::EventTicket` |
| File | `ENG.VLT.310.105.COR` | system | File | Any stored file. Audio and video fall back to File until their pack is installed. | `file` | — | Alpha | `ObjectType::File` |
| Goal | `ENG.VLT.310.309.DEV` | pack | Task | Something to reach, with a due date and progress. | `goal` | Goals & planning (proposed) | With pack | `ObjectType::Goal` |
| Image | `ENG.VLT.310.106.COR` | system | File | A picture, used for icons, covers and attachments. | `image` | — | Alpha | `ObjectType::Image` |
| Invoice | `ENG.VLT.310.555.FIN` | pack | Page | A bill sent to a client. | — | [`pack-freelance-ops`](../../packs/pack-freelance-ops/type-pack.json) (Packs tab, or with a plugin that needs it) | With pack | `ObjectType::Invoice` |
| Item | `ENG.VLT.310.247.COR` | user (default) | Page | Something to buy or stock, for shopping lists. Also called grocery item, shopping item, pantry item, wishlist item or want. | — | — | Alpha | `ObjectType::Items` |
| Journal entry | `ENG.VLT.310.406.LIF` | pack | Page | A dated personal entry with an optional mood. | `diaryEntry` | Second-Brain Journal (`PCK.JRN`) | With pack | — |
| Movie | `ENG.VLT.310.248.COR` | user (default) | Page | A film to watch or already watched. | `movie` | — | Alpha | `ObjectType::Movie` |
| Note | `ENG.VLT.310.107.COR` | user (default) | Page | The plain base text type and the fallback when no type is picked. Uses the Basic layout (title, description and properties above the body). There is no Page type (#196); stored `page` slugs resolve to Note. | `note` | — | Alpha | `ObjectType::Note` |
| Pack | `ENG.VLT.310.220.COR` | system | System | A record of an installed marketplace bundle and what it added, so it can be updated or removed. | — | — | Later | `ObjectType::Pack` |
| Profile | `ENG.VLT.310.109.COR` | system | Profile | Any actor, Human or Bot (`kind`): the owner's own card, members and everyone you know. Contacts is a saved view of the Human ones with an email or phone. Folds in the old Person type (`ENG.VLT.310.222.COR`, not reused). | `profile`, `contact` | — | Later | `ObjectType::Profile` |
| Project | `ENG.VLT.310.203.COR` | user (default) | Page | A body of work that groups related tasks and notes. | `project` | — | Alpha | `ObjectType::Project` |
| Property | `ENG.VLT.310.110.COR` | system | System | The definition of one property: its name, format and, for links, the types it may point to. | `relation` | — | Alpha | `RegisteredProperty` |
| Property option | `ENG.VLT.310.226.COR` | system | System | One choice in a Select or Multi-select property, with its color. | `relationOption` | — | Alpha | `SelectOptionPill` |
| Query | `ENG.VLT.310.111.COR` | system | Query | A live list of every object that matches chosen types and property rules. | `set` | — | Alpha | `ObjectType::Query` |
| Receipt | `ENG.VLT.310.558.FIN` | pack | Page | Proof of a purchase. | — | [`pack-freelance-ops`](../../packs/pack-freelance-ops/type-pack.json) (Packs tab, or with a plugin that needs it) | With pack | `ObjectType::Receipt` |
| Recipe | `ENG.VLT.310.249.COR` | user (default) | Page | Ingredients and steps for a dish. | `recipe` | — | Alpha | `ObjectType::Recipe` |
| Rule | `ENG.VLT.310.243.COR` | pack | Note | A plain-text instruction for the agents in a Space, or for one agent; added to every session after the agent's prompt, oldest first. Registered by the AI plugin (#141). | — | AI plugin (`plugins/ai`) | With pack | `system/rule` (`plugins/ai/src/agent/rules.rs`) |
| Schedule | `ENG.VLT.310.244.COR` | pack | Page | Runs an agent on a cadence on a chosen device (#145). | — | AI plugin (`plugins/ai`) | With pack | `system/agent_schedule` (`plugins/ai/src/agent/schedule.rs`) |
| Trigger | `ENG.VLT.310.245.COR` | pack | Page | Runs an agent when objects change in a Space (#145). | — | AI plugin (`plugins/ai`) | With pack | `system/agent_trigger` (`plugins/ai/src/agent/schedule.rs`) |
| Share grant | `ENG.VLT.310.230.COR` | system | System | A record of who was given access to what, used to list and revoke shares. | — | — | Later | `ObjectType::ShareGrant` |
| Show log | `ENG.VLT.310.231.COR` | pack | Page | A record of a show or production that was worked. | — | `pack-community-events` | With pack | `ObjectType::ShowLog` |
| Space | `ENG.VLT.310.112.COR` | system | System | A separate workspace with its own objects, members and settings. | `space`, `spaceView` | — | Alpha | `SpaceConfig` |
| Space member | `ENG.VLT.310.233.COR` | system | Profile | A person in a Space. Created by and Last modified by point here. | `participant` | — | Alpha | `SpaceMember` |
| Task | `ENG.VLT.310.113.COR` | user (default) | Task | Something to do, with a done checkbox, status, due date and assignee. | `task` | — | Alpha | `ObjectType::Task` |
| Template | `ENG.VLT.310.114.COR` | system | Page | A starting point for new objects of one type, with preset properties and body. | `template` | — | Alpha | `ObjectType::Template` |
| Time block | `ENG.VLT.310.320.DEV` | pack | Page | A scheduled span of time on the timeline. | — | [`pack-freelance-ops`](../../packs/pack-freelance-ops/type-pack.json) (Packs tab, or with a plugin that needs it) | With pack | `ObjectType::TimeBlock` |
| Transaction | `ENG.VLT.310.561.FIN` | pack | Page | Money in or out of an account. | — | [`pack-freelance-ops`](../../packs/pack-freelance-ops/type-pack.json) (Packs tab, or with a plugin that needs it) | With pack | `ObjectType::Transaction` |
| Type | `ENG.VLT.310.115.COR` | system | System | The definition of a type: its names, icon, default layout and properties. | `objectType` | — | Alpha | `ObjectTypeLayoutConfig` |
| Video | `ENG.VLT.310.116.COR` | pack | File | A video file with playback. Until the pack is installed, video is kept as a File. | `video` | Media files (proposed) | With pack | `ObjectType::Video` |
| View | `ENG.VLT.310.117.COR` | system | System | A saved way to show a query or collection (table, board, timeline and so on) with its filters, sorts and columns. | — (Anytype keeps views inside the query or collection) | — | Alpha | `ObjectType::View` |
| Voting topic | `ENG.VLT.310.241.COR` | pack | Page | A proposal that members vote on. | — | `pack-discourse-voting` | With pack | `ObjectType::VotingTopic` |

## Counts

| Class | Alpha | Later | With pack | Total |
|---|---|---|---|---|
| system | 11 | 8 | — | 19 |
| user (default) | 7 | 1 | — | 8 |
| pack | — | — | 16 | 16 |
| **Total** | **18** | **9** | **16** | **43** |

## Notes

- **Notes and tasks for alpha.** Note, Task and Project ship pre-installed as User types (default flag). They are linked by the properties *Linked projects*, *Tasks*, *Links* and *Backlinks* (see [`properties.md`](properties.md)). Query, Collection and View are System so the alpha query views (table, board, timeline) have something to save.
- **Differences from Anytype.** Anytype locks Bookmark, Date, Chat and Discussion and treats audio and video as built-in file kinds. Central keeps alpha smaller: Bookmark and Date come later, audio and video stay plain Files until the media pack is installed. Anytype has no View, Agent, Connector, Pack or Share grant type; Central needs them for saved views, Central agent, the marketplace and UCAN sharing.
- **Layouts.** User types pick Basic, Profile or Task (`ObjectLayout`; stored as `basic`, `profile` or `action`). System-only Set, Collection and Bookmark show read-only in the Layout widget (`SHL.CRL.320`). The widget also sets header position (left, center, right), properties view (line, or list), full width, and whether Description shows; see `CVS.SCM.210.204.DSK`. Description is shown or hidden by a flag on the type (#198); each object keeps its text.
- **Seed library.** `ENG.VLT.250.203.COR` (`install_central_seed_library`, driven by `crates/db-core/src/catalog.rs`) seeds every Space — including the first-run Personal Vault — with the 13 Alpha type objects listed here (all Alpha rows except `Space`, which is a `SpaceConfig` record). `eng_vlt_250_203` checks this table against `catalog.rs`.
- **Retired codes.** Book (`203`), Movie (`218`) and Recipe (`229`) moved to `246`, `248` and `249` on 2026-12-29, and Item left `403.LIF` for `247`. Those numbers are not reused in this list.
- **Renumbered on 2026-12-29.** 23 types took the catalog's codes, and Agent moved from `201` (now Bookmark) to `250`. The old numbers are in [`docs/taxonomy/CHANGELOG.md`](../taxonomy/CHANGELOG.md).
- **Owner's custom types.** `Efforts`, `Errand`, `Document`, `Expense`, `User` and `MediaFile` in `ObjectType` are the owner's own types or older aliases (`User` maps to Profile or Space member, `MediaFile` to File). Stored `person`, `human` and `contact` slugs resolve to Profile. They are not built-ins and are left out on purpose.

## Sources

Anytype equivalents were read on 2026-12-03 from the public `anyproto/anytype-heart` bundle definitions (`pkg/lib/bundle/types.json`, `internalTypes`, `systemTypes`). Only type keys are cited; names and descriptions above are Central's own wording, and no Anytype icons or brand assets are used.
