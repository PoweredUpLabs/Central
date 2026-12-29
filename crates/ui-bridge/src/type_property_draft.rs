//! Properties widget draft (`SHL.RAL.340`) — section lists wait for sidebar Save.

use std::collections::HashSet;

use db_core::{
    model::{property_key_of, read_id_list_prop, type_featured_properties, type_panel_properties},
    PropertySection, VaultError, VaultManager,
};

use crate::schema::SchemaIntent;

/// Header, Properties panel and Hidden lists as property object ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypePropertyDraft {
    pub header: Vec<String>,
    pub panel: Vec<String>,
    pub hidden: Vec<String>,
    baseline_header: Vec<String>,
    baseline_panel: Vec<String>,
    baseline_hidden: Vec<String>,
}

impl TypePropertyDraft {
    pub fn load(vault: &VaultManager, type_id: &str) -> Result<Self, VaultError> {
        let doc = vault
            .get_object(type_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(type_id.to_string()))?;
        let header = type_featured_properties(&doc);
        let panel = type_panel_properties(&doc);
        let hidden = read_id_list_prop(&doc, "hidden_properties");
        Ok(Self {
            header: header.clone(),
            panel: panel.clone(),
            hidden: hidden.clone(),
            baseline_header: header,
            baseline_panel: panel,
            baseline_hidden: hidden,
        })
    }

    fn list_mut(&mut self, section: PropertySection) -> &mut Vec<String> {
        match section {
            PropertySection::Header => &mut self.header,
            PropertySection::Panel => &mut self.panel,
            PropertySection::Hidden => &mut self.hidden,
        }
    }

    fn list(&self, section: PropertySection) -> &Vec<String> {
        match section {
            PropertySection::Header => &self.header,
            PropertySection::Panel => &self.panel,
            PropertySection::Hidden => &self.hidden,
        }
    }

    fn baseline_list(&self, section: PropertySection) -> &Vec<String> {
        match section {
            PropertySection::Header => &self.baseline_header,
            PropertySection::Panel => &self.baseline_panel,
            PropertySection::Hidden => &self.baseline_hidden,
        }
    }

    fn remove_from_all(&mut self, property_id: &str) {
        self.header.retain(|id| id != property_id);
        self.panel.retain(|id| id != property_id);
        self.hidden.retain(|id| id != property_id);
    }

    pub fn locate(&self, property_id: &str) -> Option<(PropertySection, usize)> {
        for section in [
            PropertySection::Header,
            PropertySection::Panel,
            PropertySection::Hidden,
        ] {
            if let Some(idx) = self.list(section).iter().position(|id| id == property_id) {
                return Some((section, idx));
            }
        }
        None
    }

    fn baseline_locate(&self, property_id: &str) -> Option<(PropertySection, usize)> {
        for section in [
            PropertySection::Header,
            PropertySection::Panel,
            PropertySection::Hidden,
        ] {
            if let Some(idx) = self
                .baseline_list(section)
                .iter()
                .position(|id| id == property_id)
            {
                return Some((section, idx));
            }
        }
        None
    }

    pub fn move_property(
        &mut self,
        property_id: &str,
        to_section: PropertySection,
        to_index: usize,
    ) {
        self.remove_from_all(property_id);
        let list = self.list_mut(to_section);
        let at = to_index.min(list.len());
        list.insert(at, property_id.to_string());
    }

    pub fn move_by_offset(&mut self, property_id: &str, delta: i32) {
        let Some((section, idx)) = self.locate(property_id) else {
            return;
        };
        let list = self.list(section).clone();
        let new_idx = (idx as i32 + delta).clamp(0, list.len().saturating_sub(1) as i32) as usize;
        if new_idx == idx {
            return;
        }
        self.move_property(property_id, section, new_idx);
    }

    pub fn append_to_panel(&mut self, property_id: &str) {
        self.remove_from_all(property_id);
        self.panel.push(property_id.to_string());
    }

    pub fn can_remove(&self, vault: &VaultManager, property_id: &str) -> bool {
        let Ok(Some(doc)) = vault.get_object(property_id) else {
            return false;
        };
        let key = property_key_of(&doc).unwrap_or_default();
        key != "type" && key != "name"
    }

    pub fn remove(&mut self, vault: &VaultManager, property_id: &str) -> bool {
        if !self.can_remove(vault, property_id) {
            return false;
        }
        self.remove_from_all(property_id);
        true
    }

    pub fn revert(&mut self) {
        self.header = self.baseline_header.clone();
        self.panel = self.baseline_panel.clone();
        self.hidden = self.baseline_hidden.clone();
    }

    pub fn save_intents(&self, type_id: &str) -> Vec<SchemaIntent> {
        let mut intents = Vec::new();
        let baseline_ids: HashSet<&str> = self
            .baseline_header
            .iter()
            .chain(&self.baseline_panel)
            .chain(&self.baseline_hidden)
            .map(String::as_str)
            .collect();
        let current_ids: HashSet<&str> = self
            .header
            .iter()
            .chain(&self.panel)
            .chain(&self.hidden)
            .map(String::as_str)
            .collect();
        for id in baseline_ids.difference(&current_ids) {
            intents.push(SchemaIntent::RemovePropertyFromType {
                type_id: type_id.to_string(),
                property_id: (*id).to_string(),
            });
        }
        for section in [
            PropertySection::Header,
            PropertySection::Panel,
            PropertySection::Hidden,
        ] {
            for (idx, property_id) in self.list(section).iter().enumerate() {
                let desired = (section, idx);
                let baseline = self.baseline_locate(property_id);
                if baseline != Some(desired) {
                    intents.push(SchemaIntent::AttachPropertyToType {
                        type_id: type_id.to_string(),
                        property_id: property_id.clone(),
                        section,
                        index: Some(idx as u32),
                    });
                }
            }
        }
        intents
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::type_draft::apply_in_order;
    use db_core::{ObjectLayout, PropertyFormat};

    const SPACE: &str = "space-personal-vault";

    /// Moving one panel row re-indexes every property whose slot changed. After
    /// `[alpha, beta]` → `[beta, alpha]`, `save_intents` emits two
    /// `AttachPropertyToType` intents (beta → index 0, alpha → index 1); the
    /// second is not a duplicate — alpha's baseline index no longer matches.
    #[test]
    fn reorder_and_save_emits_indexed_attach() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let ty = vault
            .create_type_object(SPACE, "recipe", "Recipe", "Recipes", ObjectLayout::Basic)
            .unwrap();
        let a = vault
            .create_property_object(SPACE, "alpha", "Alpha", PropertyFormat::Text)
            .unwrap();
        let b = vault
            .create_property_object(SPACE, "beta", "Beta", PropertyFormat::Text)
            .unwrap();
        vault
            .attach_property_to_type_section(&ty.id, &a.id, PropertySection::Panel, None)
            .unwrap();
        vault
            .attach_property_to_type_section(&ty.id, &b.id, PropertySection::Panel, None)
            .unwrap();
        let mut draft = TypePropertyDraft::load(&vault, &ty.id).unwrap();
        draft.move_property(&b.id, PropertySection::Panel, 0);
        let intents = draft.save_intents(&ty.id);
        assert_eq!(
            intents.len(),
            2,
            "beta and alpha both re-index in the panel"
        );
        assert!(intents.iter().any(|intent| matches!(
            intent,
            SchemaIntent::AttachPropertyToType {
                property_id,
                index: Some(0),
                section: PropertySection::Panel,
                ..
            } if property_id == &b.id
        )));
        assert!(intents.iter().any(|intent| matches!(
            intent,
            SchemaIntent::AttachPropertyToType {
                property_id,
                index: Some(1),
                section: PropertySection::Panel,
                ..
            } if property_id == &a.id
        )));

        apply_in_order(&vault, &intents).unwrap();
        let saved = TypePropertyDraft::load(&vault, &ty.id).unwrap();
        assert_eq!(saved.panel, vec![b.id.clone(), a.id.clone()]);
    }
}
