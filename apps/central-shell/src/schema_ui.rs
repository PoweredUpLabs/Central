//! Sprint 44 — type and property UI wiring (`SchemaUiBridge` + vault).

use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use db_core::{
    model::{
        option_color, option_name, property_format_of, property_key_of, property_name_of,
        read_id_list_prop, type_featured_properties, type_key_of, type_name, type_panel_properties,
    },
    ObjectLayout, PropertyFormat, PropertySection, PropertyValue, QueryCapability, VaultError,
    VaultManager, BLANK_TEMPLATE_START, TEMPLATE_LABEL_KEY,
};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use ui_bridge::{
    apply_schema_intent, content_model_property_rows, content_model_type_rows, format_token,
    parse_format_token,
    type_draft::{apply_in_order, TypeDraft},
    type_property_draft::TypePropertyDraft,
    SchemaIntent,
};

use crate::{
    CentralShell, SchemaUiBridge, UiContentModelRow, UiPreviewProperty, UiSchemaOption,
    UiTemplateCard, UiTypePropertyRow,
};

pub(crate) fn active_space(window: &CentralShell) -> String {
    let from_schema = window.global::<SchemaUiBridge>().get_space_id().to_string();
    let from_shell = window
        .global::<crate::CentralUiBridge>()
        .get_active_space_id()
        .to_string();
    if !from_shell.is_empty() && from_shell != "space-personal-vault" {
        from_shell
    } else if !from_schema.is_empty() {
        from_schema
    } else if !from_shell.is_empty() {
        from_shell
    } else {
        "space-personal-vault".to_string()
    }
}

const FORMAT_CYCLE: &[&str] = &[
    "text",
    "number",
    "select",
    "multi_select",
    "date",
    "files_media",
    "checkbox",
    "url",
    "email",
    "phone",
    "objects",
];

macro_rules! on_unit {
    ($window:expr, $vault:expr, $method:ident, $body:expr) => {{
        let vault = $vault.clone();
        let weak = $window.as_weak();
        let body: fn(&CentralShell, &VaultManager) -> Result<(), VaultError> = $body;
        $window.global::<SchemaUiBridge>().$method(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let vault = vault.lock().expect("schema vault");
            if let Err(err) = body(&window, &vault) {
                tracing::warn!("schema ui: {err}");
            }
        });
    }};
}

/// Environment switch that turns the hidden schema test probes on outside tests.
pub const HARNESS_PROBES_ENV: &str = "CENTRAL_HARNESS_PROBES";

/// CVS.SCM.230.* / 220.* / 400.102 / 210.203 — the 8x8 schema test probes in the
/// window's top-left corner change the vault when clicked, so they stay off in
/// normal runs. Test harnesses turn them on explicitly; developers can set
/// `CENTRAL_HARNESS_PROBES=1` to get them back for manual checks.
pub fn harness_probes_enabled(env: &dyn Fn(&str) -> Option<String>) -> bool {
    matches!(
        env(HARNESS_PROBES_ENV).as_deref().map(str::trim),
        Some("1") | Some("true") | Some("yes") | Some("on")
    )
}

pub fn wire_schema_ui(window: &CentralShell, vault: Arc<Mutex<VaultManager>>) {
    window
        .global::<SchemaUiBridge>()
        .set_harness_probes(harness_probes_enabled(&|key| std::env::var(key).ok()));
    if let Err(err) = project(window, &vault.lock().expect("schema vault")) {
        tracing::warn!("schema ui project failed: {err}");
    }

    // CVS.BLK.430.104 — the width chosen with the layout width slider outlasts a restart.
    {
        let shell = window.global::<crate::CentralUiBridge>();
        match vault.lock().expect("schema vault").layout_width_percent() {
            Ok(Some(percent)) => shell.set_editor_layout_width(percent),
            Ok(None) => {}
            Err(err) => tracing::warn!("layout width not loaded: {err}"),
        }
        let vault = vault.clone();
        shell.on_save_layout_width(move |percent| {
            if let Err(err) = vault
                .lock()
                .expect("schema vault")
                .set_layout_width_percent(percent)
            {
                tracing::warn!("layout width not saved: {err}");
            }
        });
    }

    on_unit!(window, vault, on_open_content_model, |window, vault| {
        let bridge = window.global::<SchemaUiBridge>();
        bridge.set_space_settings_open(false);
        bridge.set_catalog_open(SharedString::from(crate::schema_catalog::TYPES));
        project(window, vault)
    });
    on_unit!(window, vault, on_open_property_catalog, |window, vault| {
        let bridge = window.global::<SchemaUiBridge>();
        bridge.set_space_settings_open(false);
        bridge.set_catalog_open(SharedString::from(crate::schema_catalog::PROPERTIES));
        project(window, vault)
    });
    on_unit!(window, vault, on_refresh_content_model, project);
    wire_add_property_picker(window, &vault);
    crate::schema_catalog::wire_catalog(window, &vault);
    wire_edit_sidebars(window, &vault);

    on_unit!(window, vault, on_new_type, |window, vault| {
        let space_id = active_space(window);
        let bridge = window.global::<SchemaUiBridge>();
        let draft = bridge.get_property_dialog_name().to_string();
        let name = if draft.trim().is_empty() {
            "Untitled type".to_string()
        } else {
            draft
        };
        let key = slug(&name);
        let created = vault.create_type_object(
            &space_id,
            &key,
            &name,
            &format!("{name}s"),
            ObjectLayout::Basic,
        )?;
        let actual_key = type_key_of(&created).unwrap_or(key);
        bridge.set_selected_type_id(SharedString::from(created.id.as_str()));
        bridge.set_selected_type_key(SharedString::from(actual_key));
        bridge.set_selected_type_name(SharedString::from(name));
        bridge.set_type_edit_id(SharedString::from(created.id.as_str()));
        // From the catalog, closing the editor goes back to the catalog.
        if bridge.get_catalog_open().is_empty() {
            bridge.set_space_settings_page(SharedString::from("object_types"));
            bridge.set_space_settings_open(true);
        }
        project_type_editor(window, vault, &created)?;
        bridge.set_type_editor_open(true);
        project(window, vault)
    });

    on_unit!(window, vault, on_new_property, |window, _vault| {
        let bridge = window.global::<SchemaUiBridge>();
        bridge.set_editing_property(false);
        bridge.set_selected_property_id(SharedString::from(""));
        bridge.set_property_dialog_name(SharedString::from(""));
        bridge.set_property_dialog_format(SharedString::from("text"));
        bridge.set_property_dialog_include_time(false);
        bridge.set_property_allowed_types(SharedString::from(""));
        bridge.set_property_dialog_open(true);
        Ok(())
    });

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window.global::<SchemaUiBridge>().on_edit_type(move |id| {
            if let Some(window) = weak.upgrade() {
                let vault = vault.lock().expect("schema vault");
                if let Err(err) = open_type_editor(&window, &vault, &id) {
                    tracing::warn!("edit type: {err}");
                }
            }
        });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_edit_property(move |id| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    if let Err(err) = open_property_editor(&window, &vault, &id) {
                        tracing::warn!("edit property: {err}");
                    }
                }
            });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_property_page(move |id| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    if let Err(err) = open_property_page(&window, &vault, &id) {
                        tracing::warn!("property page: {err}");
                    }
                }
            });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_property_options(move |id| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    if let Err(err) = open_property_options(&window, &vault, &id) {
                        tracing::warn!("property options: {err}");
                    }
                }
            });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window.global::<SchemaUiBridge>().on_bin_type(move |id| {
            if let Some(window) = weak.upgrade() {
                let bridge = window.global::<SchemaUiBridge>();
                bridge.set_type_delete_id(id.clone());
                let name = vault
                    .lock()
                    .ok()
                    .and_then(|v| v.get_object(&id).ok().flatten())
                    .map(|doc| type_name(&doc))
                    .unwrap_or_else(|| id.to_string());
                bridge.set_type_delete_name(SharedString::from(name));
                bridge.set_type_delete_open(true);
            }
        });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_bin_property(move |id| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    let _ = apply_schema_intent(
                        &vault,
                        &SchemaIntent::BinProperty {
                            property_id: id.into(),
                        },
                    );
                    let _ = project(&window, &vault);
                }
            });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_restore_item(move |id| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    let _ = apply_schema_intent(
                        &vault,
                        &SchemaIntent::RestoreSchemaItem { id: id.into() },
                    );
                    let _ = project(&window, &vault);
                }
            });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_set_default_type(move |type_id| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let space_id = active_space(&window);
                let vault = vault.lock().expect("schema vault");
                let bridge = window.global::<SchemaUiBridge>();
                bridge.set_default_type_picker_open(false);
                if let Err(err) = apply_schema_intent(
                    &vault,
                    &SchemaIntent::SetDefaultType {
                        space_id,
                        type_id: type_id.into(),
                    },
                ) {
                    tracing::warn!("set default type: {err}");
                }
                let _ = project(&window, &vault);
            });
    }

    on_unit!(window, vault, on_cycle_default_type, |window, vault| {
        let space_id = active_space(window);
        let bridge = window.global::<SchemaUiBridge>();
        let types = content_model_type_rows(vault, &space_id)?;
        let active: Vec<_> = types.into_iter().filter(|row| !row.binned).collect();
        if active.is_empty() {
            return Ok(());
        }
        let current = bridge.get_default_type_id().to_string();
        let idx = active
            .iter()
            .position(|row| row.id == current)
            .map(|i| (i + 1) % active.len())
            .unwrap_or(0);
        apply_schema_intent(
            vault,
            &SchemaIntent::SetDefaultType {
                space_id,
                type_id: active[idx].id.clone(),
            },
        )?;
        project(window, vault)
    });

    on_unit!(window, vault, on_cycle_property_format, |window, _vault| {
        let bridge = window.global::<SchemaUiBridge>();
        if bridge.get_editing_property() {
            return Ok(());
        }
        let current = bridge.get_property_dialog_format().to_string();
        let idx = FORMAT_CYCLE
            .iter()
            .position(|token| *token == current)
            .map(|i| (i + 1) % FORMAT_CYCLE.len())
            .unwrap_or(0);
        bridge.set_property_dialog_format(SharedString::from(FORMAT_CYCLE[idx]));
        Ok(())
    });

    on_unit!(window, vault, on_save_property_dialog, save_property_dialog);
    on_unit!(window, vault, on_cancel_property_dialog, |window, _| {
        window
            .global::<SchemaUiBridge>()
            .set_property_dialog_open(false);
        Ok(())
    });

    on_unit!(window, vault, on_add_option, |window, vault| {
        let bridge = window.global::<SchemaUiBridge>();
        let property_id = bridge.get_option_property_id().to_string();
        apply_schema_intent(
            vault,
            &SchemaIntent::AddOption {
                property_id: property_id.clone(),
                name: bridge.get_option_draft_name().into(),
                color: bridge.get_option_draft_color().into(),
            },
        )?;
        bridge.set_option_draft_name(SharedString::from(""));
        load_options(window, vault, &property_id)?;
        project(window, vault)
    });

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_rename_option(move |id, name| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    let _ = apply_schema_intent(
                        &vault,
                        &SchemaIntent::RenameOption {
                            option_id: id.into(),
                            name: name.into(),
                        },
                    );
                    let property_id = window
                        .global::<SchemaUiBridge>()
                        .get_option_property_id()
                        .to_string();
                    let _ = load_options(&window, &vault, &property_id);
                    refresh_schema_page(&window);
                }
            });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_delete_option(move |id| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    let _ = apply_schema_intent(
                        &vault,
                        &SchemaIntent::DeleteOption {
                            option_id: id.into(),
                        },
                    );
                    let property_id = window
                        .global::<SchemaUiBridge>()
                        .get_option_property_id()
                        .to_string();
                    let _ = load_options(&window, &vault, &property_id);
                    let _ = project(&window, &vault);
                }
            });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_move_option_up(move |id| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    if let Err(err) = move_option(&window, &vault, &id, -1) {
                        tracing::warn!("move option: {err}");
                    }
                }
            });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_move_option(move |id, rows| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    if let Err(err) = move_option(&window, &vault, &id, rows) {
                        tracing::warn!("move option: {err}");
                    }
                }
            });
    }
    {
        let weak = window.as_weak();
        window.global::<SchemaUiBridge>().on_open_option(move |id| {
            if let Some(window) = weak.upgrade() {
                window.global::<SchemaUiBridge>().set_opened_option_id(id);
            }
        });
    }

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_edit_options(move |property_id| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let vault = vault.lock().expect("schema vault");
                if let Err(err) = open_option_editor(&window, &vault, &property_id) {
                    tracing::warn!("schema ui: {err}");
                }
            });
    }

    on_unit!(window, vault, on_close_option_editor, |window, _| {
        window
            .global::<SchemaUiBridge>()
            .set_option_editor_open(false);
        Ok(())
    });

    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_attach_property(move |property_id, section| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    let bridge = window.global::<SchemaUiBridge>();
                    if append_to_type_draft(&window, property_id.as_str()) {
                        bridge.set_property_picker_open(false);
                        let _ = project_type_property_draft(&window, &vault);
                        return;
                    }
                    let type_id = bridge.get_selected_type_id().to_string();
                    let section = match section.as_str() {
                        "header" => PropertySection::Header,
                        "hidden" => PropertySection::Hidden,
                        _ => PropertySection::Panel,
                    };
                    let _ = apply_schema_intent(
                        &vault,
                        &SchemaIntent::AttachPropertyToType {
                            type_id,
                            property_id: property_id.into(),
                            section,
                            index: None,
                        },
                    );
                    let _ = project(&window, &vault);
                }
            });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_remove_property_from_type(move |property_id| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    let type_id = window
                        .global::<SchemaUiBridge>()
                        .get_selected_type_id()
                        .to_string();
                    let _ = apply_schema_intent(
                        &vault,
                        &SchemaIntent::RemovePropertyFromType {
                            type_id,
                            property_id: property_id.into(),
                        },
                    );
                    let _ = project(&window, &vault);
                }
            });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_bin_property_from_type(move |property_id| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    let type_id = window
                        .global::<SchemaUiBridge>()
                        .get_selected_type_id()
                        .to_string();
                    let _ = apply_schema_intent(
                        &vault,
                        &SchemaIntent::RemovePropertyFromType {
                            type_id,
                            property_id: property_id.to_string(),
                        },
                    );
                    let _ = apply_schema_intent(
                        &vault,
                        &SchemaIntent::BinProperty {
                            property_id: property_id.into(),
                        },
                    );
                    let _ = project(&window, &vault);
                }
            });
    }
    {
        let vault = vault.clone();
        let weak = window.as_weak();
        window
            .global::<SchemaUiBridge>()
            .on_move_property_section(move |property_id, section| {
                if let Some(window) = weak.upgrade() {
                    let vault = vault.lock().expect("schema vault");
                    let type_id = window
                        .global::<SchemaUiBridge>()
                        .get_selected_type_id()
                        .to_string();
                    let section = match section.as_str() {
                        "header" => PropertySection::Header,
                        "hidden" => PropertySection::Hidden,
                        _ => PropertySection::Panel,
                    };
                    let _ = apply_schema_intent(
                        &vault,
                        &SchemaIntent::AttachPropertyToType {
                            type_id,
                            property_id: property_id.into(),
                            section,
                            index: None,
                        },
                    );
                    let _ = project(&window, &vault);
                }
            });
    }
    on_unit!(window, vault, on_type_delete_keep, |window, vault| {
        let bridge = window.global::<SchemaUiBridge>();
        let id = bridge.get_type_delete_id().to_string();
        apply_schema_intent(
            vault,
            &SchemaIntent::BinType {
                type_id: id.clone(),
                also_bin_objects: false,
            },
        )?;
        bridge.set_type_delete_open(false);
        if bridge.get_type_edit_id().as_str() == id {
            bridge.set_type_editor_open(false);
        }
        project(window, vault)
    });
    on_unit!(
        window,
        vault,
        on_type_delete_bin_objects,
        |window, vault| {
            let bridge = window.global::<SchemaUiBridge>();
            let id = bridge.get_type_delete_id().to_string();
            apply_schema_intent(
                vault,
                &SchemaIntent::BinType {
                    type_id: id.clone(),
                    also_bin_objects: true,
                },
            )?;
            bridge.set_type_delete_open(false);
            if bridge.get_type_edit_id().as_str() == id {
                bridge.set_type_editor_open(false);
            }
            project(window, vault)
        }
    );
    on_unit!(window, vault, on_type_delete_cancel, |window, _| {
        window
            .global::<SchemaUiBridge>()
            .set_type_delete_open(false);
        Ok(())
    });

    on_unit!(window, vault, on_apply_eleven_formats, |window, vault| {
        apply_formats_probe(window, vault)?;
        project(window, vault)
    });
    on_unit!(window, vault, on_apply_short_long_md, |window, vault| {
        let space_id = active_space(window);
        for (name, format) in [
            ("Short body", PropertyFormat::ShortText),
            ("Long body", PropertyFormat::LongText),
            ("Markdown body", PropertyFormat::Markdown),
        ] {
            apply_schema_intent(
                vault,
                &SchemaIntent::CreateProperty {
                    space_id: space_id.clone(),
                    name: name.into(),
                    format,
                    allowed_type_ids: Vec::new(),
                },
            )?;
        }
        let summary = vault
            .property_objects(&space_id)?
            .into_iter()
            .filter_map(|doc| {
                let fmt = property_format_of(&doc);
                match fmt {
                    PropertyFormat::ShortText
                    | PropertyFormat::LongText
                    | PropertyFormat::Markdown => {
                        Some(format!("{}:{}", property_name_of(&doc), format_token(&fmt)))
                    }
                    _ => None,
                }
            })
            .collect::<Vec<_>>()
            .join("|");
        window
            .global::<SchemaUiBridge>()
            .set_short_long_md_probe(SharedString::from(summary));
        project(window, vault)
    });
    on_unit!(window, vault, on_apply_link_picker, |window, vault| {
        let space_id = active_space(window);
        apply_schema_intent(
            vault,
            &SchemaIntent::CreateProperty {
                space_id: space_id.clone(),
                name: "Linked task".into(),
                format: PropertyFormat::Objects,
                allowed_type_ids: vec![format!("{space_id}-type-task")],
            },
        )?;
        let prop = vault
            .property_objects(&space_id)?
            .into_iter()
            .find(|doc| property_name_of(doc) == "Linked task")
            .ok_or_else(|| VaultError::ObjectNotFound("linked task".into()))?;
        let record = vault.library_record_from_property_object(&prop)?;
        window
            .global::<SchemaUiBridge>()
            .set_link_picker_probe(SharedString::from(format!(
                "format:objects|types:{}",
                record.allowed_type_keys.join(",")
            )));
        project(window, vault)
    });
    on_unit!(window, vault, on_apply_defaults_probe, |window, vault| {
        let space_id = active_space(window);
        let prop = vault.create_property_object(
            &space_id,
            "lane_default",
            "Lane default",
            PropertyFormat::Select,
        )?;
        apply_schema_intent(
            vault,
            &SchemaIntent::SetPropertyDefault {
                property_id: prop.id,
                value: Some(PropertyValue::Select("Todo".into())),
                max_values: Some(2),
            },
        )?;
        window
            .global::<SchemaUiBridge>()
            .set_defaults_probe(SharedString::from("default:Todo|max:2"));
        project(window, vault)
    });
    on_unit!(window, vault, on_apply_template_label, |window, vault| {
        let space_id = active_space(window);
        let mut content = BTreeMap::new();
        content.insert(
            TEMPLATE_LABEL_KEY.to_string(),
            PropertyValue::Text("Kickoff".into()),
        );
        let _ = vault.create_type_template(&space_id, "task", "Labeled", content, false)?;
        window
            .global::<SchemaUiBridge>()
            .set_template_label_probe(SharedString::from("label:Kickoff"));
        project(window, vault)
    });
    on_unit!(window, vault, on_apply_blank_start, |window, _| {
        window
            .global::<SchemaUiBridge>()
            .set_blank_start_probe(SharedString::from(format!("blank:{BLANK_TEMPLATE_START}")));
        Ok(())
    });
    on_unit!(
        window,
        vault,
        on_apply_collection_default,
        |window, vault| {
            let space_id = active_space(window);
            let bridge = window.global::<SchemaUiBridge>();
            let type_id = bridge.get_selected_type_id().to_string();
            let type_key = bridge.get_selected_type_key().to_string();
            if !type_id.is_empty() {
                let templates =
                    vault.list_type_templates(&space_id, &type_key, &QueryCapability::owner())?;
                if let Some(first) = templates.first() {
                    apply_schema_intent(
                        vault,
                        &SchemaIntent::SetTypeDefaultTemplate {
                            type_id,
                            template_id: Some(first.id.clone()),
                        },
                    )?;
                    bridge.set_collection_default_probe(SharedString::from(format!(
                        "default:{}",
                        first.id
                    )));
                }
            }
            project(window, vault)
        }
    );

    on_unit!(
        window,
        vault,
        on_apply_restore_hidden_type,
        |window, vault| {
            let space_id = active_space(window);
            let hidden = vault.list_type_library(&space_id, true)?;
            for record in hidden.into_iter().filter(|row| row.hidden) {
                vault.restore_type(&space_id, &record.type_key)?;
            }
            project(window, vault)
        }
    );
}

fn save_property_dialog(window: &CentralShell, vault: &VaultManager) -> Result<(), VaultError> {
    let space_id = active_space(window);
    let bridge = window.global::<SchemaUiBridge>();
    let name = bridge.get_property_dialog_name().to_string();
    let format = parse_format_token(&bridge.get_property_dialog_format());
    if bridge.get_editing_property() {
        let id = bridge.get_selected_property_id().to_string();
        apply_schema_intent(
            vault,
            &SchemaIntent::RenameProperty {
                property_id: id.clone(),
                name,
            },
        )?;
        if format == PropertyFormat::Date {
            vault
                .set_property_date_includes_time(&id, bridge.get_property_dialog_include_time())?;
        }
        if matches!(format, PropertyFormat::Select | PropertyFormat::MultiSelect) {
            open_option_editor(window, vault, &id)?;
        }
    } else {
        let non_hidden_types = content_model_type_rows(vault, &space_id)?;
        let allowed = bridge
            .get_property_allowed_types()
            .to_string()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .filter_map(|token| {
                let lower = token.to_lowercase();
                non_hidden_types
                    .iter()
                    .find(|row| {
                        !row.binned
                            && (row.id == token
                                || row.detail.split(" · ").next() == Some(lower.as_str())
                                || row.name.to_lowercase() == lower)
                    })
                    .map(|row| row.id.clone())
                    .or_else(|| Some(format!("{space_id}-type-{lower}")))
            })
            .collect::<Vec<_>>();
        apply_schema_intent(
            vault,
            &SchemaIntent::CreateProperty {
                space_id: space_id.clone(),
                name: name.clone(),
                format: format.clone(),
                allowed_type_ids: allowed,
            },
        )?;
        let created = vault
            .property_objects(&space_id)?
            .into_iter()
            .find(|doc| property_name_of(doc) == name);
        let type_id = bridge.get_selected_type_id().to_string();
        if let Some(prop) = created {
            if format == PropertyFormat::Date && bridge.get_property_dialog_include_time() {
                vault.set_property_date_includes_time(&prop.id, true)?;
            }
            if !type_id.is_empty() {
                // While the type is being edited the new property waits for Save too.
                if type_id == bridge.get_type_edit_id().as_str()
                    && append_to_type_draft(window, &prop.id)
                {
                    project_type_property_draft(window, vault)?;
                } else {
                    apply_schema_intent(
                        vault,
                        &SchemaIntent::AttachPropertyToType {
                            type_id,
                            property_id: prop.id.clone(),
                            section: PropertySection::Panel,
                            index: None,
                        },
                    )?;
                }
                if matches!(format, PropertyFormat::Select | PropertyFormat::MultiSelect) {
                    open_option_editor(window, vault, &prop.id)?;
                }
            } else if bridge.get_space_settings_open() {
                open_property_editor(window, vault, &prop.id)?;
            }
        }
    }
    bridge.set_property_dialog_open(false);
    project(window, vault)
}

fn apply_formats_probe(window: &CentralShell, vault: &VaultManager) -> Result<(), VaultError> {
    let space_id = active_space(window);
    for format in [
        PropertyFormat::Url,
        PropertyFormat::Email,
        PropertyFormat::Phone,
        PropertyFormat::Checkbox,
        PropertyFormat::FilesMedia,
        PropertyFormat::Date,
        PropertyFormat::Objects,
        PropertyFormat::Text,
        PropertyFormat::Number,
        PropertyFormat::Select,
        PropertyFormat::MultiSelect,
    ] {
        let name = format!("{format:?} prop");
        apply_schema_intent(
            vault,
            &SchemaIntent::CreateProperty {
                space_id: space_id.clone(),
                name,
                format: format.clone(),
                allowed_type_ids: if format == PropertyFormat::Objects {
                    vec![format!("{space_id}-type-task")]
                } else {
                    Vec::new()
                },
            },
        )?;
    }
    let summary = vault
        .property_objects(&space_id)?
        .into_iter()
        .map(|doc| {
            format!(
                "{}:{}",
                property_name_of(&doc),
                format_token(&property_format_of(&doc))
            )
        })
        .collect::<Vec<_>>()
        .join("|");
    window
        .global::<SchemaUiBridge>()
        .set_formats_probe(SharedString::from(summary));
    Ok(())
}

thread_local! {
    /// The type as it was when the editing type sidebar opened (`SHL.RAL.250.207`):
    /// Cancel puts its layout and Description switch back.
    static TYPE_DRAFT: std::cell::RefCell<Option<TypeDraft>> = const { std::cell::RefCell::new(None) };
    /// Properties panel section lists (`SHL.RAL.340`), draft until Save.
    static TYPE_PROPERTY_DRAFT: std::cell::RefCell<Option<TypePropertyDraft>> =
        const { std::cell::RefCell::new(None) };
}

/// Put a property at the end of the open editing sidebar's Properties panel
/// draft. The sidebar is open over the window or beside an object; false when it
/// is neither, so the caller writes to the type itself.
fn append_to_type_draft(window: &CentralShell, property_id: &str) -> bool {
    let showing = window.global::<SchemaUiBridge>().get_type_editor_open()
        || window
            .global::<crate::CentralUiBridge>()
            .get_right_sidebar_mode()
            .as_str()
            == "edit-type";
    showing
        && TYPE_PROPERTY_DRAFT.with(|slot| {
            slot.borrow_mut()
                .as_mut()
                .map(|draft| draft.append_to_panel(property_id))
                .is_some()
        })
}

fn property_rows_from_ids(
    vault: &VaultManager,
    ids: &[String],
    section: &str,
) -> Vec<UiTypePropertyRow> {
    ids.iter()
        .filter_map(|id| {
            let doc = vault.get_object(id).ok().flatten()?;
            Some(UiTypePropertyRow {
                id: SharedString::from(id.as_str()),
                key: SharedString::from(property_key_of(&doc).unwrap_or_default()),
                name: SharedString::from(property_name_of(&doc)),
                format: SharedString::from(format_token(&property_format_of(&doc))),
                section: SharedString::from(section),
            })
        })
        .collect()
}

fn property_keys_csv(rows: &[UiTypePropertyRow]) -> String {
    rows.iter()
        .map(|row| row.key.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

fn section_slug(section: PropertySection) -> &'static str {
    match section {
        PropertySection::Header => "header",
        PropertySection::Panel => "panel",
        PropertySection::Hidden => "hidden",
    }
}

fn parse_type_edit_section(slug: &str) -> PropertySection {
    match slug {
        "header" => PropertySection::Header,
        "hidden" => PropertySection::Hidden,
        _ => PropertySection::Panel,
    }
}

fn project_type_property_draft(
    window: &CentralShell,
    vault: &VaultManager,
) -> Result<(), VaultError> {
    let bridge = window.global::<SchemaUiBridge>();
    let type_id = bridge.get_type_edit_id().to_string();
    if type_id.is_empty() {
        return Ok(());
    }
    let draft = match TYPE_PROPERTY_DRAFT.with(|slot| slot.borrow().clone()) {
        Some(draft) => draft,
        None => TypePropertyDraft::load(vault, &type_id)?,
    };
    let header_rows = property_rows_from_ids(vault, &draft.header, "header");
    let panel_rows = property_rows_from_ids(vault, &draft.panel, "panel");
    let hidden_rows = property_rows_from_ids(vault, &draft.hidden, "hidden");
    let doc = vault
        .get_object(&type_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(type_id.clone()))?;
    let type_key = type_key_of(&doc).unwrap_or_default();
    let space_id = doc.space_id.clone();
    let found_keys = vault.found_property_keys_for_type(&space_id, &type_key)?;
    let found_rows: Vec<UiTypePropertyRow> = found_keys
        .iter()
        // One already added to the draft has left the list, saved or not.
        .filter(|key| {
            !matches!(
                vault.property_object_by_key(&space_id, key),
                Ok(Some(prop)) if draft.locate(&prop.id).is_some()
            )
        })
        .map(|key| {
            if let Ok(Some(prop)) = vault.property_object_by_key(&space_id, key) {
                UiTypePropertyRow {
                    id: SharedString::from(prop.id.as_str()),
                    key: SharedString::from(key.as_str()),
                    name: SharedString::from(property_name_of(&prop)),
                    format: SharedString::from(format_token(&property_format_of(&prop))),
                    section: SharedString::from("found"),
                }
            } else {
                UiTypePropertyRow {
                    id: SharedString::from(key.as_str()),
                    key: SharedString::from(key.as_str()),
                    name: SharedString::from(key.as_str()),
                    format: SharedString::from("text"),
                    section: SharedString::from("found"),
                }
            }
        })
        .collect();
    let panel_value = format!(
        "sections:header,panel,hidden{}",
        if found_rows.is_empty() { "" } else { ",found" }
    );
    bridge.set_type_edit_properties_frame_value(SharedString::from(panel_value));
    bridge.set_type_edit_header_property_rows(model_rows(header_rows.clone()));
    bridge.set_type_edit_panel_property_rows(model_rows(panel_rows.clone()));
    bridge.set_type_edit_hidden_property_rows(model_rows(hidden_rows.clone()));
    bridge.set_type_edit_found_property_rows(model_rows(found_rows.clone()));
    bridge.set_type_edit_header_properties_value(SharedString::from(format!(
        "header:{}",
        property_keys_csv(&header_rows)
    )));
    bridge.set_type_edit_panel_properties_value(SharedString::from(format!(
        "panel:{}",
        property_keys_csv(&panel_rows)
    )));
    bridge.set_type_edit_hidden_properties_value(SharedString::from(format!(
        "hidden:{}",
        property_keys_csv(&hidden_rows)
    )));
    bridge.set_type_edit_found_properties_value(SharedString::from(format!(
        "found:{}",
        property_keys_csv(&found_rows)
    )));
    bridge.set_type_edit_show_found_properties(!found_rows.is_empty());
    let header_preview: Vec<UiPreviewProperty> = header_rows
        .iter()
        .map(|row| UiPreviewProperty {
            name: row.name.clone(),
            format: row.format.clone(),
        })
        .collect();
    bridge.set_type_edit_header_properties(model_rows(header_preview));
    Ok(())
}

/// Load the type into the editing type sidebar and keep a draft snapshot of it.
fn load_type_editor(
    window: &CentralShell,
    vault: &VaultManager,
    type_id: &str,
) -> Result<(), VaultError> {
    let doc = vault
        .get_object(type_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(type_id.into()))?;
    let bridge = window.global::<SchemaUiBridge>();
    bridge.set_type_edit_id(SharedString::from(type_id));
    bridge.set_selected_type_id(SharedString::from(type_id));
    bridge.set_type_edit_error(SharedString::new());
    project_type_editor(window, vault, &doc)?;
    let draft = TypeDraft::load(vault, type_id)?;
    TYPE_DRAFT.with(|slot| *slot.borrow_mut() = Some(draft));
    let prop_draft = TypePropertyDraft::load(vault, type_id)?;
    TYPE_PROPERTY_DRAFT.with(|slot| *slot.borrow_mut() = Some(prop_draft));
    project_type_property_draft(window, vault)?;
    Ok(())
}

/// SHL.RAL.250.001 — Edit from the Types panel or space settings: the editing type
/// sidebar with its layout preview, over the window.
fn open_type_editor(
    window: &CentralShell,
    vault: &VaultManager,
    type_id: &str,
) -> Result<(), VaultError> {
    load_type_editor(window, vault, type_id)?;
    window.global::<SchemaUiBridge>().set_type_editor_open(true);
    Ok(())
}

/// SHL.RAL.250.001 — Edit type from the object properties sidebar: the same sidebar
/// in the right sidebar frame, in place of the properties sidebar.
fn open_type_editor_beside(
    window: &CentralShell,
    vault: &VaultManager,
    type_id: &str,
) -> Result<(), VaultError> {
    load_type_editor(window, vault, type_id)?;
    let shell = window.global::<crate::CentralUiBridge>();
    shell.set_object_properties_open(true);
    shell.set_right_sidebar_mode(SharedString::from("edit-type"));
    Ok(())
}

/// Hide the full-screen Type Editor canvas only (`TypeEditorScreen`); keep the editing
/// type sidebar and its drafts.
fn hide_full_screen_type_editor(window: &CentralShell) {
    window
        .global::<SchemaUiBridge>()
        .set_type_editor_open(false);
}

/// Close the editing type sidebar wherever it shows and drop the draft.
fn close_type_editor(window: &CentralShell) {
    let bridge = window.global::<SchemaUiBridge>();
    bridge.set_type_editor_open(false);
    bridge.set_type_leave_open(false);
    bridge.set_type_edit_error(SharedString::new());
    let shell = window.global::<crate::CentralUiBridge>();
    if shell.get_right_sidebar_mode().as_str() == "edit-type" {
        shell.set_right_sidebar_mode(SharedString::from("properties"));
    }
    TYPE_DRAFT.with(|slot| *slot.borrow_mut() = None);
    TYPE_PROPERTY_DRAFT.with(|slot| *slot.borrow_mut() = None);
    bridge.set_type_edit_property_drag_armed(SharedString::new());
    bridge.set_type_edit_property_drag_from(SharedString::new());
}

/// Redraw the open object's header settings and type name when it is of `type_id`.
fn refresh_open_object(
    window: &CentralShell,
    vault: &VaultManager,
    type_id: &str,
) -> Result<(), VaultError> {
    let shell = window.global::<crate::CentralUiBridge>();
    if shell.get_active_object_type_id().as_str() != type_id {
        return Ok(());
    }
    let settings = vault.type_layout_settings(type_id)?;
    shell.set_editor_header_position(SharedString::from(settings.header_position.slug()));
    shell.set_editor_properties_view(SharedString::from(match settings.properties_view {
        db_core::PropertiesViewMode::List => "list",
        _ => "line",
    }));
    shell.set_editor_full_width(settings.full_width);
    shell.set_editor_description_visible(vault.type_description_visible(type_id)?);
    if let Some(doc) = vault.get_object(type_id)? {
        let mut active = shell.get_active_object();
        active.type_name = SharedString::from(type_name(&doc));
        shell.set_active_object(active);
    }
    Ok(())
}

/// SHL.RAL.250.207 Save: apply the names typed in the sidebar. On an error the
/// message shows, the sidebar stays open and its fields keep what was typed.
fn save_type_draft(
    window: &CentralShell,
    vault: &VaultManager,
    name: &str,
    plural: &str,
) -> Result<(), VaultError> {
    let bridge = window.global::<SchemaUiBridge>();
    let id = bridge.get_type_edit_id().to_string();
    let draft = match TYPE_DRAFT.with(|slot| slot.borrow().clone()) {
        Some(draft) if draft.type_id == id => draft,
        _ => TypeDraft::load(vault, &id)?,
    };
    let default_pick = bridge.get_type_edit_default_template().to_string();
    let intents = match draft.save_intents(name, plural) {
        Ok(mut intents) => {
            intents.extend(draft.default_template_intent(&default_pick));
            if let Some(prop_draft) = TYPE_PROPERTY_DRAFT.with(|slot| slot.borrow().clone()) {
                intents.extend(prop_draft.save_intents(&id));
            }
            intents
        }
        Err(message) => {
            bridge.set_type_edit_error(SharedString::from(message));
            return Ok(());
        }
    };
    if let Err(err) = apply_in_order(vault, &intents) {
        bridge.set_type_edit_error(SharedString::from(err.to_string()));
        return Ok(());
    }
    close_type_editor(window);
    refresh_open_object(window, vault, &id)?;
    if let Some(doc) = vault.get_object(&id)? {
        project_type_editor(window, vault, &doc)?;
    }
    project(window, vault)
}

/// SHL.RAL.250.207 Cancel (also × and a click outside): put back what the Layout
/// panel and Description switch changed, and close.
fn cancel_type_draft(window: &CentralShell, vault: &VaultManager) -> Result<(), VaultError> {
    let draft = TYPE_DRAFT.with(|slot| slot.borrow().clone());
    close_type_editor(window);
    if let Some(draft) = draft {
        apply_in_order(vault, &draft.revert_intents())?;
        if let Some(mut prop_draft) = TYPE_PROPERTY_DRAFT.with(|slot| slot.borrow().clone()) {
            prop_draft.revert();
            TYPE_PROPERTY_DRAFT.with(|slot| *slot.borrow_mut() = Some(prop_draft));
        }
        refresh_open_object(window, vault, &draft.type_id)?;
        if let Some(doc) = vault.get_object(&draft.type_id)? {
            project_type_editor(window, vault, &doc)?;
        }
    }
    Ok(())
}

/// SHL.RAL.250.207 — leaving without Save or Cancel. Asks first when Save would
/// change something, and otherwise closes as Cancel does.
fn leave_type_draft(
    window: &CentralShell,
    vault: &VaultManager,
    name: &str,
    plural: &str,
) -> Result<(), VaultError> {
    let bridge = window.global::<SchemaUiBridge>();
    let id = bridge.get_type_edit_id().to_string();
    let default_pick = bridge.get_type_edit_default_template().to_string();
    let properties_changed = TYPE_PROPERTY_DRAFT.with(|slot| {
        slot.borrow()
            .as_ref()
            .is_some_and(|draft| !draft.save_intents(&id).is_empty())
    });
    let unsaved = match TYPE_DRAFT.with(|slot| slot.borrow().clone()) {
        Some(draft) if draft.type_id == id => {
            properties_changed || draft.is_dirty(vault, name, plural, &default_pick)?
        }
        _ => false,
    };
    if unsaved {
        bridge.set_type_leave_open(true);
        return Ok(());
    }
    cancel_type_draft(window, vault)
}

fn includes_time(vault: &VaultManager, doc: &db_core::ObjectDoc) -> Result<bool, VaultError> {
    Ok(vault
        .library_record_from_property_object(doc)?
        .date_includes_time)
}

/// The Property options panel (`SHL.RAL.260.001`) for one property.
fn open_property_options(
    window: &CentralShell,
    vault: &VaultManager,
    property_id: &str,
) -> Result<(), VaultError> {
    let doc = vault
        .get_object(property_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(property_id.into()))?;
    let bridge = window.global::<SchemaUiBridge>();
    bridge.set_property_edit_id(SharedString::from(property_id));
    project_property_editor(window, vault, &doc)?;
    if bridge.get_property_edit_has_options() {
        load_options(window, vault, property_id)?;
    }
    bridge.set_property_editor_open(true);
    Ok(())
}

fn open_property_editor(
    window: &CentralShell,
    vault: &VaultManager,
    property_id: &str,
) -> Result<(), VaultError> {
    let doc = vault
        .get_object(property_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(property_id.into()))?;
    let bridge = window.global::<SchemaUiBridge>();
    // From space settings, open the property detail sidebar (CVS.SCM.230.101).
    if bridge.get_space_settings_open() {
        return open_property_options(window, vault, property_id);
    }
    bridge.set_editing_property(true);
    bridge.set_selected_property_id(SharedString::from(property_id));
    bridge.set_property_dialog_name(SharedString::from(property_name_of(&doc)));
    bridge.set_property_dialog_format(SharedString::from(format_token(&property_format_of(&doc))));
    bridge.set_property_dialog_include_time(includes_time(vault, &doc)?);
    bridge.set_property_dialog_open(true);
    if matches!(
        property_format_of(&doc),
        PropertyFormat::Select | PropertyFormat::MultiSelect
    ) {
        open_option_editor(window, vault, property_id)?;
    }
    Ok(())
}

/// Puts a property's options on the bridge. The option editor stays as it was.
fn load_options(
    window: &CentralShell,
    vault: &VaultManager,
    property_id: &str,
) -> Result<(), VaultError> {
    let doc = vault
        .get_object(property_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(property_id.into()))?;
    let options = vault.option_objects(property_id)?;
    let rows: Vec<UiSchemaOption> = options
        .iter()
        .enumerate()
        .map(|(index, opt)| UiSchemaOption {
            id: SharedString::from(opt.id.as_str()),
            name: SharedString::from(option_name(opt)),
            color: SharedString::from(option_color(opt)),
            order_index: index as i32,
        })
        .collect();
    let summary = rows
        .iter()
        .map(|row| row.name.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let bridge = window.global::<SchemaUiBridge>();
    bridge.set_option_property_id(SharedString::from(property_id));
    bridge.set_option_property_name(SharedString::from(property_name_of(&doc)));
    // Keeps the rows, and the keyboard's place among them, while the list is the same length.
    bridge.set_options(crate::sync_rows(bridge.get_options(), rows, |_, _| true));
    bridge.set_options_summary(SharedString::from(summary));
    Ok(())
}

fn open_option_editor(
    window: &CentralShell,
    vault: &VaultManager,
    property_id: &str,
) -> Result<(), VaultError> {
    load_options(window, vault, property_id)?;
    window
        .global::<SchemaUiBridge>()
        .set_option_editor_open(true);
    Ok(())
}

/// Moves one option by `rows` places (up is negative) and saves the order.
fn move_option(
    window: &CentralShell,
    vault: &VaultManager,
    option_id: &str,
    rows: i32,
) -> Result<(), VaultError> {
    let property_id = window
        .global::<SchemaUiBridge>()
        .get_option_property_id()
        .to_string();
    let mut ordered: Vec<String> = vault
        .option_objects(&property_id)?
        .into_iter()
        .map(|option| option.id)
        .collect();
    let Some(from) = ordered.iter().position(|id| id == option_id) else {
        return Ok(());
    };
    let to = (from as i32 + rows).clamp(0, ordered.len() as i32 - 1) as usize;
    if to == from {
        return Ok(());
    }
    let moved = ordered.remove(from);
    ordered.insert(to, moved);
    apply_schema_intent(
        vault,
        &SchemaIntent::ReorderOptions {
            property_id: property_id.clone(),
            ordered,
        },
    )?;
    load_options(window, vault, &property_id)?;
    refresh_schema_page(window);
    Ok(())
}

/// The canvas reads a type's or a property's page again after a change made here.
fn refresh_schema_page(window: &CentralShell) {
    let shell = window.global::<crate::CentralUiBridge>();
    let views = window.global::<crate::ViewsUiBridge>();
    if !views.get_page_kind().is_empty() && shell.get_active_view_mode() == "query_view" {
        shell.invoke_open_schema_page(views.get_owner_id());
    }
}

/// SHL.RAL.230.002 — one property's page: every object that has it, with Property
/// options on the right.
fn open_property_page(
    window: &CentralShell,
    vault: &VaultManager,
    property_id: &str,
) -> Result<(), VaultError> {
    open_property_options(window, vault, property_id)?;
    let bridge = window.global::<SchemaUiBridge>();
    bridge.set_space_settings_open(false);
    bridge.set_catalog_open(SharedString::new());
    bridge.set_property_page_id(SharedString::from(property_id));
    let shell = window.global::<crate::CentralUiBridge>();
    shell.set_settings_modal_open(false);
    shell.invoke_open_schema_page(SharedString::from(property_id));
    Ok(())
}

pub(crate) fn project(window: &CentralShell, vault: &VaultManager) -> Result<(), VaultError> {
    let space_id = active_space(window);
    let bridge = window.global::<SchemaUiBridge>();
    bridge.set_space_id(SharedString::from(space_id.as_str()));
    let type_rows = content_model_type_rows(vault, &space_id)?;
    let prop_rows = content_model_property_rows(vault, &space_id)?;
    crate::schema_catalog::project_catalog(window, &type_rows, &prop_rows);

    let installed: Vec<String> = type_rows
        .iter()
        .filter(|row| !row.binned)
        .map(|row| row.name.clone())
        .collect();
    let hidden: Vec<String> = type_rows
        .iter()
        .filter(|row| row.binned)
        .map(|row| row.name.clone())
        .collect();
    bridge.set_types_summary(SharedString::from(format!(
        "installed:[{}]|hidden:[{}]",
        installed.join(","),
        hidden.join(",")
    )));

    // Prefer a user select property with options (property library screen).
    let mut library_rows = vault.list_library_properties(&space_id, false)?;
    library_rows.retain(|row| {
        if row.options.is_empty() {
            return false;
        }
        vault
            .property_object_by_key(&space_id, &row.key)
            .ok()
            .flatten()
            .map(|doc| {
                // Skip System and shipped (default-flag) properties so the
                // summary follows one the person made.
                !doc.public_properties
                    .get("is_system")
                    .and_then(db_core::PropertyValue::as_bool)
                    .unwrap_or(false)
                    && !db_core::schema_tier::is_shipped_default(&doc)
            })
            .unwrap_or(true)
    });
    library_rows.sort_by(|left, right| left.key.cmp(&right.key));
    if let Some(record) = library_rows.first() {
        let mut options = record.options.clone();
        options.sort_by(|a, b| a.name.cmp(&b.name));
        let option_text = options
            .iter()
            .map(|o| format!("{}#{}", o.name, o.color_token))
            .collect::<Vec<_>>()
            .join(",");
        let objects = vault
            .objects_using_property(&space_id, &record.key, &QueryCapability::owner())?
            .into_iter()
            .map(|doc| doc.title().to_string())
            .collect::<Vec<_>>()
            .join(",");
        let mut object_props = vault.list_library_properties(&space_id, false)?;
        object_props.retain(|row| row.format == PropertyFormat::Objects);
        object_props.sort_by(|left, right| left.name.cmp(&right.name));
        let object_prop_text = object_props
            .iter()
            .map(|row| {
                let types = if row.allowed_type_keys.is_empty() {
                    "any".to_string()
                } else {
                    row.allowed_type_keys
                        .iter()
                        .map(|key| {
                            key.rsplit("-type-")
                                .next()
                                .unwrap_or(key.as_str())
                                .to_string()
                        })
                        .collect::<Vec<_>>()
                        .join(",")
                };
                format!("{}#{types}", row.name)
            })
            .collect::<Vec<_>>()
            .join(",");
        let object_suffix = if object_prop_text.is_empty() {
            String::new()
        } else {
            format!("|object-props:{object_prop_text}")
        };
        bridge.set_properties_summary(SharedString::from(format!(
            "format:{}|options:{}|types:{}|objects:{}|refreshed:true{object_suffix}",
            format_token(&record.format),
            option_text,
            record.used_by_types.join(","),
            objects
        )));
    }

    let usage = prop_rows
        .iter()
        .map(|row| {
            let count = vault
                .property_usage(&row.id)
                .map(|u| u.object_count)
                .unwrap_or(row.object_count as usize);
            format!("{}:{count}", row.detail)
        })
        .collect::<Vec<_>>()
        .join("|");
    bridge.set_usage_summary(SharedString::from(usage));

    let default_type = vault.space_default_type(&space_id)?;
    let default_key = default_type.canonical_name();
    let default_fallback_id = format!("{space_id}-type-{default_key}");
    let default_row = type_rows.iter().find(|row| {
        row.id == default_fallback_id || row.detail.split(" · ").next() == Some(default_key)
    });
    bridge.set_default_type_id(SharedString::from(
        default_row
            .map(|row| row.id.as_str())
            .unwrap_or(default_fallback_id.as_str()),
    ));
    bridge.set_default_type_label(SharedString::from(
        default_row
            .map(|row| row.name.as_str())
            .unwrap_or_else(|| default_type.display_name()),
    ));

    bridge.set_content_types(model_rows(
        type_rows
            .into_iter()
            .map(|row| UiContentModelRow {
                id: SharedString::from(row.id),
                name: SharedString::from(row.name),
                detail: SharedString::from(row.detail),
                object_count: row.object_count,
                usage: SharedString::from(row.usage),
                binned: row.binned,
                format: SharedString::from(row.format),
                tier: SharedString::from(row.tier),
            })
            .collect(),
    ));
    bridge.set_content_properties(model_rows(
        prop_rows
            .into_iter()
            .map(|row| UiContentModelRow {
                id: SharedString::from(row.id),
                name: SharedString::from(row.name),
                detail: SharedString::from(row.detail),
                object_count: row.object_count,
                usage: SharedString::from(row.usage),
                binned: row.binned,
                format: SharedString::from(row.format),
                tier: SharedString::from(row.tier),
            })
            .collect(),
    ));

    let type_id = bridge.get_selected_type_id().to_string();
    if !type_id.is_empty() {
        if let Some(type_doc) = vault.get_object(&type_id)? {
            let to_row = |id: String, section: &str| -> Option<UiTypePropertyRow> {
                let doc = vault.get_object(&id).ok().flatten()?;
                Some(UiTypePropertyRow {
                    id: SharedString::from(doc.id.as_str()),
                    key: SharedString::from(property_key_of(&doc).unwrap_or_default()),
                    name: SharedString::from(property_name_of(&doc)),
                    format: SharedString::from(format_token(&property_format_of(&doc))),
                    section: SharedString::from(section),
                })
            };
            bridge.set_header_properties(model_rows(
                type_featured_properties(&type_doc)
                    .into_iter()
                    .filter_map(|id| to_row(id, "header"))
                    .collect(),
            ));
            bridge.set_panel_properties(model_rows(
                type_panel_properties(&type_doc)
                    .into_iter()
                    .filter_map(|id| to_row(id, "panel"))
                    .collect(),
            ));
            bridge.set_hidden_properties(model_rows(
                read_id_list_prop(&type_doc, "hidden_properties")
                    .into_iter()
                    .filter_map(|id| to_row(id, "hidden"))
                    .collect(),
            ));

            let attached: std::collections::BTreeSet<String> = type_featured_properties(&type_doc)
                .into_iter()
                .chain(type_panel_properties(&type_doc))
                .chain(read_id_list_prop(&type_doc, "hidden_properties"))
                .collect();
            bridge.set_picker_properties(model_rows(
                vault
                    .property_objects(&space_id)?
                    .into_iter()
                    .filter(|doc| !attached.contains(&doc.id))
                    .map(|doc| UiTypePropertyRow {
                        id: SharedString::from(doc.id.as_str()),
                        key: SharedString::from(property_key_of(&doc).unwrap_or_default()),
                        name: SharedString::from(property_name_of(&doc)),
                        format: SharedString::from(format_token(&property_format_of(&doc))),
                        section: SharedString::from("picker"),
                    })
                    .collect(),
            ));

            let type_key = type_key_of(&type_doc).unwrap_or_default();
            let templates =
                vault.list_type_templates(&space_id, &type_key, &QueryCapability::owner())?;
            bridge.set_type_templates(model_rows(
                templates
                    .into_iter()
                    .map(|doc| UiTemplateCard {
                        id: SharedString::from(doc.id.as_str()),
                        name: SharedString::from(doc.title()),
                        target_type: SharedString::from(type_key.as_str()),
                        block_preview: SharedString::from(ui_bridge::template_card_preview(&doc)),
                    })
                    .collect(),
            ));
        }
    }
    refresh_schema_page(window);
    Ok(())
}

fn tier_locked(doc: &db_core::ObjectDoc) -> bool {
    db_core::schema_tier::schema_tier(doc) == Some(db_core::schema_tier::SchemaTier::System)
}

/// Save the Layout panel's settings for the type in the editing-type sidebar
/// (`SHL.RAL.320.206`-`204`) and redraw the sidebar, its preview and, when it is of
/// this type, the open object's header.
fn save_type_layout(
    window: &CentralShell,
    vault: &VaultManager,
    layout: &str,
    header: &str,
    view: &str,
    full_width: bool,
) -> Result<(), VaultError> {
    let bridge = window.global::<SchemaUiBridge>();
    let id = bridge.get_type_edit_id().to_string();
    apply_schema_intent(
        vault,
        &SchemaIntent::SetTypeLayout {
            type_id: id.clone(),
            layout: db_core::model::values::object_layout_from_slug(layout),
            header_position: db_core::HeaderPosition::from_slug(header)
                .unwrap_or(db_core::HeaderPosition::Left),
            properties_view: db_core::PropertiesViewMode::from_slug(view)
                .unwrap_or(db_core::PropertiesViewMode::Line),
            full_width,
        },
    )?;
    let doc = vault
        .get_object(&id)?
        .ok_or_else(|| VaultError::ObjectNotFound(id.clone()))?;
    project_type_editor(window, vault, &doc)?;
    refresh_open_object(window, vault, &id)
}

fn project_type_editor(
    window: &CentralShell,
    vault: &VaultManager,
    doc: &db_core::ObjectDoc,
) -> Result<(), VaultError> {
    let bridge = window.global::<SchemaUiBridge>();
    let settings = vault.type_layout_settings(&doc.id)?;
    let default_type = vault.space_default_type(&doc.space_id)?;
    let is_default = type_key_of(doc).as_deref() == Some(default_type.canonical_name());
    let icon = doc
        .public_properties
        .get("icon")
        .and_then(PropertyValue::as_text)
        .filter(|s| !s.is_empty())
        .unwrap_or("note");
    bridge.set_type_edit_locked(tier_locked(doc));
    bridge.set_type_edit_is_default(is_default);
    bridge.set_type_edit_icon(SharedString::from(icon));
    bridge.set_type_edit_error(SharedString::from(""));
    bridge.set_type_edit_name(SharedString::from(type_name(doc)));
    bridge.set_type_edit_plural(SharedString::from(db_core::model::type_plural_name(doc)));
    bridge.set_type_edit_layout(SharedString::from(
        db_core::model::values::object_layout_slug(&settings.layout),
    ));
    bridge.set_type_edit_header_position(SharedString::from(settings.header_position.slug()));
    bridge.set_type_edit_properties_view(SharedString::from(settings.properties_view.slug()));
    bridge.set_type_edit_full_width(settings.full_width);
    bridge.set_type_edit_description_visible(vault.type_description_visible(&doc.id)?);
    bridge.set_type_edit_default_template(SharedString::from(
        doc.public_properties
            .get("default_template_id")
            .and_then(PropertyValue::as_text)
            .unwrap_or_default(),
    ));
    project_type_templates(window, vault, doc)?;
    project_type_property_draft(window, vault)
}

/// SHL.RAL.330.101 — the Templates panel's cards: the type's templates in title
/// order, each with the start of its body.
fn project_type_templates(
    window: &CentralShell,
    vault: &VaultManager,
    doc: &db_core::ObjectDoc,
) -> Result<(), VaultError> {
    let space_id = active_space(window);
    let bridge = window.global::<SchemaUiBridge>();
    let type_key = type_key_of(doc).unwrap_or_default();
    let templates = vault.list_type_templates(&space_id, &type_key, &QueryCapability::owner())?;
    let ids: Vec<&str> = templates.iter().map(|t| t.id.as_str()).collect();
    bridge.set_type_edit_template_ids(SharedString::from(ids.join(",")));
    bridge.set_type_edit_templates(model_rows(
        templates
            .iter()
            .map(|t| UiTemplateCard {
                id: SharedString::from(t.id.as_str()),
                name: SharedString::from(t.title()),
                target_type: SharedString::from(type_key.as_str()),
                block_preview: SharedString::from(ui_bridge::template_card_preview(t)),
            })
            .collect(),
    ));
    Ok(())
}

/// SHL.RAL.330.201 — plus: a "New ‹type›" template, opened in Zone 4 while the
/// editing type sidebar and its draft stay open. It is the default only when the
/// type had no template yet.
fn add_type_template(window: &CentralShell, vault: &VaultManager) -> Result<String, VaultError> {
    let bridge = window.global::<SchemaUiBridge>();
    let type_id = bridge.get_type_edit_id().to_string();
    let doc = vault
        .get_object(&type_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(type_id.clone()))?;
    let type_key = type_key_of(&doc).unwrap_or_default();
    let space_id = active_space(window);
    let first = vault
        .list_type_templates(&space_id, &type_key, &QueryCapability::owner())?
        .is_empty();
    let title = format!("New {}", type_name(&doc));
    let made =
        vault.create_type_template(&space_id, &type_key, &title, Default::default(), first)?;
    if first {
        // Made default at once: the draft and the panel start from it.
        TYPE_DRAFT.with(|slot| {
            if let Some(draft) = slot.borrow_mut().as_mut() {
                if draft.type_id == type_id {
                    draft.default_template_id = Some(made.id.clone());
                }
            }
        });
        bridge.set_type_edit_default_template(SharedString::from(made.id.as_str()));
    }
    let doc = vault.get_object(&type_id)?.unwrap_or(doc);
    project_type_templates(window, vault, &doc)?;
    Ok(made.id)
}

/// SHL.RAL.330.101 — open a template in Zone 4; the right sidebar keeps the editing
/// type sidebar. Called with the vault unlocked: opening an object reads it.
fn open_template(window: &CentralShell, template_id: &str) {
    hide_full_screen_type_editor(window);
    let schema = window.global::<SchemaUiBridge>();
    if schema.get_space_settings_open() {
        schema.set_space_settings_open(false);
    }
    let shell = window.global::<crate::CentralUiBridge>();
    let mode = shell.get_right_sidebar_mode();
    shell.invoke_open_object(SharedString::from(template_id));
    shell.set_right_sidebar_mode(mode);
}

fn project_property_editor(
    window: &CentralShell,
    vault: &VaultManager,
    doc: &db_core::ObjectDoc,
) -> Result<(), VaultError> {
    let bridge = window.global::<SchemaUiBridge>();
    let format = property_format_of(doc);
    bridge.set_property_edit_locked(tier_locked(doc));
    bridge.set_property_edit_error(SharedString::from(""));
    bridge.set_property_edit_name(SharedString::from(property_name_of(doc)));
    bridge.set_property_edit_format(SharedString::from(format_token(&format)));
    bridge.set_property_edit_include_time(includes_time(vault, doc)?);
    bridge.set_property_edit_has_options(matches!(
        format,
        PropertyFormat::Select | PropertyFormat::MultiSelect
    ));
    let usage = vault.property_usage(&doc.id)?;
    let types: Vec<String> = usage
        .type_ids
        .iter()
        .filter_map(|id| vault.get_object(id).ok().flatten())
        .map(|t| type_name(&t))
        .collect();
    bridge.set_property_edit_usage(SharedString::from(format!(
        "{} objects · types: {}",
        usage.object_count,
        if types.is_empty() {
            "none".to_string()
        } else {
            types.join(", ")
        }
    )));
    Ok(())
}

/// Callbacks for the editing-type sidebar and the property detail sidebar.
fn wire_edit_sidebars(window: &CentralShell, vault: &Arc<Mutex<VaultManager>>) {
    fn with(
        weak: &slint::Weak<CentralShell>,
        vault: &Arc<Mutex<VaultManager>>,
        body: impl FnOnce(&CentralShell, &VaultManager) -> Result<(), VaultError>,
    ) {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let vault = vault.lock().expect("schema vault");
        if let Err(err) = body(&window, &vault) {
            tracing::warn!("edit sidebar: {err}");
            let bridge = window.global::<SchemaUiBridge>();
            if bridge.get_type_editor_open() {
                bridge.set_type_edit_error(SharedString::from(err.to_string()));
            }
            if bridge.get_property_editor_open() {
                bridge.set_property_edit_error(SharedString::from(err.to_string()));
            }
        }
    }
    let bridge = window.global::<SchemaUiBridge>();
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_save(move |name, plural| {
            with(&weak, &vault, |window, vault| {
                save_type_draft(window, vault, name.as_str(), plural.as_str())
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_add_template(move || {
            let mut made = None;
            with(&weak, &vault, |window, vault| {
                made = Some(add_type_template(window, vault)?);
                Ok(())
            });
            if let (Some(id), Some(window)) = (made, weak.upgrade()) {
                open_template(&window, &id);
            }
        });
    }
    {
        let weak = window.as_weak();
        bridge.on_type_edit_open_template(move |id| {
            if let Some(window) = weak.upgrade() {
                open_template(&window, id.as_str());
            }
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_cancel(move || {
            with(&weak, &vault, cancel_type_draft);
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_leave(move |name, plural| {
            with(&weak, &vault, |window, vault| {
                leave_type_draft(window, vault, name.as_str(), plural.as_str())
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_edit_type_beside(move |id| {
            with(&weak, &vault, |window, vault| {
                open_type_editor_beside(window, vault, id.as_str())
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_set_icon(move |icon| {
            with(&weak, &vault, |window, vault| {
                let bridge = window.global::<SchemaUiBridge>();
                let id = bridge.get_type_edit_id().to_string();
                let doc = vault.set_type_icon(&id, icon.as_str())?;
                project_type_editor(window, vault, &doc)?;
                project(window, vault)
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_delete(move || {
            with(&weak, &vault, |window, vault| {
                let bridge = window.global::<SchemaUiBridge>();
                let id = bridge.get_type_edit_id().to_string();
                let doc = vault
                    .get_object(&id)?
                    .ok_or_else(|| VaultError::ObjectNotFound(id.clone()))?;
                bridge.set_type_delete_id(SharedString::from(id));
                bridge.set_type_delete_name(SharedString::from(type_name(&doc)));
                bridge.set_type_delete_open(true);
                Ok(())
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_set_layout(move |layout, header, view, full_width| {
            with(&weak, &vault, |window, vault| {
                save_type_layout(
                    window,
                    vault,
                    layout.as_str(),
                    header.as_str(),
                    view.as_str(),
                    full_width,
                )
            });
        });
    }
    {
        // SHL.RAL.320.205 (proposed, #198) — Description switch. Applies to every
        // object of the type; an open object of that type updates in place.
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_set_description_visible(move |visible| {
            with(&weak, &vault, |window, vault| {
                let bridge = window.global::<SchemaUiBridge>();
                let id = bridge.get_type_edit_id().to_string();
                vault.set_type_description_visible(&id, visible)?;
                let shell = window.global::<crate::CentralUiBridge>();
                if shell.get_active_object_type_id().as_str() == id {
                    shell.set_editor_description_visible(visible);
                }
                let doc = vault
                    .get_object(&id)?
                    .ok_or_else(|| VaultError::ObjectNotFound(id.clone()))?;
                project_type_editor(window, vault, &doc)
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_property_edit_rename(move |name| {
            with(&weak, &vault, |window, vault| {
                let bridge = window.global::<SchemaUiBridge>();
                let id = bridge.get_property_edit_id().to_string();
                let doc = vault.rename_property_object(&id, name.as_str())?;
                project_property_editor(window, vault, &doc)?;
                project(window, vault)
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_property_duplicate(move |id| {
            with(&weak, &vault, |window, vault| {
                let copy = ui_bridge::duplicate_property(vault, &id)?;
                project(window, vault)?;
                open_property_page(window, vault, &copy)
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_property_edit_set_include_time(move |on| {
            with(&weak, &vault, |window, vault| {
                let bridge = window.global::<SchemaUiBridge>();
                let id = bridge.get_property_edit_id().to_string();
                let doc = vault.set_property_date_includes_time(&id, on)?;
                project_property_editor(window, vault, &doc)?;
                project(window, vault)
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_property_edit_cycle_format(move || {
            with(&weak, &vault, |window, vault| {
                let bridge = window.global::<SchemaUiBridge>();
                let id = bridge.get_property_edit_id().to_string();
                let current = bridge.get_property_edit_format().to_string();
                let idx = FORMAT_CYCLE
                    .iter()
                    .position(|token| *token == current)
                    .map(|i| (i + 1) % FORMAT_CYCLE.len())
                    .unwrap_or(0);
                vault.set_property_object_format(&id, &parse_format_token(FORMAT_CYCLE[idx]))?;
                let doc = vault
                    .get_object(&id)?
                    .ok_or_else(|| VaultError::ObjectNotFound(id.clone()))?;
                project_property_editor(window, vault, &doc)?;
                project(window, vault)
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_property_edit_delete(move || {
            with(&weak, &vault, |window, vault| {
                let bridge = window.global::<SchemaUiBridge>();
                let id = bridge.get_property_edit_id().to_string();
                let doc = vault
                    .get_object(&id)?
                    .ok_or_else(|| VaultError::ObjectNotFound(id.clone()))?;
                bridge.set_property_delete_id(SharedString::from(id));
                bridge.set_property_delete_name(SharedString::from(property_name_of(&doc)));
                bridge.set_property_delete_open(true);
                Ok(())
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_property_delete_confirm(move || {
            with(&weak, &vault, |window, vault| {
                let bridge = window.global::<SchemaUiBridge>();
                let id = bridge.get_property_delete_id().to_string();
                apply_schema_intent(vault, &SchemaIntent::BinProperty { property_id: id })?;
                bridge.set_property_delete_open(false);
                bridge.set_property_editor_open(false);
                project(window, vault)
            });
        });
    }
    {
        let weak = window.as_weak();
        bridge.on_property_delete_cancel(move || {
            if let Some(window) = weak.upgrade() {
                window
                    .global::<SchemaUiBridge>()
                    .set_property_delete_open(false);
            }
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_add_type_property(move || {
            if let Some(window) = weak.upgrade() {
                let vault = vault.lock().expect("schema vault");
                refresh_type_edit_property_picker(&window, &vault);
                window
                    .global::<SchemaUiBridge>()
                    .set_property_picker_open(true);
            }
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_property_arm_drag(move |property_id, section| {
            with(&weak, &vault, |window, _| {
                let bridge = window.global::<SchemaUiBridge>();
                bridge.set_type_edit_property_drag_armed(SharedString::from(property_id.as_str()));
                bridge.set_type_edit_property_drag_from(SharedString::from(section.as_str()));
                Ok(())
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_property_drop(move |property_id, section, index| {
            with(&weak, &vault, |window, vault| {
                TYPE_PROPERTY_DRAFT.with(|slot| {
                    if let Some(draft) = slot.borrow_mut().as_mut() {
                        draft.move_property(
                            property_id.as_str(),
                            parse_type_edit_section(section.as_str()),
                            index as usize,
                        );
                    }
                });
                let bridge = window.global::<SchemaUiBridge>();
                bridge.set_type_edit_property_drag_armed(SharedString::new());
                bridge.set_type_edit_property_drag_from(SharedString::new());
                project_type_property_draft(window, vault)
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_property_menu(move |property_id, action| {
            with(&weak, &vault, |window, vault| {
                TYPE_PROPERTY_DRAFT.with(|slot| {
                    if let Some(draft) = slot.borrow_mut().as_mut() {
                        match action.as_str() {
                            "header" => {
                                let at = draft.header.len();
                                draft.move_property(
                                    property_id.as_str(),
                                    PropertySection::Header,
                                    at,
                                );
                            }
                            "panel" => {
                                let at = draft.panel.len();
                                draft.move_property(
                                    property_id.as_str(),
                                    PropertySection::Panel,
                                    at,
                                );
                            }
                            "hidden" => {
                                let at = draft.hidden.len();
                                draft.move_property(
                                    property_id.as_str(),
                                    PropertySection::Hidden,
                                    at,
                                );
                            }
                            "up" => draft.move_by_offset(property_id.as_str(), -1),
                            "down" => draft.move_by_offset(property_id.as_str(), 1),
                            "remove" => {
                                draft.remove(vault, property_id.as_str());
                            }
                            _ => {}
                        }
                    }
                });
                project_type_property_draft(window, vault)
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_found_property_add(move |key| {
            with(&weak, &vault, |window, vault| {
                let bridge = window.global::<SchemaUiBridge>();
                let type_id = bridge.get_type_edit_id().to_string();
                let doc = vault
                    .get_object(&type_id)?
                    .ok_or_else(|| VaultError::ObjectNotFound(type_id.clone()))?;
                let prop = match vault.property_object_by_key(&doc.space_id, key.as_str())? {
                    Some(prop) => prop,
                    None => {
                        let mut name = key.to_string();
                        if let Some(first) = name.get_mut(0..1) {
                            first.make_ascii_uppercase();
                        }
                        vault.create_property_object(
                            &doc.space_id,
                            key.as_str(),
                            &name,
                            PropertyFormat::Text,
                        )?
                    }
                };
                TYPE_PROPERTY_DRAFT.with(|slot| {
                    if let Some(draft) = slot.borrow_mut().as_mut() {
                        draft.append_to_panel(&prop.id);
                    }
                });
                project_type_property_draft(window, vault)
            });
        });
    }
    {
        let (weak, vault) = (window.as_weak(), vault.clone());
        bridge.on_type_edit_remove_type_property(move |property_id| {
            with(&weak, &vault, |window, vault| {
                TYPE_PROPERTY_DRAFT.with(|slot| {
                    if let Some(draft) = slot.borrow_mut().as_mut() {
                        draft.remove(vault, property_id.as_str());
                    }
                });
                project_type_property_draft(window, vault)
            });
        });
    }
}

/// SHL.RAL.270.002 — the rows of each section in the add-property card.
const ADD_PICKER_ROWS: usize = 5;

fn add_picker_space(window: &CentralShell) -> String {
    let shell = window.global::<crate::CentralUiBridge>();
    let obj_space = shell.get_active_object().space_id.to_string();
    if obj_space.is_empty() {
        active_space(window)
    } else {
        obj_space
    }
}

fn wire_add_property_picker(window: &CentralShell, vault: &Arc<Mutex<VaultManager>>) {
    let bridge = window.global::<SchemaUiBridge>();
    let weak = window.as_weak();
    let shared = vault.clone();
    bridge.on_refresh_add_property_picker(move |query| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let vault = shared.lock().expect("schema vault");
        if let Err(err) = refresh_add_property_picker(&window, &vault, &query) {
            eprintln!("add-property picker: {err}");
        }
    });
    let weak = window.as_weak();
    let shared = vault.clone();
    bridge.on_add_catalog_property(move |key| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let vault = shared.lock().expect("schema vault");
        let space = add_picker_space(&window);
        if let Err(err) = crate::schema_catalog::add_property(&vault, &space, &key) {
            eprintln!("add from catalog: {err}");
        }
    });
}

fn refresh_add_property_picker(
    window: &CentralShell,
    vault: &VaultManager,
    query: &str,
) -> Result<(), VaultError> {
    let needle = query.trim().to_lowercase();
    let mut own = Vec::new();
    let mut catalog = Vec::new();
    let mut exact = (String::new(), String::new());
    if !needle.is_empty() {
        let space_id = add_picker_space(window);
        let row = |id: &str, key: &str, name: &str, format: &PropertyFormat| UiTypePropertyRow {
            id: SharedString::from(id),
            key: SharedString::from(key),
            name: SharedString::from(name),
            format: SharedString::from(format_token(format)),
            section: SharedString::from("picker"),
        };
        own = vault
            .property_objects(&space_id)?
            .into_iter()
            .filter(|doc| property_name_of(doc).to_lowercase().contains(&needle))
            .take(ADD_PICKER_ROWS)
            .map(|doc| {
                row(
                    &doc.id,
                    &property_key_of(&doc).unwrap_or_default(),
                    &property_name_of(&doc),
                    &property_format_of(&doc),
                )
            })
            .collect();
        for (key, name, format) in
            crate::schema_catalog::catalog_suggestions(vault, &space_id, &needle)?
                .into_iter()
                .take(ADD_PICKER_ROWS)
        {
            if name.to_lowercase() == needle {
                exact = (key.clone(), format_token(&format).to_string());
            }
            catalog.push(row(&key, &key, &name, &format));
        }
    }
    let bridge = window.global::<SchemaUiBridge>();
    bridge.set_add_picker_space(model_rows(own));
    bridge.set_add_picker_catalog(model_rows(catalog));
    bridge.set_add_picker_exact_key(exact.0.into());
    bridge.set_add_picker_exact_format(exact.1.into());
    Ok(())
}

fn refresh_type_edit_property_picker(window: &CentralShell, vault: &VaultManager) {
    let bridge = window.global::<SchemaUiBridge>();
    let type_id = bridge.get_type_edit_id().to_string();
    let space_id = active_space(window);
    let attached: std::collections::BTreeSet<String> = TYPE_PROPERTY_DRAFT.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|d| {
                d.header
                    .iter()
                    .chain(&d.panel)
                    .chain(&d.hidden)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    });
    bridge.set_picker_properties(model_rows(
        vault
            .property_objects(&space_id)
            .unwrap_or_default()
            .into_iter()
            .filter(|doc| !attached.contains(&doc.id))
            .map(|doc| UiTypePropertyRow {
                id: SharedString::from(doc.id.as_str()),
                key: SharedString::from(property_key_of(&doc).unwrap_or_default()),
                name: SharedString::from(property_name_of(&doc)),
                format: SharedString::from(format_token(&property_format_of(&doc))),
                section: SharedString::from("picker"),
            })
            .collect(),
    ));
    let _ = type_id;
}

pub(crate) fn model_rows<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

fn slug(name: &str) -> String {
    let key: String = name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if key.is_empty() {
        "type".into()
    } else {
        key
    }
}
