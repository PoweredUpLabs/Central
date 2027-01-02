//! Grid view data (`CVS.QRY.210.201.DSK`): which property columns a view shows, what
//! each cell holds, and the properties the view settings can switch on and off.

use super::{date_key, day_of, timed_keys, today_local};
use db_core::{
    ObjectDoc, ObjectId, ObjectType, PropertyFormat, PropertyValue, Summary, VaultError,
    VaultManager, ViewColumn, ViewDef,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// How many columns a view with none of its own takes from its types.
const DEFAULT_COLUMNS: usize = 6;
/// Width of a column a view has no width for.
pub const COLUMN_WIDTH: u32 = 160;
/// Width of the Name column until the view sets one.
const NAME_WIDTH: u32 = 288;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GridTable {
    pub name_width: u32,
    pub columns: Vec<GridHeader>,
    pub properties: Vec<GridProperty>,
    pub rows: Vec<GridRow>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GridHeader {
    pub key: String,
    pub name: String,
    pub format: String,
    pub width: u32,
    /// `left`, `center` or `right`.
    pub align: String,
    /// Snake-case summary kind, `none` for none.
    pub summary: String,
    pub summary_text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GridProperty {
    pub key: String,
    pub name: String,
    pub format: String,
    pub visible: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GridRow {
    pub id: String,
    pub cells: Vec<GridCell>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GridCell {
    pub key: String,
    /// `text`, `chips`, `people` or `check`.
    pub kind: String,
    pub text: String,
    pub chips: Vec<GridChip>,
    pub checked: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GridChip {
    pub name: String,
    pub color: String,
}

/// The title is its own column, so it is never a property column.
pub fn is_name_key(key: &str) -> bool {
    matches!(key, "name" | "title")
}

pub fn format_token(format: Option<PropertyFormat>) -> &'static str {
    match format {
        Some(PropertyFormat::Number) => "number",
        Some(PropertyFormat::Select) => "select",
        Some(PropertyFormat::MultiSelect) => "multi_select",
        Some(PropertyFormat::Date) => "date",
        Some(PropertyFormat::FilesMedia) => "files",
        Some(PropertyFormat::Checkbox) => "checkbox",
        Some(PropertyFormat::Url) => "url",
        Some(PropertyFormat::Email) => "email",
        Some(PropertyFormat::Phone) => "phone",
        Some(PropertyFormat::Objects) => "objects",
        _ => "text",
    }
}

fn summary_token(summary: Summary) -> String {
    serde_json::to_value(summary)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| "none".into())
}

/// `due_date` reads as "Due date" when the Space has no property of that key.
fn plain_name(key: &str) -> String {
    let spaced = key.replace('_', " ");
    let mut chars = spaced.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => spaced,
    }
}

struct Library(BTreeMap<String, (String, PropertyFormat, bool)>);

impl Library {
    fn load(vault: &VaultManager, space_id: &str) -> Result<Self, VaultError> {
        Ok(Self(
            vault
                .list_library_properties(space_id, true)?
                .into_iter()
                .map(|p| (p.key, (p.name, p.format, p.hidden)))
                .collect(),
        ))
    }

    fn entry(&self, key: &str) -> Option<&(String, PropertyFormat, bool)> {
        self.0.get(key).or_else(|| self.0.get(date_key(key)))
    }

    fn name(&self, key: &str) -> String {
        self.entry(key)
            .map(|(name, _, _)| name.clone())
            .unwrap_or_else(|| plain_name(key))
    }

    fn format(&self, key: &str) -> Option<PropertyFormat> {
        self.entry(key).map(|(_, format, _)| format.clone())
    }

    fn hidden(&self, key: &str) -> bool {
        self.entry(key).is_some_and(|(_, _, hidden)| *hidden)
    }
}

/// The properties the rows' types put on their pages, in the types' own order.
fn type_property_keys(
    vault: &VaultManager,
    space_id: &str,
    types: &[ObjectType],
) -> Result<Vec<String>, VaultError> {
    let mut out: Vec<String> = Vec::new();
    for object_type in types {
        let Some(layout) = vault.get_type_layout_config(space_id, object_type)? else {
            continue;
        };
        for key in layout
            .header_properties
            .iter()
            .chain(layout.panel_properties.iter())
        {
            if !is_name_key(key)
                && key != "description"
                && !layout.hidden_properties.contains(key)
                && !out.contains(key)
            {
                out.push(key.clone());
            }
        }
    }
    Ok(out)
}

fn row_types(rows: &[ObjectDoc], source_types: &[ObjectType]) -> Vec<ObjectType> {
    let mut types: Vec<ObjectType> = source_types.to_vec();
    for row in rows {
        if !types.contains(&row.object_type) {
            types.push(row.object_type.clone());
        }
    }
    types
}

/// The view's own columns, or the first few properties of its types when it has none.
/// `own_key` is the property a property's page is about: it leads.
pub fn effective_columns(
    vault: &VaultManager,
    space_id: &str,
    view: &ViewDef,
    rows: &[ObjectDoc],
    source_types: &[ObjectType],
    own_key: Option<&str>,
) -> Result<Vec<ViewColumn>, VaultError> {
    if !view.columns.is_empty() {
        return Ok(view.columns.clone());
    }
    let types = row_types(rows, source_types);
    let own = own_key.filter(|key| !is_name_key(key)).map(str::to_string);
    let rest = type_property_keys(vault, space_id, &types)?;
    Ok(own
        .into_iter()
        .chain(rest.into_iter().filter(|key| Some(key.as_str()) != own_key))
        .take(DEFAULT_COLUMNS)
        .map(|property_key| ViewColumn {
            property_key,
            visible: true,
            width: COLUMN_WIDTH,
            summary: Summary::None,
        })
        .collect())
}

/// What the grid needs for one page of rows.
pub struct GridInput<'a> {
    pub space_id: &'a str,
    pub owner_id: &'a str,
    pub rows: &'a [ObjectDoc],
    pub source_types: &'a [ObjectType],
    pub columns: &'a [ViewColumn],
    pub summaries: &'a [(String, String)],
    pub align: &'a BTreeMap<String, String>,
}

pub fn publish_grid(vault: &VaultManager, input: &GridInput) -> Result<GridTable, VaultError> {
    let library = Library::load(vault, input.space_id)?;
    let shown: Vec<&ViewColumn> = input
        .columns
        .iter()
        .filter(|c| c.visible && !is_name_key(&c.property_key))
        .collect();

    let headers = shown
        .iter()
        .map(|col| GridHeader {
            key: col.property_key.clone(),
            name: library.name(&col.property_key),
            format: format_token(library.format(&col.property_key)).into(),
            width: col.width,
            align: input
                .align
                .get(&col.property_key)
                .cloned()
                .unwrap_or_else(|| "left".into()),
            summary: summary_token(col.summary),
            summary_text: input
                .summaries
                .iter()
                .find(|(key, _)| key == &col.property_key)
                .map(|(_, value)| value.clone())
                .unwrap_or_default(),
        })
        .collect();

    // The view settings list: the view's columns first, then whatever else its objects have.
    let mut keys: Vec<String> = input
        .columns
        .iter()
        .map(|c| c.property_key.clone())
        .filter(|key| !is_name_key(key))
        .collect();
    let types = row_types(input.rows, input.source_types);
    let mut others = type_property_keys(vault, input.space_id, &types)?;
    for row in input.rows {
        for key in row
            .public_properties
            .keys()
            .chain(row.private_properties.keys())
        {
            if library.entry(key).is_some() && !others.contains(key) {
                others.push(key.clone());
            }
        }
    }
    for key in others {
        let same = |known: &String| date_key(known) == date_key(&key);
        if !is_name_key(&key) && !library.hidden(&key) && !keys.iter().any(same) {
            keys.push(key);
        }
    }
    let properties = keys
        .into_iter()
        .map(|key| GridProperty {
            name: library.name(&key),
            format: format_token(library.format(&key)).into(),
            visible: input
                .columns
                .iter()
                .any(|c| c.property_key == key && c.visible),
            key,
        })
        .collect();

    let timed = timed_keys(vault, input.owner_id)?;
    let mut options: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut rows = Vec::with_capacity(input.rows.len());
    for doc in input.rows {
        let mut cells = Vec::with_capacity(shown.len());
        for col in &shown {
            let key = col.property_key.as_str();
            cells.push(cell(vault, doc, key, &library, &timed, &mut options)?);
        }
        rows.push(GridRow {
            id: doc.id.clone(),
            cells,
        });
    }

    Ok(GridTable {
        name_width: input
            .columns
            .iter()
            .find(|c| is_name_key(&c.property_key) && c.width > COLUMN_WIDTH)
            .map_or(NAME_WIDTH, |c| c.width),
        columns: headers,
        properties,
        rows,
    })
}

fn cell(
    vault: &VaultManager,
    doc: &ObjectDoc,
    key: &str,
    library: &Library,
    timed: &BTreeSet<String>,
    options: &mut BTreeMap<String, Vec<(String, String)>>,
) -> Result<GridCell, VaultError> {
    let format = library.format(key);
    let mut out = GridCell {
        key: key.to_string(),
        kind: "text".into(),
        ..GridCell::default()
    };
    if format == Some(PropertyFormat::Checkbox) {
        out.kind = "check".into();
        out.checked = match db_core::doc_property(doc, key) {
            Some(PropertyValue::Boolean(on)) => *on,
            _ => key == "done" && crate::object_is_done(doc),
        };
        return Ok(out);
    }
    let value =
        db_core::doc_property(doc, key).or_else(|| db_core::doc_property(doc, date_key(key)));
    let Some(value) = value else {
        return Ok(out);
    };
    let value = match value {
        PropertyValue::MultiValueConflict(values) => match values.first() {
            Some(first) => first,
            None => return Ok(out),
        },
        other => other,
    };
    match value {
        PropertyValue::Boolean(on) => {
            out.kind = "check".into();
            out.checked = *on;
        }
        PropertyValue::DateTime(ms) => out.text = date_text(doc, key, *ms, timed),
        PropertyValue::Number(n) => out.text = format!("{n}"),
        PropertyValue::Select(name) => chips(
            vault,
            doc,
            key,
            std::slice::from_ref(name),
            options,
            &mut out,
        )?,
        PropertyValue::MultiSelect(names) => chips(vault, doc, key, names, options, &mut out)?,
        PropertyValue::Text(text) if format == Some(PropertyFormat::Select) => chips(
            vault,
            doc,
            key,
            std::slice::from_ref(text),
            options,
            &mut out,
        )?,
        PropertyValue::Text(text)
        | PropertyValue::Url(text)
        | PropertyValue::Email(text)
        | PropertyValue::Phone(text) => out.text = text.replace('\n', " "),
        PropertyValue::Object(id) => linked(vault, std::slice::from_ref(id), &mut out)?,
        PropertyValue::Objects(ids) => linked(vault, ids, &mut out)?,
        PropertyValue::Files(ids) => {
            out.text = match ids.len() {
                0 => String::new(),
                1 => "1 file".into(),
                n => format!("{n} files"),
            }
        }
        PropertyValue::CidAttachment(_) => out.text = "1 file".into(),
        PropertyValue::MultiValueConflict(_) => {}
    }
    Ok(out)
}

/// A date as the Settings date format writes it; this year's drop the year, as cards do.
fn date_text(doc: &ObjectDoc, key: &str, ms: i64, timed: &BTreeSet<String>) -> String {
    use chrono::Datelike;
    let Some(day) = day_of(doc, key, timed)
        .or_else(|| chrono::DateTime::from_timestamp_millis(ms).map(|d| d.date_naive()))
    else {
        return String::new();
    };
    let this_year = day.year() == today_local().year();
    let format = match db_core::ui_preferences::date_format() {
        1 if this_year => "%-d %b",
        1 => "%-d %b %Y",
        2 => "%Y-%m-%d",
        _ if this_year => "%b %-d",
        _ => "%b %-d, %Y",
    };
    day.format(format).to_string()
}

fn chips(
    vault: &VaultManager,
    doc: &ObjectDoc,
    key: &str,
    names: &[String],
    cache: &mut BTreeMap<String, Vec<(String, String)>>,
    out: &mut GridCell,
) -> Result<(), VaultError> {
    if !cache.contains_key(key) {
        let found = match vault.property_object_by_key(&doc.space_id, key)? {
            Some(property) => vault
                .option_objects(&property.id)?
                .iter()
                .map(|o| {
                    (
                        db_core::model::option_name(o),
                        db_core::model::option_color(o),
                    )
                })
                .collect(),
            None => Vec::new(),
        };
        cache.insert(key.to_string(), found);
    }
    out.kind = "chips".into();
    out.chips = names
        .iter()
        .filter(|name| !name.is_empty())
        .map(|name| {
            let name = if key == "status" {
                db_core::canonical_task_status_owned(name)
            } else {
                name.clone()
            };
            let color = cache[key]
                .iter()
                .find(|(option, _)| option.eq_ignore_ascii_case(&name))
                .map_or_else(|| "gray".into(), |(_, color)| color.clone());
            GridChip { name, color }
        })
        .collect();
    out.text = out
        .chips
        .iter()
        .map(|c| c.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    Ok(())
}

/// What a board card (`CVS.QRY.220.205`) shows beyond a gallery card.
#[derive(Debug, Default)]
pub(super) struct BoardExtras {
    /// The priority option's colour.
    pub priority_color: String,
    /// Initials of the first assignee.
    pub assignee: String,
    /// Project titles, such as "Central · Vault".
    pub project: String,
}

/// Properties named in `off` are switched off in the view settings and stay empty.
pub(super) fn board_extras(
    vault: &VaultManager,
    doc: &ObjectDoc,
    priority: &str,
    off: &BTreeSet<&str>,
    options: &mut BTreeMap<String, Vec<(String, String)>>,
) -> Result<BoardExtras, VaultError> {
    let mut out = BoardExtras::default();
    if !priority.is_empty() {
        let mut cell = GridCell::default();
        chips(
            vault,
            doc,
            "priority",
            &[priority.to_string()],
            options,
            &mut cell,
        )?;
        out.priority_color = cell.chips.pop().map(|c| c.color).unwrap_or_default();
    }
    if !off.contains("assignee") {
        if let Some(first) = titles_of(vault, doc, "assignee")?.first() {
            out.assignee = initials(first);
        }
    }
    if !off.contains("project") {
        out.project = titles_of(vault, doc, "project")?.join(" · ");
    }
    Ok(out)
}

/// The titles a property names: the linked objects, or the text typed into it.
fn titles_of(vault: &VaultManager, doc: &ObjectDoc, key: &str) -> Result<Vec<String>, VaultError> {
    let ids = match db_core::doc_property(doc, key) {
        Some(PropertyValue::Object(id)) => std::slice::from_ref(id),
        Some(PropertyValue::Objects(ids)) => ids.as_slice(),
        Some(PropertyValue::Text(text)) if !text.trim().is_empty() => {
            return Ok(vec![text.trim().to_string()]);
        }
        _ => &[],
    };
    let mut titles = Vec::new();
    for id in ids {
        if let Some(linked) = vault.get_object(id)? {
            titles.push(linked.title().to_string());
        }
    }
    Ok(titles)
}

/// Linked objects show their titles; people show as avatars.
fn linked(vault: &VaultManager, ids: &[ObjectId], out: &mut GridCell) -> Result<(), VaultError> {
    let mut titles = Vec::new();
    let mut people = !ids.is_empty();
    for id in ids {
        let Some(doc) = vault.get_object(id)? else {
            people = false;
            continue;
        };
        people &= matches!(doc.object_type.canonical_name(), "profile" | "contact");
        titles.push(doc.title().to_string());
    }
    if people && !titles.is_empty() {
        out.kind = "people".into();
        out.chips = titles
            .iter()
            .map(|title| GridChip {
                name: initials(title),
                color: String::new(),
            })
            .collect();
    }
    out.text = titles.join(", ");
    Ok(())
}

fn initials(title: &str) -> String {
    title
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}
