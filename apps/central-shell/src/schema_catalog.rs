//! CVS.SCM.210.203 — Object type catalog, and CVS.SCM.230.101 — Property catalog.
//!
//! The rows are the types in `docs/catalog/types.md` or the properties in
//! `docs/catalog/properties.md`, plus the ones a person made in this space, in one A to Z
//! list. Add creates the type or property in the space, or takes it back out of the Bin.

use std::sync::{Arc, Mutex};

use db_core::{ObjectLayout, PropertyFormat, VaultError, VaultManager};
use slint::{ComponentHandle, SharedString};
use ui_bridge::{
    content_model_property_rows, content_model_type_rows, parse_format_token, SchemaListRow,
};

use crate::schema_ui::{active_space, model_rows, project};
use crate::{CentralShell, SchemaUiBridge, UiSchemaCatalogRow};

const TYPES_DOC: &str = include_str!("../../../docs/catalog/types.md");
const PROPERTIES_DOC: &str = include_str!("../../../docs/catalog/properties.md");
const SYSTEM: &str = "System";
const USER: &str = "User";

// What `SchemaUiBridge.catalog_open` says while a catalog is open.
pub(crate) const TYPES: &str = "types";
pub(crate) const PROPERTIES: &str = "properties";

/// One type or property listed in a catalog doc.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CatalogEntry {
    key: String,
    name: String,
    /// On the right of the row: a type's pack, or a property's type.
    detail: &'static str,
    icon: &'static str,
    /// Built in, so every space has it.
    system: bool,
}

/// The pack shown on the right of a row, from the type's Dewey code.
fn pack_name(code: &str) -> Option<&'static str> {
    let mut parts = code.split('.').skip(3);
    let number = parts.next()?;
    Some(match parts.next()? {
        "COR" if number.starts_with('1') => SYSTEM,
        "COR" => USER,
        "DEV" => "Development",
        "CRT" => "Creator",
        "LIF" => "Life",
        "CMB" => "Community",
        "CRM" => "CRM",
        "FIN" => "Finance",
        "MED" => "Media",
        "GIG" => "Freelance AV",
        "ORG" => "Organization",
        "LAB" => "Home lab",
        "LRN" => "Learning",
        "PLN" => "Planning",
        _ => return None,
    })
}

/// A catalog doc's rows, `| code | Name | Synonyms | last cell |`, as code, name and last cell.
fn doc_rows<'a>(doc: &'a str, codes: &'a str) -> impl Iterator<Item = (&'a str, &'a str, &'a str)> {
    doc.lines().filter_map(move |line| {
        let mut cells = line.strip_prefix('|')?.split('|').map(str::trim);
        let code = cells.next()?.trim_matches('`');
        if !code.starts_with(codes) {
            return None;
        }
        let name = cells.next()?;
        // A star marks one that waits for a feature that isn't there yet.
        if name.is_empty() || name.ends_with('*') {
            return None;
        }
        Some((code, name, cells.nth(1)?))
    })
}

fn catalog_types() -> Vec<CatalogEntry> {
    doc_rows(TYPES_DOC, "ENG.VLT.310.")
        .filter_map(|(code, name, _)| {
            let pack = pack_name(code)?;
            Some(CatalogEntry {
                key: type_key(name),
                name: name.to_string(),
                detail: pack,
                icon: type_icon(name),
                system: pack == SYSTEM,
            })
        })
        .collect()
}

fn catalog_properties() -> Vec<CatalogEntry> {
    doc_rows(PROPERTIES_DOC, "ENG.VLT.320.")
        .filter_map(|(code, name, format)| {
            let format = doc_format(format)?;
            let mut letters = name.chars();
            let first = letters.next()?.to_uppercase();
            Some(CatalogEntry {
                key: property_key(name),
                name: first.chain(letters).collect(),
                detail: format_name(&format),
                icon: format_icon(&format),
                system: pack_name(code) == Some(SYSTEM),
            })
        })
        .collect()
}

/// The property type a catalog doc row names.
fn doc_format(name: &str) -> Option<PropertyFormat> {
    ALL_FORMATS
        .iter()
        .find(|format| format_name(format) == name)
        .cloned()
}

const ALL_FORMATS: &[PropertyFormat] = &[
    PropertyFormat::Text,
    PropertyFormat::Number,
    PropertyFormat::Select,
    PropertyFormat::MultiSelect,
    PropertyFormat::Date,
    PropertyFormat::FilesMedia,
    PropertyFormat::Checkbox,
    PropertyFormat::Url,
    PropertyFormat::Email,
    PropertyFormat::Phone,
    PropertyFormat::Objects,
];

fn format_name(format: &PropertyFormat) -> &'static str {
    match format {
        PropertyFormat::Text
        | PropertyFormat::ShortText
        | PropertyFormat::LongText
        | PropertyFormat::Markdown => "Text",
        PropertyFormat::Number => "Number",
        PropertyFormat::Select => "Select",
        PropertyFormat::MultiSelect => "Multi-select",
        PropertyFormat::Date => "Date",
        PropertyFormat::FilesMedia => "File & media",
        PropertyFormat::Checkbox => "Checkbox",
        PropertyFormat::Url => "URL",
        PropertyFormat::Email => "Email",
        PropertyFormat::Phone => "Phone",
        PropertyFormat::Objects => "Object",
    }
}

/// Material Symbols name for a property's row (`ui/schema/catalog-icons.slint`).
fn format_icon(format: &PropertyFormat) -> &'static str {
    match format {
        PropertyFormat::Text
        | PropertyFormat::ShortText
        | PropertyFormat::LongText
        | PropertyFormat::Markdown => "text_fields",
        PropertyFormat::Number => "numbers",
        PropertyFormat::Select => "list",
        PropertyFormat::MultiSelect => "label",
        PropertyFormat::Date => "event",
        PropertyFormat::FilesMedia => "attach_file",
        PropertyFormat::Checkbox => "check_box",
        PropertyFormat::Url => "link",
        PropertyFormat::Email => "alternate_email",
        PropertyFormat::Phone => "call",
        PropertyFormat::Objects => "shapes",
    }
}

/// The key a catalog type gets in a space. The schema's own types keep the keys they have.
fn type_key(name: &str) -> String {
    match name {
        "Item" => "items".into(),
        "Property" => "system/property".into(),
        "Template" => "system/template".into(),
        "Type" => "system/type".into(),
        "View" => "system/view".into(),
        _ => slug(name),
    }
}

/// The key a catalog property gets in a space. The schema's own properties keep theirs.
fn property_key(name: &str) -> String {
    match name {
        "creation date" => "created_date".into(),
        "object type" => "type".into(),
        "permissions / where shared" => "shared_with".into(),
        "up" => "parent".into(),
        _ => slug(name),
    }
}

fn slug(name: &str) -> String {
    name.to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

/// Material Symbols name for a type's row (`ui/schema/catalog-icons.slint`).
fn type_icon(name: &str) -> &'static str {
    match name {
        "Account" => "account_balance",
        "Organization" | "Vendor" => "account_tree",
        "Goal" => "adjust",
        "Backup" => "archive",
        "Journal entry" | "Recipe" | "Book" | "Course material" | "Course" | "Lesson" => "book",
        "Bookmark" | "Resource" => "bookmark",
        "Bug" => "bug_report",
        "Meal plan" => "calendar_month",
        "Chat" | "Interaction" => "chat",
        "Task" => "check_box",
        "Runbook" | "Run sheet" | "Shot list" | "Item" | "Poll" | "Purchase order"
        | "Call sheet" | "Patch list" | "Form" => "checklist",
        "Pull request" | "Repository" => "code",
        "Comment" | "Thread" | "Feedback" => "comment",
        "Template" => "content_copy",
        "Dashboard" => "dashboard",
        "Spec" | "Script" | "Document record" | "Contract" | "Tax document" | "Rider"
        | "Application" => "description",
        "Gear" | "Rental" | "Server" => "devices",
        "File" => "draft",
        "Date" | "Reservation" | "Event" | "Gig" => "event",
        "Component" => "extension",
        "Query" => "filter_list",
        "Project" | "Area" => "folder",
        "Highlight" | "Source" => "format_quote",
        "Audio" | "Music album" | "Song" => "graphic_eq",
        "Audience segment" | "Group" | "Team" => "group",
        "FAQ" | "Support ticket" | "Flashcard" | "Question" => "help",
        "Maintenance log" | "Review" => "history",
        "Space" | "Place" | "Venue" | "Room" => "home",
        "Network" => "hub",
        "Image" | "Thumbnail" => "image",
        "Property" | "Merch item" | "Pet" | "Plant" | "Vehicle" => "label",
        "Collection" | "Epic" | "Series" => "layers",
        "Feature request" | "Content idea" | "Gift idea" | "Concept" => "lightbulb",
        "Affiliate link" => "link",
        "API key record" => "lock",
        "Newsletter" => "mail",
        "Episode" | "Stream" | "Podcast" => "mic",
        "Key result" | "Deal" | "Asset (financial)" => "monitoring",
        "Video" | "Movie" => "movie",
        "Release" | "Announcement" | "Job posting" => "new_releases",
        "Note" | "Meeting notes" | "Post" | "Article" | "Research note" => "notes",
        "Campaign" | "Reminder" => "notifications",
        "Estimate" | "Budget category" => "numbers",
        "Brand asset" => "palette",
        "Profile" | "Lead" | "Artist" | "Role" => "person",
        "Policy" | "License" => "policy",
        "Environment" | "Trip" => "public",
        "Household bill" | "Expense" | "Invoice" | "Receipt" => "receipt_long",
        "Shift" | "Volunteer shift" => "schedule",
        "Deliverable" | "Proposal" | "Payment" => "send",
        "Social post" => "share",
        "Warranty" => "shield",
        "Milestone" | "Sponsor" | "Badge" => "star",
        "Transaction" => "swap_vert",
        "Habit" | "Subscription" | "Service (IT)" | "Routine" => "sync",
        "Decision" | "RSVP" | "Approval" => "task_alt",
        "Time block" | "Workout" | "Timesheet" => "timer",
        "View" | "Pipeline stage" => "view_kanban",
        "Clip" | "Roadmap" => "view_timeline",
        "Incident" | "Risk" | "Report" => "warning",
        "Type" | "Product" | "Service" | "Collectible" | "Video game" => "widgets",
        _ => "widgets",
    }
}

/// The icon saved on a new type: the catalog's, where the icon picker has it too.
fn saved_icon(name: &str) -> Option<&'static str> {
    const PICKER: &[&str] = &[
        "chat",
        "check_box",
        "code",
        "event",
        "folder",
        "home",
        "hub",
        "label",
        "lightbulb",
        "link",
        "lock",
        "notifications",
        "person",
        "schedule",
        "share",
        "star",
        "widgets",
    ];
    Some(type_icon(name)).filter(|icon| PICKER.contains(icon))
}

pub(crate) fn plural(name: &str) -> String {
    let lower = name.to_lowercase();
    if lower.ends_with("notes") || lower.ends_with("feedback") {
        return name.to_string();
    }
    if let Some(stem) = name.strip_suffix('y') {
        if !stem.ends_with(['a', 'e', 'i', 'o', 'u']) {
            return format!("{stem}ies");
        }
    }
    if ["s", "x", "z", "ch", "sh"]
        .iter()
        .any(|end| lower.ends_with(end))
    {
        return format!("{name}es");
    }
    format!("{name}s")
}

/// First letter of a name, 0 (A) to 25 (Z). Names that start with anything else sort
/// before A or after Z, and count as the nearest letter.
fn letter_of(name: &str) -> i32 {
    match name.chars().next().map(|c| c.to_ascii_uppercase()) {
        Some(c) if c > 'Z' => 25,
        Some(c) if c >= 'A' => c as i32 - 'A' as i32,
        _ => 0,
    }
}

/// For each letter A to Z, the first row at or after it (the last row when none is).
fn letter_starts(rows: &[UiSchemaCatalogRow]) -> Vec<i32> {
    let last = rows.len().saturating_sub(1);
    (0..26)
        .map(|letter| {
            rows.iter()
                .position(|row| row.letter >= letter)
                .unwrap_or(last) as i32
        })
        .collect()
}

/// The space's own copy of a catalog entry. Older spaces can hold it under another key, so a
/// matching name counts too.
fn in_space<'a>(entry: &CatalogEntry, own: &'a [SchemaListRow]) -> Option<&'a SchemaListRow> {
    own.iter().find(|row| row.detail == entry.key).or_else(|| {
        own.iter()
            .find(|row| row.name.eq_ignore_ascii_case(&entry.name))
    })
}

/// The catalog and what the space has beyond it, as one A to Z list. `own_look` gives the
/// right-hand text and the icon of a row the catalog doesn't list.
fn catalog_rows(
    catalog: &[CatalogEntry],
    own: &[SchemaListRow],
    own_look: fn(&SchemaListRow) -> (&'static str, &'static str),
) -> Vec<UiSchemaCatalogRow> {
    let mut rows: Vec<UiSchemaCatalogRow> = Vec::with_capacity(catalog.len() + own.len());
    let mut listed: Vec<&str> = Vec::new();
    for entry in catalog {
        let row = in_space(entry, own);
        if let Some(row) = row {
            listed.push(&row.id);
        }
        let live = row.filter(|row| !row.binned);
        // A person can rename their copy; the list then shows their name for it.
        let name = live
            .filter(|_| !entry.system)
            .map_or(entry.name.as_str(), |row| row.name.as_str());
        rows.push(UiSchemaCatalogRow {
            key: SharedString::from(entry.key.as_str()),
            id: live.map(|row| row.id.as_str()).unwrap_or_default().into(),
            name: SharedString::from(name),
            detail: SharedString::from(entry.detail),
            icon: SharedString::from(entry.icon),
            added: live.is_some() || entry.system,
            letter: 0,
        });
    }
    for row in own {
        if row.binned || listed.contains(&row.id.as_str()) {
            continue;
        }
        let (detail, icon) = own_look(row);
        rows.push(UiSchemaCatalogRow {
            key: SharedString::from(row.detail.as_str()),
            id: SharedString::from(row.id.as_str()),
            name: SharedString::from(row.name.as_str()),
            detail: SharedString::from(detail),
            icon: SharedString::from(icon),
            added: true,
            letter: 0,
        });
    }
    rows.sort_by_cached_key(|row| (row.name.to_lowercase(), row.key.to_string()));
    for row in &mut rows {
        row.letter = letter_of(&row.name);
    }
    rows
}

fn type_rows(own: &[SchemaListRow]) -> Vec<UiSchemaCatalogRow> {
    catalog_rows(&catalog_types(), own, |row| {
        let pack = if row.tier == "system" { SYSTEM } else { USER };
        (pack, type_icon(&row.name))
    })
}

fn property_rows(own: &[SchemaListRow]) -> Vec<UiSchemaCatalogRow> {
    let mut catalog = catalog_properties();
    // The space's copy can have another type than the catalog suggests; show the real one.
    for entry in catalog.iter_mut().filter(|entry| !entry.system) {
        if let Some(row) = in_space(entry, own) {
            let format = parse_format_token(&row.format);
            (entry.detail, entry.icon) = (format_name(&format), format_icon(&format));
        }
    }
    catalog_rows(&catalog, own, |row| {
        let format = parse_format_token(&row.format);
        (format_name(&format), format_icon(&format))
    })
}

/// Fills the open catalog from the vault; does nothing while it is closed.
pub(crate) fn project_catalog(
    window: &CentralShell,
    own_types: &[SchemaListRow],
    own_properties: &[SchemaListRow],
) {
    let bridge = window.global::<SchemaUiBridge>();
    let rows = match bridge.get_catalog_open().as_str() {
        TYPES => type_rows(own_types),
        PROPERTIES => property_rows(own_properties),
        _ => return,
    };
    bridge.set_catalog_letters(model_rows(letter_starts(&rows)));
    bridge.set_catalog_rows(model_rows(rows));
}

/// Puts a catalog type in the space, out of the Bin when it is there.
fn add_type(vault: &VaultManager, space_id: &str, key: &str) -> Result<(), VaultError> {
    let Some(entry) = catalog_types().into_iter().find(|entry| entry.key == key) else {
        return Ok(());
    };
    let own = content_model_type_rows(vault, space_id)?;
    match in_space(&entry, &own) {
        Some(row) if row.binned => vault.restore_type(space_id, &row.detail),
        Some(_) => Ok(()),
        None if entry.system => Ok(()),
        None => {
            let created = vault.create_type_object(
                space_id,
                &entry.key,
                &entry.name,
                &plural(&entry.name),
                ObjectLayout::Basic,
            )?;
            if let Some(icon) = saved_icon(&entry.name) {
                vault.set_type_icon(&created.id, icon)?;
            }
            Ok(())
        }
    }
}

/// SHL.RAL.270.002 — catalog properties the space doesn't have whose name holds `needle`,
/// an exact name first, as `(key, name, format)`.
pub(crate) fn catalog_suggestions(
    vault: &VaultManager,
    space_id: &str,
    needle: &str,
) -> Result<Vec<(String, String, PropertyFormat)>, VaultError> {
    let own = content_model_property_rows(vault, space_id)?;
    let mut found: Vec<_> = catalog_properties()
        .into_iter()
        .filter(|entry| !entry.system && in_space(entry, &own).is_none())
        .filter(|entry| entry.name.to_lowercase().contains(needle))
        .filter_map(|entry| Some((entry.key, entry.name, doc_format(entry.detail)?)))
        .collect();
    found.sort_by_key(|(_, name, _)| name.to_lowercase() != needle);
    Ok(found)
}

/// Puts a catalog property in the space, out of the Bin when it is there.
pub(crate) fn add_property(
    vault: &VaultManager,
    space_id: &str,
    key: &str,
) -> Result<(), VaultError> {
    let Some(entry) = catalog_properties()
        .into_iter()
        .find(|entry| entry.key == key)
    else {
        return Ok(());
    };
    let own = content_model_property_rows(vault, space_id)?;
    match in_space(&entry, &own) {
        Some(row) if row.binned => vault.restore_property(space_id, &row.detail),
        Some(_) => Ok(()),
        None if entry.system => Ok(()),
        None => {
            let format = doc_format(entry.detail).unwrap_or(PropertyFormat::Text);
            vault.create_property_object(space_id, &entry.key, &entry.name, format)?;
            Ok(())
        }
    }
}

pub(crate) fn wire_catalog(window: &CentralShell, vault: &Arc<Mutex<VaultManager>>) {
    let bridge = window.global::<SchemaUiBridge>();
    bridge.on_catalog_letter(|text| {
        let mut chars = text.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if c.is_ascii_alphabetic() => letter_of(&text),
            _ => -1,
        }
    });
    let vault = vault.clone();
    let weak = window.as_weak();
    bridge.on_catalog_add(move |key| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let vault = vault.lock().expect("schema vault");
        let space = active_space(&window);
        let bridge = window.global::<SchemaUiBridge>();
        let added = if bridge.get_catalog_open() == PROPERTIES {
            add_property(&vault, &space, &key)
        } else {
            add_type(&vault, &space, &key)
        };
        if let Err(err) = added.and_then(|()| project(&window, &vault)) {
            tracing::warn!("catalog add: {err}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own(key: &str, name: &str, binned: bool) -> SchemaListRow {
        SchemaListRow {
            tier: "user".into(),
            id: format!("s-type-{key}"),
            name: name.into(),
            detail: key.into(),
            object_count: 0,
            usage: String::new(),
            binned,
            format: String::new(),
        }
    }

    #[test]
    fn cvs_scm_210_203_every_type_in_the_doc_has_a_key_a_pack_and_an_icon() {
        let types = catalog_types();
        let listed = TYPES_DOC
            .lines()
            .filter(|line| line.starts_with("| `ENG.VLT.310."))
            .count();
        assert_eq!(types.len(), listed);
        let mut keys: Vec<&str> = types.iter().map(|entry| entry.key.as_str()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), types.len(), "two types share a key");
        assert_eq!(type_key("Asset (financial)"), "asset_financial");
    }

    #[test]
    fn cvs_scm_210_203_rows_run_a_to_z_and_show_what_the_space_has() {
        let types = catalog_types();
        let rows = type_rows(&[
            own("project", "Project", false),
            own("bug", "Bug", true),
            own("zine", "zine", false),
        ]);
        assert_eq!(rows.len(), types.len() + 1);
        let names: Vec<String> = rows.iter().map(|row| row.name.to_lowercase()).collect();
        assert!(names.windows(2).all(|pair| pair[0] <= pair[1]));
        let row = |name: &str| rows.iter().find(|row| row.name == name).unwrap();
        assert!(row("Project").added);
        assert!(!row("Bug").added, "a type in the Bin can be added again");
        assert!(!row("Invoice").added);
        assert!(row("File").added, "System types are always there");
        assert_eq!(row("Invoice").detail, "Finance");
        assert_eq!(
            (row("zine").letter, row("zine").detail.as_str()),
            (25, USER)
        );
    }

    #[test]
    fn cvs_scm_230_101_every_property_in_the_doc_has_a_key_and_a_type() {
        let properties = catalog_properties();
        let listed = doc_rows(PROPERTIES_DOC, "ENG.VLT.320.").count();
        assert_eq!(
            properties.len(),
            listed,
            "a row names an unknown property type"
        );
        let mut keys: Vec<&str> = properties.iter().map(|entry| entry.key.as_str()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), properties.len(), "two properties share a key");
        assert_eq!(property_key("PR / deliverable URL"), "pr_deliverable_url");
        // The schema keeps some properties to itself; Add must not run into one of those.
        for entry in properties.iter().filter(|entry| !entry.system) {
            let seed = db_core::catalog::property_seed_by_key(&entry.key);
            assert!(!seed.is_some_and(|seed| seed.hidden), "{}", entry.key);
        }
    }

    #[test]
    fn cvs_scm_230_101_rows_show_what_the_space_has() {
        let mut stage = own("stage", "Stage", false);
        stage.format = "multi_select".into();
        let rows = property_rows(&[
            own("created_date", "Created date", false),
            own("due_date", "Deadline", false),
            own("budget", "Budget", true),
            stage,
        ]);
        let row = |name: &str| rows.iter().find(|row| row.name == name).unwrap();
        assert_eq!(rows.len(), catalog_properties().len() + 1);
        assert_eq!(row("Creation date").id, "s-type-created_date");
        assert!(row("Deadline").added, "a renamed property keeps its name");
        assert!(
            !row("Budget").added,
            "a property in the Bin can be added again"
        );
        assert!(row("Access").added, "System properties are always there");
        assert_eq!(row("Address").detail, "Text");
        assert!(!row("Address").added);
        assert_eq!(
            (row("Stage").detail.as_str(), row("Stage").icon.as_str()),
            ("Multi-select", "label")
        );
        assert!(rows.iter().all(|row| !row.name.ends_with('*')));
    }

    #[test]
    fn shl_ent_011_144_each_letter_starts_at_its_first_row() {
        let rows = type_rows(&[]);
        let starts = letter_starts(&rows);
        assert_eq!(starts.len(), 26);
        assert_eq!(starts[0], 0);
        assert!(starts.windows(2).all(|pair| pair[0] <= pair[1]));
        let b = starts[1] as usize;
        assert!(rows[b].name.starts_with('B') && rows[b - 1].name.starts_with('A'));
        assert_eq!(starts[25] as usize, rows.len() - 1, "no type starts with Z");
    }

    #[test]
    fn cvs_scm_210_203_plurals() {
        for (name, many) in [
            ("Invoice", "Invoices"),
            ("Item", "Items"),
            ("Budget category", "Budget categories"),
            ("Journal entry", "Journal entries"),
            ("Business", "Businesses"),
            ("Meeting notes", "Meeting notes"),
        ] {
            assert_eq!(plural(name), many);
        }
    }
}
