//! Sprint 57 — template picker / editor / object chrome intents.

use db_core::{
    ObjectChromeFields, ObjectDoc, QueryCapability, VaultError, VaultManager, ViewCreateDefaults,
    BLANK_TEMPLATE_START, TEMPLATE_LABEL_KEY,
};
use serde::{Deserialize, Serialize};

/// Name pre-fill policy for view / collection create (`CVS.SCM.220.301`).
pub use db_core::Prefill;

/// Cover payload for [`TemplateIntent::ApplyChrome`].
pub use db_core::Cover;

/// Template mutations driven from `sprint-15-object-chrome.slint` / `ui/templates/`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "template_intent", rename_all = "snake_case")]
pub enum TemplateIntent {
    CreateFromObject {
        object_id: String,
        label: String,
    },
    SetDefault {
        type_id: String,
        template_id: Option<String>,
    },
    Duplicate {
        template_id: String,
    },
    Lock {
        template_id: String,
        locked: bool,
    },
    SetViewTemplate {
        owner_id: String,
        view_id: String,
        template_id: Option<String>,
        prefill_name: Prefill,
    },
    /// Refused after the first non-template edit on the object.
    SwitchUntilEdit {
        object_id: String,
        template_id: String,
    },
    ApplyChrome {
        object_id: String,
        icon: Option<String>,
        cover: Option<Cover>,
        description: Option<String>,
        full_width: bool,
    },
    /// Edit template body text (refused when locked).
    EditBody {
        template_id: String,
        body: String,
    },
    /// Set the picker face label separate from the inherited name.
    SetLabel {
        template_id: String,
        label: String,
        inherited_name: String,
    },
    MarkUserEdit {
        object_id: String,
    },
}

/// Reactive template session projected into Slint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TemplatesSession {
    pub space_id: String,
    pub type_key: String,
    pub type_id: String,
    pub picker_digest: String,
    pub selected_template_id: String,
    pub editor_body: String,
    pub editor_locked: bool,
    pub editor_label: String,
    pub inherited_name: String,
    pub chrome_object_id: String,
    pub chrome_icon: String,
    pub chrome_cover: String,
    pub chrome_focal: String,
    pub chrome_description: String,
    pub chrome_full_width: bool,
    pub chrome_digest: String,
    pub view_template_digest: String,
    pub last_error: String,
    pub last_result: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplatePickerRow {
    pub id: String,
    pub label: String,
    pub editable: bool,
    pub inherited_name: String,
    pub locked: bool,
}

pub fn apply_template_intent(
    vault: &VaultManager,
    session: &mut TemplatesSession,
    intent: &TemplateIntent,
) -> Result<(), VaultError> {
    match intent {
        TemplateIntent::CreateFromObject { object_id, label } => {
            let created = vault.create_template_from_object(object_id, label)?;
            session.selected_template_id = created.id.clone();
            session.last_result = format!("template:{}", created.id);
            refresh_picker(vault, session)?;
        }
        TemplateIntent::SetDefault {
            type_id,
            template_id,
        } => {
            let _ = vault.set_type_default_template_id(type_id, template_id.clone())?;
            session.type_id = type_id.clone();
            session.last_result = format!(
                "default:{}",
                template_id.clone().unwrap_or_else(|| "none".into())
            );
            refresh_picker(vault, session)?;
        }
        TemplateIntent::Duplicate { template_id } => {
            let created = vault.duplicate_type_template(template_id)?;
            session.selected_template_id = created.id.clone();
            session.last_result = format!("dup:{}", created.id);
            refresh_picker(vault, session)?;
        }
        TemplateIntent::Lock {
            template_id,
            locked,
        } => {
            let _ = vault.set_template_locked(template_id, *locked)?;
            session.editor_locked = *locked;
            session.last_result = format!("locked:{locked}");
            refresh_picker(vault, session)?;
            refresh_editor(vault, session)?;
        }
        TemplateIntent::SetViewTemplate {
            owner_id,
            view_id,
            template_id,
            prefill_name,
        } => {
            let defaults = vault.set_view_template_defaults(
                owner_id,
                view_id,
                template_id.clone(),
                *prefill_name,
            )?;
            session.view_template_digest = view_defaults_digest(view_id, &defaults);
            session.last_result = session.view_template_digest.clone();
        }
        TemplateIntent::SwitchUntilEdit {
            object_id,
            template_id,
        } => match vault.switch_template_until_edit(object_id, template_id) {
            Ok(doc) => {
                session.last_result = format!("switched:{}", doc.id);
                session.chrome_object_id = doc.id;
            }
            Err(err) => {
                session.last_error = err.to_string();
                session.last_result = format!("refused:{err}");
                return Err(err);
            }
        },
        TemplateIntent::ApplyChrome {
            object_id,
            icon,
            cover,
            description,
            full_width,
        } => {
            let fields = vault.apply_chrome_fields(
                object_id,
                icon.clone(),
                cover.clone(),
                description.clone(),
                *full_width,
            )?;
            project_chrome(session, &fields);
            session.last_result = session.chrome_digest.clone();
        }
        TemplateIntent::EditBody { template_id, body } => {
            vault.ensure_template_unlocked(template_id)?;
            let _ = vault.set_typed_property(
                template_id,
                "body",
                db_core::PropertyValue::Text(body.clone()),
                true,
            )?;
            session.editor_body = body.clone();
            session.selected_template_id = template_id.clone();
            session.last_result = format!("body:{}", body.len());
        }
        TemplateIntent::SetLabel {
            template_id,
            label,
            inherited_name,
        } => {
            let face = vault.set_template_label(template_id, label, inherited_name)?;
            session.editor_label = face.label;
            session.inherited_name = face.inherited_name;
            session.selected_template_id = template_id.clone();
            session.last_result = format!("label:{}", session.editor_label);
            refresh_picker(vault, session)?;
        }
        TemplateIntent::MarkUserEdit { object_id } => {
            let _ = vault.mark_object_user_edited(object_id)?;
            session.last_result = format!("edited:{object_id}");
        }
    }
    Ok(())
}

pub fn refresh_picker(
    vault: &VaultManager,
    session: &mut TemplatesSession,
) -> Result<Vec<TemplatePickerRow>, VaultError> {
    let space = if session.space_id.is_empty() {
        "space-personal-vault"
    } else {
        session.space_id.as_str()
    };
    let type_key = if session.type_key.is_empty() {
        "page"
    } else {
        session.type_key.as_str()
    };
    let rows = vault.template_picker(space, type_key, &QueryCapability::owner())?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let locked = if row.id == BLANK_TEMPLATE_START {
            false
        } else {
            vault.template_is_locked(&row.id).unwrap_or(false)
        };
        out.push(TemplatePickerRow {
            id: row.id,
            label: row.label,
            editable: row.editable,
            inherited_name: row.inherited_name,
            locked,
        });
    }
    session.picker_digest = picker_digest(&out);
    Ok(out)
}

pub fn refresh_editor(
    vault: &VaultManager,
    session: &mut TemplatesSession,
) -> Result<(), VaultError> {
    if session.selected_template_id.is_empty()
        || session.selected_template_id == BLANK_TEMPLATE_START
    {
        session.editor_body.clear();
        session.editor_locked = false;
        session.editor_label.clear();
        session.inherited_name.clear();
        return Ok(());
    }
    let doc = vault
        .get_object(&session.selected_template_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(session.selected_template_id.clone()))?;
    session.editor_body = text_prop(&doc, "body");
    session.editor_label = text_prop(&doc, TEMPLATE_LABEL_KEY);
    if session.editor_label.is_empty() {
        session.editor_label = doc.title().to_string();
    }
    session.inherited_name = text_prop(&doc, "inherited_title");
    session.editor_locked = vault.template_is_locked(&session.selected_template_id)?;
    Ok(())
}

fn project_chrome(session: &mut TemplatesSession, fields: &ObjectChromeFields) {
    session.chrome_object_id = fields.object_id.clone();
    session.chrome_icon = fields.icon.clone();
    session.chrome_cover = fields.cover_source.clone();
    session.chrome_focal = format!("{:.2},{:.2}", fields.focal_x, fields.focal_y);
    session.chrome_description = fields.description.clone();
    session.chrome_full_width = fields.full_width;
    session.chrome_digest = chrome_digest(fields);
}

pub fn chrome_digest(fields: &ObjectChromeFields) -> String {
    format!(
        "desc:{}|cover:{}@{:.2},{:.2}|icon:{}|width:{}",
        fields.description,
        fields.cover_source,
        fields.focal_x,
        fields.focal_y,
        fields.icon,
        if fields.full_width { "full" } else { "pad" }
    )
}

pub fn view_defaults_digest(view_id: &str, defaults: &ViewCreateDefaults) -> String {
    format!(
        "view:{view_id}|template:{}|prefill:{}",
        defaults.template_id,
        defaults.prefill_name.as_str()
    )
}

fn picker_digest(rows: &[TemplatePickerRow]) -> String {
    let mut parts = Vec::with_capacity(rows.len());
    for row in rows {
        parts.push(format!(
            "{}:{}:{}:{}",
            row.id,
            row.label,
            if row.editable { "e" } else { "b" },
            if row.locked { "L" } else { "u" }
        ));
    }
    parts.join("|")
}

fn text_prop(doc: &ObjectDoc, key: &str) -> String {
    doc.public_properties
        .get(key)
        .and_then(db_core::PropertyValue::as_text)
        .unwrap_or("")
        .to_string()
}
