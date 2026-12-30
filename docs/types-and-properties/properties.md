# Central properties

> **Types & Properties** catalog (`docs/types-and-properties/`).

> **Source of truth** for every property Central knows about: which ones are
> locked into the app, which ones ship as editable defaults, and which ones wait
> for an installable pack. Types live in the companion file
> [`types.md`](types.md), which also explains the classes, targets and rules in
> full. When this file and code disagree, this file wins and the code gets an
> issue.

## Classes in short

Two tiers in the app, System and User; see [`types.md`](types.md#classes).

| Class | Meaning |
|---|---|
| **system** | Locked. The user, an agent or a pack can't delete it, rename it or change its format (`ENG.VLT.300.201.COR`). |
| **user (default)** | A User property that ships pre-installed (hidden `is_default` flag). Can be deleted, renamed and edited. |
| **pack** | Installable. Arrives with a marketplace pack and is not needed for the core app; a User property once installed. |

**Target** is Alpha, Later (core, after alpha) or With pack. Every Alpha row is on the roadmap.

**Set by** says who writes the value: *App* values are kept up to date by Central and are read-only to the user; *User* values are edited by people (or by an agent acting for them).

**Format** uses Central's property formats (`PropertyFormat` in `crates/db-core/src/types.rs`): Short text, Long text, Number, Select, Multi-select, Date, Checkbox, URL, Email, Phone, Objects (links to other objects, optionally limited to the types in brackets). A property's format is fixed once it is created.

## Dewey codes

Each property has one immutable code `ENG.VLT.320.<III>.COR` (implementation segment **III**), numbered the same way as types (`310`): the first batch alphabetically from `201`, then the next free number for anything new. Codes are never reused or renumbered.

## Rules for code, agents and issues

1. Before adding or changing a property in code, seeds or a pack manifest, check this file and update the row in the same pull request.
2. A new property gets class `pack` unless the core app cannot work without it. Moving an entry to `system` or `user (default)` needs the owner's review.
3. A pack that needs a property already listed here reuses that row; it does not define a second property with the same meaning.

## Properties

Sorted by name.

| Name | Dewey code | Class | Format | Set by | Applies to | Description | Anytype equivalent | Suggested pack | Target |
|---|---|---|---|---|---|---|---|---|---|
| Account | `ENG.VLT.320.133.COR` | system | Short text | App | Profile | The signed-in identity behind a Profile. Read-only; a Profile with one is a real user, and is the Owner or a Member of the Space. | — | — | Alpha |
| Added date | `ENG.VLT.320.201.COR` | system | Date | App | File types | When the file was added to the vault. | `addedDate` | — | Later |
| Album | `ENG.VLT.320.202.COR` | pack | Short text | User | Audio | The album a track belongs to. | `audioAlbum` | Media files (proposed) | With pack |
| Allowed types | `ENG.VLT.320.203.COR` | system | Objects (Type) | User | Property | For a property that links objects, the types it may point to. | `relationFormatObjectTypes` | — | Alpha |
| Aperture | `ENG.VLT.320.204.COR` | pack | Short text | App | Image | Camera aperture read from the photo. | `aperture` | Media files (proposed) | With pack |
| Approvals | `ENG.VLT.320.297.COR` | pack | Long text (structured, private) | App | Agent run | Each approval card the run raised and the owner's answer (Allowed once, Declined or Stopped). Private: never syncs to share peers. Stored as `approvals` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Artist | `ENG.VLT.320.205.COR` | pack | Short text | User | Audio | Who performed the track. | `artist` | Media files (proposed) | With pack |
| Assignee | `ENG.VLT.320.206.COR` | user (default) | Objects (Space member, Profile) | User | Task | Who is doing the task. | `assignee` | — | Alpha |
| Author | `ENG.VLT.320.207.COR` | pack | Objects (Profile) | User | Book | Who wrote it. | `author` | `pack-media-library` | With pack |
| Backlinks | `ENG.VLT.320.208.COR` | system | Objects | App | Every object | Objects that link to this one. | `backlinks` | — | Alpha |
| Camera | `ENG.VLT.320.209.COR` | pack | Short text | App | Image | Camera model read from the photo. | `camera` | Media files (proposed) | With pack |
| Changed objects | `ENG.VLT.320.296.COR` | pack | Long text (object ids) | App | Agent run | Objects the run created or changed, in order. Stored as `changed_objects` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Collection items | `ENG.VLT.320.210.COR` | system | Objects (ordered) | User | Collection | The objects in a collection, in their saved order. | — (Anytype keeps the list inside the collection) | — | Alpha |
| Company | `ENG.VLT.320.211.COR` | pack | Objects (Organization) | User | Profile | Where the person works. | `company` | Sovereign CRM (`PCK.CRM`) | With pack |
| Cooking time | `ENG.VLT.320.212.COR` | pack | Number | User | Recipe | Minutes the recipe takes. | `time` | Kitchen (proposed) | With pack |
| Cover | `ENG.VLT.320.213.COR` | system | Image or color | User | Every object | A banner image or color behind the header, with a focal position. | `coverId`, `coverType`, `coverX`, `coverY`, `coverScale` | — | Later |
| Created by | `ENG.VLT.320.214.COR` | system | Objects (Space member) | App | Every object | The member who created the object. | `creator` | — | Alpha |
| Created date | `ENG.VLT.320.215.COR` | system | Date | App | Every object | When the object was created. | `createdDate` | — | Alpha |
| Default layout | `ENG.VLT.320.216.COR` | system | Select | User | Type | How new objects of this type open (`ObjectLayout` slug: `basic`, `profile`, `action`, …). | `recommendedLayout` | — | Alpha |
| Default template | `ENG.VLT.320.217.COR` | system | Objects (Template) | User | Type | The template offered first when an object of this type is created. | `defaultTemplateId` | — | Alpha |
| Default value | `ENG.VLT.320.218.COR` | system | Same as the property | User | Property | The value a new object starts with. | `relationDefaultValue` | — | Later |
| Default view | `ENG.VLT.320.219.COR` | system | Select | User | Type | Which view opens when the type's list is opened. | `defaultViewType` | — | Later |
| Description | `ENG.VLT.320.220.COR` | system | Long text | User | Every object | A short summary under the title. | `description` | — | Alpha |
| Done | `ENG.VLT.320.221.COR` | system | Checkbox | User | Task | Whether the task is finished; a done task strikes its title. | `done` | — | Alpha |
| Due date | `ENG.VLT.320.222.COR` | user (default) | Date | User | Task | When the task should be finished. | `dueDate` | — | Alpha |
| Email | `ENG.VLT.320.223.COR` | pack | Email | User | Profile | An email address. | `email` | Sovereign CRM (`PCK.CRM`) | With pack |
| Exposure | `ENG.VLT.320.224.COR` | pack | Short text | App | Image | Exposure time read from the photo. | `exposure` | Media files (proposed) | With pack |
| Favorite | `ENG.VLT.320.225.COR` | system | Checkbox | User | Every object | Adds the object to the Space's favorites. A favorite is not a pin. | `isFavorite` | — | Alpha |
| Featured properties | `ENG.VLT.320.226.COR` | system | Objects (Property) | User | Every object | The properties shown in the header under the title. | `featuredRelations` | — | Alpha |
| File extension | `ENG.VLT.320.227.COR` | system | Short text | App | File, Image | The file's extension, such as pdf or png. | `fileExt` | — | Alpha |
| Focal ratio | `ENG.VLT.320.228.COR` | pack | Number | App | Image | Focal ratio read from the photo. | `focalRatio` | Media files (proposed) | With pack |
| Format | `ENG.VLT.320.229.COR` | system | Select | User, once | Property | The kind of value the property holds. It can't change after the property is created. | `relationFormat` | — | Alpha |
| Full width | `ENG.VLT.320.287.COR` | system | Checkbox | User | Type | Objects of this type use the canvas's whole width instead of the 728px column. Set by the Layout widget (`SHL.RAL.320.204.DSK`); stored as `full_width` (#204; code proposed). | `layoutWidth` | — | Alpha |
| Genre | `ENG.VLT.320.230.COR` | pack | Multi-select | User | Book, Movie | Kind of story or subject. | `genre` | `pack-media-library` | With pack |
| Header alignment | `ENG.VLT.320.231.COR` | system | Select | User | Type | Left, centered or right header for objects of this type. Set by the Layout widget (`SHL.RAL.320.202.DSK`); stored as `header_position`. | `layoutAlign` | — | Alpha |
| Height | `ENG.VLT.320.232.COR` | system | Number | App | Image | Height in pixels. | `heightInPixels` | — | Alpha |
| Hidden | `ENG.VLT.320.233.COR` | system | Checkbox | App | Type, Property, Template | Keeps a definition out of everyday lists while it stays installed. | `isHidden` | — | Alpha |
| Icon | `ENG.VLT.320.234.COR` | system | Icon (emoji or image) | User | Every object | The small picture shown beside the name. | `iconEmoji`, `iconImage`, `iconName`, `iconOption` | — | Alpha |
| In bin | `ENG.VLT.320.235.COR` | system | Checkbox | User | Every object | Moves the object to the bin, where it can be restored or purged. | `isArchived` | — | Alpha |
| Ingredients | `ENG.VLT.320.236.COR` | pack | Long text | User | Recipe | What the recipe needs. | `ingredients` | Kitchen (proposed) | With pack |
| Installed from | `ENG.VLT.320.237.COR` | system | Objects (Pack) | App | Type, Property, Template | The marketplace pack that added this definition. | `sourceObject` | — | Later |
| ISO | `ENG.VLT.320.238.COR` | pack | Number | App | Image | ISO speed read from the photo. | `cameraIso` | Media files (proposed) | With pack |
| Key | `ENG.VLT.320.239.COR` | system | Short text | App | Type, Property | A stable internal name that survives renames. | `uniqueKey`, `relationKey` | — | Alpha |
| Kind | `ENG.VLT.320.115.COR` | system | Select | User | Profile | Human or Bot. A Profile with none set counts as Human. | — | — | Alpha |
| Last modified by | `ENG.VLT.320.240.COR` | system | Objects (Space member) | App | Every object | The member who made the latest change. | `lastModifiedBy` | — | Alpha |
| Last modified date | `ENG.VLT.320.241.COR` | system | Date | App | Every object | When the latest change was made. | `lastModifiedDate` | — | Alpha |
| Last opened date | `ENG.VLT.320.242.COR` | system | Date | App | Every object | When the object was last opened on this account's devices. | `lastOpenedDate` | — | Alpha |
| Last used date | `ENG.VLT.320.243.COR` | system | Date | App | Type | When the type was last picked, so pickers can list recent types first. | `lastUsedDate` | — | Later |
| Layout | `ENG.VLT.320.244.COR` | system | Select | User | Every object | How this object opens (`ObjectLayout`; same slugs as the type default). | `layout` | — | Alpha |
| Library | `ENG.VLT.320.286.COR` | user (default) | Select | User | Note | The note's library code in a Zettelkasten, such as 100.1; sorting by it keeps related notes together. Shown in a note's header (#198). | — | — | Alpha |
| Linked projects | `ENG.VLT.320.245.COR` | user (default) | Objects (Project) | User | Task, Note | The projects this task or note belongs to. | `linkedProjects` | — | Alpha |
| Links | `ENG.VLT.320.246.COR` | system | Objects | App | Every object | Objects this one links to from its body or properties. | `links` | — | Alpha |
| Lyrics | `ENG.VLT.320.247.COR` | pack | Long text | User | Audio | Words of the track. | `audioLyrics` | Media files (proposed) | With pack |
| Maximum values | `ENG.VLT.320.248.COR` | system | Number | User | Property | How many values the property may hold; blank means no limit. | `relationMaxCount` | — | Alpha |
| Member identity | `ENG.VLT.320.249.COR` | system | Short text | App | Space member | The member's public key, so two people who share a name stay distinct. | `identity` | — | Alpha |
| Mentions | `ENG.VLT.320.250.COR` | system | Objects | App | Every object | Objects and members mentioned inside the text. | `mentions` | — | Later |
| MIME type | `ENG.VLT.320.251.COR` | system | Short text | App | File, Image | The file's media type. | `fileMimeType` | — | Alpha |
| Mood | `ENG.VLT.320.252.COR` | pack | Select | User | Journal entry | How the day felt. | `mood` | Second-Brain Journal (`PCK.JRN`) | With pack |
| Music genre | `ENG.VLT.320.253.COR` | pack | Short text | User | Audio | Genre of the track. | `audioGenre` | Media files (proposed) | With pack |
| Name | `ENG.VLT.320.254.COR` | system | Short text | User | Every object | The object's title. | `name` | — | Alpha |
| Option color | `ENG.VLT.320.255.COR` | system | Select | User | Property option | The color of the option's pill. | `relationOptionColor` | — | Alpha |
| Origin | `ENG.VLT.320.256.COR` | system | Select | App | Every object | How the object came in: created, imported, pasted or clipped. | `origin` | — | Later |
| Participant | `ENG.VLT.320.134.COR` | system | Objects (Profile) | User | Every object | Who takes part, pointing at Profiles. Replaces the Participant type. | — | — | Alpha |
| Permissions | `ENG.VLT.320.257.COR` | system | Select | User | Space member | What the member may do in the Space; Central backs it with a UCAN grant. | `participantPermissions` | — | Later |
| Phone | `ENG.VLT.320.258.COR` | pack | Phone | User | Profile | A phone number. | `phone` | Sovereign CRM (`PCK.CRM`) | With pack |
| Plural name | `ENG.VLT.320.259.COR` | system | Short text | User | Type | The name used for lists, such as Tasks. | `pluralName` | — | Alpha |
| Priority | `ENG.VLT.320.260.COR` | user (default) | Select | User | Task | How urgent the task is; ships with High, Medium and Low. | `priority` | — | Alpha |
| Progress | `ENG.VLT.320.261.COR` | pack | Number | User | Goal | How far along the goal is, as a percent. | `progress` | Goals & planning (proposed) | With pack |
| Properties view | `ENG.VLT.320.288.COR` | system | Select | User | Type | How the header's featured properties are drawn: Line (one row, dot-separated) or List (one per line). Older `collapsible` and `hidden` values read as Line. Set by the Layout widget (`SHL.RAL.320.203.DSK`); stored as `properties_view` (#204; code proposed). | — (Anytype has no stored key for this) | — | Alpha |
| Provider grantee | `ENG.VLT.320.292.COR` | pack | Short text | App | Agent run | The provider's grantee on Privacy & sharing; Undo works only while it is on. Stored as `provider_grantee` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Query source | `ENG.VLT.320.262.COR` | system | Objects (Type, Property) | User | Query | The types and property rules the query watches. | `setOf` | — | Alpha |
| Released year | `ENG.VLT.320.263.COR` | pack | Number | User | Audio | Year the track came out. | `releasedYear` | Media files (proposed) | With pack |
| Routing preference | `ENG.VLT.320.264.COR` | pack | Select | User | Agent | Whether the agent uses a local model, a remote one, or picks per task. | — | AI plugin (`plugins/ai`) | With pack |
| Rule agent | `ENG.VLT.321.202.COR` | pack | Short text (object id) | User | Rule | The Agent a rule is for; empty means every agent in the Space. Stored as `rule_agent` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Task agent | `ENG.VLT.321.203.COR` | pack | Short text (object id) | App | Task | The Agent that should run this task when delegated from the Hub. Stored as `task_agent` (#143; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Task conversation | `ENG.VLT.321.204.COR` | pack | Short text (object id) | App | Task | The Conversation the delegated task came from. Stored as `task_conversation` (#143; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Task agent run | `ENG.VLT.321.205.COR` | pack | Short text (object id) | App | Task | The Agent run that completed this delegated task. Stored as `task_agent_run` (#143; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Rule text | `ENG.VLT.321.201.COR` | pack | Long text | User | Rule | The instruction agents follow; the title stands in when it is empty. Stored as `rule_text` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Schedule agent | `ENG.VLT.320.300.COR` | pack | Short text (object id) | User | Schedule, Trigger | Agent that runs. Stored as `schedule_agent` (#145). | — | AI plugin (`plugins/ai`) | With pack |
| Schedule prompt | `ENG.VLT.320.301.COR` | pack | Long text | User | Schedule, Trigger | Prompt for each run. Stored as `schedule_prompt` (#145). | — | AI plugin (`plugins/ai`) | With pack |
| Schedule repeat | `ENG.VLT.320.302.COR` | pack | Short text | User | Schedule | Cadence (`daily 08:00`, `weekdays 08:00`, `every 2h`). Stored as `schedule_repeat` (#145). | — | AI plugin (`plugins/ai`) | With pack |
| Run on device | `ENG.VLT.320.303.COR` | pack | Select | User | Schedule, Trigger | Device object id that runs the work. Stored as `schedule_run_on_device` (#145). | — | AI plugin (`plugins/ai`) | With pack |
| Next run | `ENG.VLT.320.304.COR` | pack | Date | App | Schedule | Next run time (app-set). Stored as `schedule_next_run` (#145). | — | AI plugin (`plugins/ai`) | With pack |
| Last run | `ENG.VLT.320.305.COR` | pack | Objects (Agent run) | App | Schedule, Trigger | Most recent Agent run. Stored as `schedule_last_run` (#145). | — | AI plugin (`plugins/ai`) | With pack |
| Schedule enabled | `ENG.VLT.320.306.COR` | pack | Checkbox | User | Schedule, Trigger | Pauses the schedule or trigger when off. Stored as `schedule_enabled` (#145). | — | AI plugin (`plugins/ai`) | With pack |
| Trigger when | `ENG.VLT.320.307.COR` | pack | Select | User | Trigger | Event kind: object created, property changed, or status changed. Stored as `trigger_when` (#145). | — | AI plugin (`plugins/ai`) | With pack |
| Watch type | `ENG.VLT.320.308.COR` | pack | Short text | User | Trigger | Type key to watch. Stored as `trigger_watch_type` (#145). | — | AI plugin (`plugins/ai`) | With pack |
| Watch Space | `ENG.VLT.320.309.COR` | pack | Short text | User | Trigger | Space id to watch. Stored as `trigger_watch_space` (#145). | — | AI plugin (`plugins/ai`) | With pack |
| Run agent | `ENG.VLT.320.290.COR` | pack | Short text (object id) | App | Agent run | The Agent that ran. Stored as `run_agent` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Run conversation | `ENG.VLT.320.299.COR` | pack | Short text (object id) | App | Agent run | The conversation the run belongs to. Stored as `run_conversation` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Run model | `ENG.VLT.320.293.COR` | pack | Short text | App | Agent run | The model used. Stored as `run_model` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Run provider | `ENG.VLT.320.291.COR` | pack | Short text (object id) | App | Agent run | The provider connector used. Stored as `run_provider` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Run status | `ENG.VLT.320.294.COR` | pack | Select | App | Agent run | Running, Waiting, Done, Declined, Stopped, Failed or Undone. Stored as `run_status` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Shared with | `ENG.VLT.320.289.COR` | system | Structured (app only) | App | Every object | Who can reach this object (people, Spaces, AI, plugins, public pages), how, and whether they see private properties. Computed from the access ledger, never stored, and shown only to the owner. | — (Anytype keeps sharing in space invites) | — | Alpha |
| Size | `ENG.VLT.320.265.COR` | system | Number | App | File, Image | File size in bytes. | `sizeInBytes` | — | Alpha |
| Snippet | `ENG.VLT.320.266.COR` | system | Long text | App | Every object | A short preview of the body; it stands in for the title on a note without one. | `snippet` | — | Alpha |
| Source | `ENG.VLT.320.267.COR` | user (default) | URL | User | Bookmark | The web address a bookmark points to. | `source` | — | Later |
| Space | `ENG.VLT.320.268.COR` | system | Objects (Space) | App | Every object | The Space the object lives in. | `spaceId` | — | Alpha |
| Starred | `ENG.VLT.320.269.COR` | pack | Checkbox | User | Book | Marks a favorite read. | `starred` | `pack-media-library` | With pack |
| Status | `ENG.VLT.320.270.COR` | user (default) | Select | User | Task | The task's stage, used for board columns; ships with Backlog, Design, To do, In progress and Done. Backlog is a rough draft, not a second To do. Ticking Done sets Status to Done; setting Status to Done ticks Done. | `status` | — | Alpha |
| Sync status | `ENG.VLT.320.271.COR` | system | Select | App | Every object | Whether the object is synced, syncing or failed, and when it last synced. | `syncStatus`, `syncDate`, `syncError` | — | Later |
| System prompt | `ENG.VLT.320.272.COR` | pack | Long text | User | Agent | The agent's standing instructions. | — | AI plugin (`plugins/ai`) | With pack |
| Tag | `ENG.VLT.320.273.COR` | user (default) | Multi-select | User | Note, Task, Project | Free labels for grouping and filtering. | `tag` | — | Alpha |
| Target type | `ENG.VLT.320.274.COR` | system | Objects (Type) | User | Template | The type a template makes. | `targetObjectType` | — | Alpha |
| Tasks | `ENG.VLT.320.275.COR` | user (default) | Objects (Task) | User | Project | The tasks that belong to the project. | `tasks` | — | Alpha |
| Temperature | `ENG.VLT.320.276.COR` | pack | Number | User | Agent | How varied the agent's answers are. | — | AI plugin (`plugins/ai`) | With pack |
| Template version | `ENG.VLT.320.277.COR` | system | Number | App | Template, objects made from one | Which version of a template an object came from. | `revision` | — | Later |
| Tokens used | `ENG.VLT.320.298.COR` | pack | Number | App | Agent run | Tokens the run used. Stored as `tokens_used` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Tool calls | `ENG.VLT.320.295.COR` | pack | Long text (structured, private) | App | Agent run | Each tool call with its effect class, target, arguments with credentials removed, decision and the changes Undo needs. Private: never syncs to share peers. Stored as `tool_calls` (#141; code proposed). | — | AI plugin (`plugins/ai`) | With pack |
| Track number | `ENG.VLT.320.278.COR` | pack | Number | User | Audio | Position on the album. | `audioAlbumTrackNumber` | Media files (proposed) | With pack |
| Type | `ENG.VLT.320.279.COR` | system | Objects (Type) | User | Every object | The object's one type. | `type` | — | Alpha |
| Type properties | `ENG.VLT.320.280.COR` | system | Objects (Property) | User | Type | The properties every object of the type gets, each placed in Header (featured), Properties panel (sidebar), files or hidden. | `recommendedRelations`, `recommendedFeaturedRelations`, `recommendedHiddenRelations`, `recommendedFileRelations` | — | Alpha |
| Up | `ENG.VLT.320.284.COR` | user (default) | Objects (one) | User | Note | The note or map one level up in a Zettelkasten. Stored as `parent`, the same key #196 uses for dependents; shown as **Up** in a note's header (#198). | — | — | Alpha |
| URL | `ENG.VLT.320.281.COR` | user (default) | URL | User | Any type that adds it | A web address. | `url` | — | Later |
| View definition | `ENG.VLT.320.282.COR` | system | Structured (app only) | User, through view controls | View | The view's layout, filters, sorts, columns and grouping, kept together. | — (Anytype keeps it inside the query or collection) | — | Alpha |
| Width | `ENG.VLT.320.283.COR` | system | Number | App | Image | Width in pixels. | `widthInPixels` | — | Alpha |
| Across | `ENG.VLT.320.285.COR` | user (default) | Objects | User | Note | Related notes across the Zettelkasten, outside the Up line. Stored as `across`; shown in a note's header (#198). | — | — | Alpha |

## Counts

| Class | Alpha | Later | With pack | Total |
|---|---|---|---|---|
| system | 38 | 13 | — | 51 |
| user (default) | 10 | 2 | — | 12 |
| pack | — | — | 39 | 39 |
| **Total** | **48** | **15** | **39** | **102** |

## Notes

- **What links notes and tasks.** *Links* and *Backlinks* connect any two objects through their body or properties. *Linked projects* files a task or note under a project, and *Tasks* lists a project's tasks. *Assignee*, *Due date*, *Priority*, *Status* and *Done* carry the task itself.
- **Every object** carries Name, Description, Icon, Type, Space, Layout, Featured properties, Snippet, Created date, Created by, Last modified date, Last modified by, Last opened date, Favorite, In bin, Links and Backlinks. This matches the set Anytype adds to every object, minus internal bookkeeping that Central keeps outside properties (object id, restriction flags, sync errors).
- **Up, Across and Library (#198).** A note shows them in its header after the type. New spaces get them as default User properties (`parent`, `across`, `library`); existing vaults get them on open, and vaults that used the early `up` / `x` keys migrate to `parent` / `across`. Up reuses the `parent` property #196 uses for dependents. Dewey codes `ENG.VLT.320.284`–`286` remain proposed in `docs/taxonomy/dewey-proposed.md`.
- **Tag is a User property, not System.** Anytype ships Tag on most types but doesn't lock it. The seed now installs it as a User property with the default flag (`ENG.VLT.300.201.COR`).
- **Format is fixed once created.** Every property's format — System or User — is fixed at creation time and cannot be changed later (`ENG.VLT.230.202.COR`, #195).
- **Hidden System plumbing rows.** Seventeen internal System properties (*Allowed types*, *Collection items*, *Default layout*, *Featured properties*, *Format*, *Hidden*, *Key*, *Maximum values*, *Member identity*, *Option color*, *Plural name*, *Query source*, *Snippet*, *Space*, *Target type*, *Type properties*, *View definition*) are seeded as locked property objects with `hidden = true` so they stay out of everyday property pickers and Space settings lists while still participating in locks and schema checks.
- **Merged properties.** Where Anytype splits one idea across several keys (icon, cover, the four recommended-property lists, sync status), Central keeps one property and lists every Anytype key it covers.
- **Left out on purpose.** Anytype's space-invite, sharing-limit, chat-internal, import-tracking and file-indexing keys are not listed. Central handles those through UCAN grants, the sync engine or the CAS store, not as object properties. The one exception is *Shared with*: a computed System property that reads the access ledger (`ARCHITECTURE.md`, Access ledger) so the owner can see on any object who can reach it. It is never stored in the object and a write to it is refused.

## Sources

Anytype equivalents were read on 2026-12-03 from the public `anyproto/anytype-heart` bundle definitions (`pkg/lib/bundle/relations.json`, `internalRelations`, `systemRelations`). Only property keys are cited; names and descriptions above are Central's own wording. Anytype's own keys still say "relation"; Central calls the same thing a property everywhere, so those keys appear only in the Anytype equivalent column.
