# Central catalog: types

Draft from the catalog doc (Dec 13). Dewey: `ENG.VLT.310.<NNN>.<SFX>`, suffix in the platform slot. 1xx System, 2xx Default (COR); packs share a block and suffix with properties. Synonyms share the item's code and feed catalog lookup on create.

Tiers: **System** (locked, app needs it), **Default** (User tier, ships pre-installed, deletable/renamable; backend flag only, not shown in UI), **Packs** (optional installs; a pack is a container, pick or remove single items, except items a plugin needs).

## System (COR)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.102.COR` | Collection | set, folder, board, playlist | hand-picked group of objects. |
| `ENG.VLT.310.103.COR` | Dashboard | home, overview, map, Bento board | an object you arrange with Bentos, views and links to see many things at once. |
| `ENG.VLT.310.104.COR` | Date | day, calendar day, daily note, daily hub | automatic object for one calendar date that shows everything linked to it. |
| `ENG.VLT.310.105.COR` | File | attachment, upload, document file | any stored file. |
| `ENG.VLT.310.106.COR` | Image | photo, picture, pic, screenshot, graphic | image file. |
| `ENG.VLT.310.107.COR` | Note | memo, page, doc, document, write-up, jot, scratch | free-form text object. |
| `ENG.VLT.310.109.COR` | Profile | person, human, contact, user, account, bot, agent, AI | any actor, Kind = Human or Bot. |
| `ENG.VLT.310.110.COR` | Property | field, attribute, column | a named, typed value on objects. |
| `ENG.VLT.310.111.COR` | Query | saved search, smart list, filter | live list of objects matching rules. |
| `ENG.VLT.310.112.COR` | Space | workspace, vault, wiki, channel, hub | top-level container with its own members. |
| `ENG.VLT.310.113.COR` | Task | to-do, todo, action item, chore, errand, housework, ticket, issue, work item, story | something to get done, with status and dates. |
| `ENG.VLT.310.114.COR` | Template | preset, blueprint, starter, boilerplate | reusable starting object for a type. |
| `ENG.VLT.310.115.COR` | Type | object type, kind, class | the kind of an object; sets its layout, properties and templates. |
| `ENG.VLT.310.117.COR` | View | layout view, saved view, perspective, lens | a saved way to show a set of objects, with its own sorts, filters and layout (list, table, kanban, calendar, timeline). |

## Default (COR)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.251.COR` | Audio | sound, recording, voice memo, track file | audio file. |
| `ENG.VLT.310.246.COR` | Book | novel, ebook, audiobook, title | a book. |
| `ENG.VLT.310.201.COR` | Bookmark | link, web clip, URL, favorite, saved page | saved web address with preview. |
| `ENG.VLT.310.247.COR` | Item | grocery item, shopping item, pantry item, wishlist item, want | thing to buy or stock, for shopping lists (your Anytype "Item"). |
| `ENG.VLT.310.248.COR` | Movie | film, feature, flick | a film. |
| `ENG.VLT.310.206.COR` | Organization | company, business, org, client, customer, brand, nonprofit, agency, employer | a group of people acting as one. |
| `ENG.VLT.310.203.COR` | Project | efforts, initiative, program, workstream | group of tasks toward one outcome. |
| `ENG.VLT.310.249.COR` | Recipe | dish, meal, cooking instructions | how to cook something. |
| `ENG.VLT.310.252.COR` | Video | footage, movie file, clip | video file. |

Book, Item, Movie and Recipe became default types on 2026-12-29 and are numbered 246 to 249. Their old codes (`603.MED`, `403.LIF`, `607.MED`, `411.LIF`) are retired and not reused.

Audio (251, was 101) and Video (252, was 116) became default types on 2026-12-30. Participant stopped being a type the same day: it is the `participant` property (`ENG.VLT.320.134.COR`).

## Work, product and engineering (DEV)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.301.DEV` | API key record | credential entry, token entry | record of a key's name and scope (never the secret). |
| `ENG.VLT.310.302.DEV` | Bug | defect, error, glitch, regression | something broken. |
| `ENG.VLT.310.303.DEV` | Component | module, Bento, UI piece, element | reusable product part (Dewey-coded). |
| `ENG.VLT.310.304.DEV` | Decision | ADR, ruling, resolution, call | recorded choice and why. |
| `ENG.VLT.310.305.DEV` | Deliverable | output, artifact, handoff | thing promised to someone. |
| `ENG.VLT.310.306.DEV` | Environment | staging, production, server env | deployment target. |
| `ENG.VLT.310.307.DEV` | Epic | theme, big feature | large body of work split into tasks. |
| `ENG.VLT.310.308.DEV` | Feature request | idea, enhancement, wish, suggestion | proposed change. |
| `ENG.VLT.310.309.DEV` | Goal | aim, target, outcome, ambition, objective, OKR | result you want. |
| `ENG.VLT.310.310.DEV` | Incident | outage, alert, issue, page | something that went wrong live. |
| `ENG.VLT.310.311.DEV` | Key result | KR, metric, measure | number that tracks a Goal. |
| `ENG.VLT.310.312.DEV` | Meeting notes | minutes, recap, agenda | notes from a Meeting. |
| `ENG.VLT.310.313.DEV` | Milestone | checkpoint, phase, release target | dated marker of progress. |
| `ENG.VLT.310.314.DEV` | Pull request | PR, merge request, MR, change request, CR | proposed code change. |
| `ENG.VLT.310.315.DEV` | Release | version, launch, build, ship | shipped version. |
| `ENG.VLT.310.316.DEV` | Repository | repo, codebase, project source | code repository. |
| `ENG.VLT.310.317.DEV` | Risk | concern, blocker, threat, issue risk | something that may go wrong. |
| `ENG.VLT.310.318.DEV` | Runbook | SOP, playbook, procedure, how-to | step-by-step process. |
| `ENG.VLT.310.319.DEV` | Spec | PRD, requirements, design doc, RFC, brief | description of what to build. |
| `ENG.VLT.310.320.DEV` | Time block | timebox, focus block, calendar block, slot | reserved stretch of time (Tempo). |

## Creator, streams and marketing (CRT)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.351.CRT` | Affiliate link | referral link, promo code | tracked partner link. |
| `ENG.VLT.310.352.CRT` | Audience segment | persona, follower group | group of followers. |
| `ENG.VLT.310.353.CRT` | Brand asset | logo, lockup, color swatch, overlay, graphic | reusable brand file. |
| `ENG.VLT.310.354.CRT` | Clip | short, reel, cut | short piece of video. |
| `ENG.VLT.310.355.CRT` | Content idea | topic, pitch, concept, hook | idea for future content. |
| `ENG.VLT.310.356.CRT` | Episode | show episode, installment, part | one release in a series. |
| `ENG.VLT.310.357.CRT` | Merch item | merchandise, swag, product drop | branded item for sale. |
| `ENG.VLT.310.358.CRT` | Newsletter | email blast, digest, mailing | emailed issue to subscribers. |
| `ENG.VLT.310.359.CRT` | Run sheet | run of show, segment list, show flow | timed order of a show. |
| `ENG.VLT.310.360.CRT` | Script | outline, rundown, talking points, screenplay | what will be said. |
| `ENG.VLT.310.361.CRT` | Series | show, TV show, streaming series, season | set of episodes. |
| `ENG.VLT.310.362.CRT` | Shot list | storyboard, camera plan, scene list | planned shots. |
| `ENG.VLT.310.363.CRT` | Social post | tweet, story | post for a social platform. |
| `ENG.VLT.310.364.CRT` | Sponsor | partner, advertiser, brand deal | paying partner. |
| `ENG.VLT.310.365.CRT` | Stream | livestream, broadcast, live show, session | one live broadcast. |
| `ENG.VLT.310.366.CRT` | Thumbnail | cover image, poster frame | preview image for content. |

## Life, home and personal (LIF)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.401.LIF` | Document record | ID record, certificate | note about an important paper (never the ID number). |
| `ENG.VLT.310.402.LIF` | Gift idea | present, gift | gift to give. |
| `ENG.VLT.310.404.LIF` | Habit | streak, ritual | repeated behavior tracked. |
| `ENG.VLT.310.405.LIF` | Household bill | utility, rent, bill | recurring home cost. |
| `ENG.VLT.310.406.LIF` | Journal entry | diary, log, reflection | personal written entry. |
| `ENG.VLT.310.407.LIF` | Meal plan | menu, weekly meals | planned meals. |
| `ENG.VLT.310.408.LIF` | Pet | animal, companion | a pet's record. |
| `ENG.VLT.310.409.LIF` | Place | location, spot, address, POI | a place you care about. |
| `ENG.VLT.310.410.LIF` | Plant | garden plant, houseplant | plant care record. |
| `ENG.VLT.310.412.LIF` | Reservation | booking, ticket, confirmation | reserved spot. |
| `ENG.VLT.310.413.LIF` | Trip | travel, vacation, journey, itinerary | planned travel. |
| `ENG.VLT.310.414.LIF` | Vehicle | car, bike, truck | a vehicle's record. |
| `ENG.VLT.310.415.LIF` | Workout | exercise session, training | exercise record. |

## Community board (CMB)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.451.CMB` | Announcement | notice, bulletin, news, broadcast | post pinned for everyone. |
| `ENG.VLT.310.452.CMB` | Badge | award, achievement, kudos | recognition given to a member. |
| `ENG.VLT.310.453.CMB` | Chat | DM, direct message, messages, channel chat | live messages between Profiles, once chat ships. |
| `ENG.VLT.310.454.CMB` | Comment | reply, response, remark | a reply on an object. |
| `ENG.VLT.310.455.CMB` | Event | gathering, meetup, occasion, happening, session, calendar event, appointment, booking, meeting, sync, standup | something at a time and place. |
| `ENG.VLT.310.456.CMB` | FAQ | Q&A, help article, knowledge base entry | common question and answer. |
| `ENG.VLT.310.457.CMB` | Group | circle, club, crew, cohort, chapter | set of Profiles with shared purpose. |
| `ENG.VLT.310.458.CMB` | Poll | vote, survey, ballot | question with choices to vote on. |
| `ENG.VLT.310.459.CMB` | Post | article, update, entry, status | a message published to a board or feed. |
| `ENG.VLT.310.460.CMB` | Report | flag, moderation case, abuse report | moderation request. |
| `ENG.VLT.310.461.CMB` | Resource | link, guide, download, reference | shared helpful item. |
| `ENG.VLT.310.462.CMB` | RSVP | attendance, registration, ticket, sign-up | someone's reply to an event. |
| `ENG.VLT.310.463.CMB` | Thread | discussion, discussions, topic, conversation | a chain of posts on one subject. |

## CRM and sales (CRM)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.501.CRM` | Campaign | promotion, outreach, drip, launch push | coordinated marketing effort. |
| `ENG.VLT.310.502.CRM` | Contract | agreement, SOW, MSA, NDA, terms | signed agreement between parties. |
| `ENG.VLT.310.503.CRM` | Deal | opportunity, sale, pipeline item, contract in progress | a sale being worked toward close. |
| `ENG.VLT.310.504.CRM` | Estimate | quote, quotation, price sheet | priced offer before work. |
| `ENG.VLT.310.505.CRM` | Feedback | testimonial, comment, survey response | opinion from a customer or user. |
| `ENG.VLT.310.506.CRM` | Interaction | touchpoint, activity, engagement, follow-up, phone call, call | any logged contact with a person or org. |
| `ENG.VLT.310.507.CRM` | Lead | prospect, inquiry, cold contact | possible client not yet qualified. |
| `ENG.VLT.310.508.CRM` | Pipeline stage | stage, funnel step, deal status | a step in a sales process. |
| `ENG.VLT.310.509.CRM` | Product | SKU, good, offering | something sold. |
| `ENG.VLT.310.510.CRM` | Proposal | pitch, bid, offer, RFP response | a written offer to a client. |
| `ENG.VLT.310.511.CRM` | Service | offering, package, tier | work or access sold. |
| `ENG.VLT.310.512.CRM` | Support ticket | case, help request, issue report | customer help request. |
| `ENG.VLT.310.513.CRM` | Vendor | supplier, provider, seller, contractor | an organization you buy from. |

## Finance and billing (FIN)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.551.FIN` | Account | bank account, card, wallet, ledger account | a place money lives. |
| `ENG.VLT.310.552.FIN` | Asset (financial) | holding, investment, property | something of value owned. |
| `ENG.VLT.310.553.FIN` | Budget category | envelope, category, bucket, line | budget grouping. |
| `ENG.VLT.310.554.FIN` | Expense | cost, spend, outlay, reimbursement | money spent. |
| `ENG.VLT.310.555.FIN` | Invoice | bill, statement, receivable | request for payment you send. |
| `ENG.VLT.310.556.FIN` | Payment | transfer, deposit, payout, remittance | money moved. |
| `ENG.VLT.310.557.FIN` | Purchase order | PO, order, requisition | order you send to a vendor. |
| `ENG.VLT.310.558.FIN` | Receipt | proof of purchase, sales slip | record of a payment made. |
| `ENG.VLT.310.559.FIN` | Subscription | recurring charge, membership, plan, renewal | repeating charge. |
| `ENG.VLT.310.560.FIN` | Tax document | W-9, 1099, tax form, return | tax paperwork. |
| `ENG.VLT.310.561.FIN` | Transaction | entry, charge, debit, credit, line item | one money movement. |

## Media, reading and collections (MED)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.601.MED` | Article | blog post, story, essay, read-later | written piece online. |
| `ENG.VLT.310.602.MED` | Artist | band, musician, performer, creator | who makes the work (links to Profile). |
| `ENG.VLT.310.604.MED` | Collectible | vinyl, piece | item in a collection. |
| `ENG.VLT.310.605.MED` | Course material | handout, slide deck, reading | learning content. |
| `ENG.VLT.310.606.MED` | Highlight | annotation, clipping, marked passage, quote, quotation, excerpt, citation | marked bit of a source. |
| `ENG.VLT.310.608.MED` | Music album | record, LP, EP | collection of songs. |
| `ENG.VLT.310.609.MED` | Podcast | show, audio series | podcast show or episode. |
| `ENG.VLT.310.610.MED` | Song | track, tune, single | one piece of music. |
| `ENG.VLT.310.611.MED` | Video game | game, title | a game. |

## Freelance AV and gigs (GIG)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.651.GIG` | Call sheet | crew sheet, run of show, schedule sheet | who is where and when. |
| `ENG.VLT.310.652.GIG` | Gear | equipment, kit, rig, hardware, instrument, device, gadget, computer, phone, inventory item | owned or used equipment. |
| `ENG.VLT.310.653.GIG` | Gig | job, booking, call, show, engagement | one paid work booking. |
| `ENG.VLT.310.654.GIG` | Patch list | input list, channel list, signal flow | AV patching plan. |
| `ENG.VLT.310.655.GIG` | Rental | hire, rented gear, loan | equipment rented in or out. |
| `ENG.VLT.310.656.GIG` | Rider | tech rider, hospitality rider, spec sheet | artist requirements. |
| `ENG.VLT.310.657.GIG` | Shift | call time, work block, hours | time worked on a gig. |
| `ENG.VLT.310.658.GIG` | Timesheet | time log, hours log, time card | record of hours worked. |
| `ENG.VLT.310.659.GIG` | Venue | site, hall, stage | place a gig or event happens. |

## Org, HR and admin (ORG)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.701.ORG` | Application | job application, candidate, applicant | someone applying. |
| `ENG.VLT.310.702.ORG` | Approval | sign-off, authorization | yes/no gate record. |
| `ENG.VLT.310.703.ORG` | Form | application, request form, intake | structured request. |
| `ENG.VLT.310.704.ORG` | Job posting | opening, vacancy, req | open position. |
| `ENG.VLT.310.705.ORG` | Policy | rule, guideline, code of conduct, community rule | official rule. |
| `ENG.VLT.310.706.ORG` | Role | position, job title, seat | a position in an org. |
| `ENG.VLT.310.707.ORG` | Team | department, squad, unit, crew, staff | group inside an org. |
| `ENG.VLT.310.708.ORG` | Volunteer shift | volunteer slot, duty | unpaid shift. |

## Home lab and IT (LAB)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.751.LAB` | Backup | snapshot, archive, restore point | backup record. |
| `ENG.VLT.310.752.LAB` | License | software license, seat, key record | software entitlement (never the key). |
| `ENG.VLT.310.753.LAB` | Maintenance log | service record, repair, upkeep | record of upkeep. |
| `ENG.VLT.310.754.LAB` | Network | LAN, VLAN, subnet, Wi-Fi | a network segment. |
| `ENG.VLT.310.755.LAB` | Room | area, zone, studio space | physical room. |
| `ENG.VLT.310.756.LAB` | Server | host, node, machine, VM, box | a machine running services. |
| `ENG.VLT.310.757.LAB` | Service (IT) | container, app, daemon, port | running software service. |
| `ENG.VLT.310.758.LAB` | Warranty | guarantee, coverage, RMA | product coverage. |

## Learning and knowledge (LRN)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.801.LRN` | Concept | term, definition, glossary entry | defined idea. |
| `ENG.VLT.310.802.LRN` | Course | class, training, module | structured learning. |
| `ENG.VLT.310.803.LRN` | Flashcard | card, prompt, recall card | question to memorize. |
| `ENG.VLT.310.804.LRN` | Lesson | lecture, unit, chapter, tutorial | one part of a course. |
| `ENG.VLT.310.805.LRN` | Question | Q, ask, query, prompt | open question (answer property). |
| `ENG.VLT.310.806.LRN` | Research note | finding, insight, observation | note from research. |
| `ENG.VLT.310.807.LRN` | Source | reference, citation, paper, link | where info came from. |

## Planning and time (PLN)

| Code | Type | Synonyms | Definition |
|---|---|---|---|
| `ENG.VLT.310.851.PLN` | Area | life area, sphere, domain, responsibility | ongoing area of responsibility (PARA). |
| `ENG.VLT.310.852.PLN` | Reminder | alert, nudge, alarm | time-based prompt. |
| `ENG.VLT.310.853.PLN` | Review | weekly review, check-in, retrospective, retro, post-mortem, lessons learned | periodic look back. |
| `ENG.VLT.310.854.PLN` | Roadmap | timeline, plan, horizon | ordered future plan. |
| `ENG.VLT.310.855.PLN` | Routine | schedule, recurring plan, cadence | repeating plan. |

## Notes

Carried over from the old `docs/types-and-properties/types.md` (summarized; the old Dewey codes in that file are superseded by the codes above).

- **Layout names.** `ViewLayout` is how a view lays out its rows (Grid, List, Gallery, Kanban, Calendar, Graph). `ObjectLayout` is how an object opens (Basic, Profile, Task, Bookmark, Set, Collection). The UI says "Layout" for both. Stored type JSON keeps the `layout_type` key; the checkbox layout is stored as `action`.
- **Layouts per type.** User types pick Basic, Profile or Task (stored `basic`, `profile`, `action`). Set, Collection and Bookmark layouts are system-only and show read-only in the Layout widget. The widget also sets header position, properties view, full width and whether Description shows (a flag on the type, #198; each object keeps its text).
- **Tiers.** People see two tiers only, System and User (owner decision, Dec 10, #122). "Default" is a backend flag marking User items that shipped pre-installed. In code the tier lives in `crates/db-core/src/schema_tier.rs`.
- **Seed library.** `ENG.VLT.250.203.COR` (`install_central_seed_library`, `crates/db-core/src/catalog.rs`) seeds every Space, including the first-run Personal Vault. The `eng_vlt_250_203` test checks the catalog table against `catalog.rs`; the code and that test still use the old type codes until they are aligned with this catalog.
- **Differences from Anytype.** Anytype locks Bookmark, Date, Chat and Discussion and treats audio and video as built-in file kinds.
- **Older `ObjectType` names.** Some names in the Rust `ObjectType` enum are older aliases or the owner's own types: `Efforts` maps to Project, `Errand` to Task, `Items` to Item, `Document` to Note, `User` to Profile or Participant (stored `person`, `human` and `contact` already resolve to Profile), and `MediaFile` to File. `Expense` is a FIN pack type (Expense). None of them are built-ins.
