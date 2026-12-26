//! Starter templates: the pages a new Space can begin with.
//!
//! Page ids are built from the Space id and a fixed key, so renaming a page
//! never makes a second copy.

use crate::store::changes::load_snapshot;
use crate::types::{ObjectDoc, ObjectType};
use crate::vault::{VaultError, VaultManager};
use automerge::transaction::Transactable;
use automerge::{AutoCommit, AutomergeError, ObjType, ReadDoc, Value, ROOT};
use serde_json::json;

/// Choices on "Choose a template".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StarterTemplate {
    Blank,
    Projects,
    Wiki,
    Journal,
}

struct Page {
    key: &'static str,
    title: &'static str,
    object_type: ObjectType,
    blocks: &'static [Block],
}

enum Block {
    Heading(&'static str),
    Text(&'static str),
    Bullet(&'static str),
    Todo(&'static str),
    /// Link to another page of the same template, by key.
    Link(&'static str),
}

use Block::{Bullet, Heading, Link, Text, Todo};

const PROJECTS: &[Page] = &[
    Page {
        key: "projects-home",
        title: "Projects",
        object_type: ObjectType::Note,
        blocks: &[
            Text("Keep one project object for each piece of work that has an end."),
            Link("projects-first"),
            Heading("Running a project"),
            Bullet("Write the goal first, in one or two sentences."),
            Bullet("Break the work into steps small enough to finish in a day."),
            Bullet("Once a week, check what is done and pick the next step."),
        ],
    },
    Page {
        key: "projects-first",
        title: "My first project",
        object_type: ObjectType::Project,
        blocks: &[
            Heading("Goal"),
            Text("What will be true when this project is finished?"),
            Heading("Next steps"),
            Todo("Write the goal"),
            Todo("List the steps"),
            Todo("Choose a due date"),
            Heading("Notes"),
            Text("Keep decisions, links and open questions here."),
        ],
    },
];

const WIKI: &[Page] = &[
    Page {
        key: "wiki-home",
        title: "Wiki home",
        object_type: ObjectType::Note,
        blocks: &[
            Text("Start here. Link the most useful pages from this one."),
            Heading("Pages"),
            Link("wiki-writing"),
            Link("wiki-glossary"),
        ],
    },
    Page {
        key: "wiki-writing",
        title: "How to write a page",
        object_type: ObjectType::Note,
        blocks: &[
            Bullet("Cover one topic on each page."),
            Bullet("Use a title people would search for."),
            Bullet("Put the answer first and the background after it."),
            Bullet("Link to related pages instead of repeating them."),
            Bullet("Fix a page when you notice it is out of date."),
        ],
    },
    Page {
        key: "wiki-glossary",
        title: "Glossary",
        object_type: ObjectType::Note,
        blocks: &[
            Text("List words and short forms that a new reader may not know."),
            Bullet("Term: what it means in one sentence."),
        ],
    },
];

// Same headings as the daily log and weekly review in the journal pack
// (`installed-surfaces`), which db-core cannot depend on.
const JOURNAL: &[Page] = &[
    Page {
        key: "journal-home",
        title: "Journal",
        object_type: ObjectType::Note,
        blocks: &[
            Text("Write a little each day, then look back once a week."),
            Heading("Layouts to copy"),
            Link("journal-daily"),
            Link("journal-weekly"),
        ],
    },
    Page {
        key: "journal-daily",
        title: "Daily log",
        object_type: ObjectType::Note,
        blocks: &[
            Heading("Intention"),
            Text("What matters most today?"),
            Heading("Log"),
            Text("What happened?"),
            Heading("Grateful"),
            Text("What went well, or who helped?"),
        ],
    },
    Page {
        key: "journal-weekly",
        title: "Weekly review",
        object_type: ObjectType::Note,
        blocks: &[
            Heading("Wins"),
            Text("What went well this week?"),
            Heading("Stuck"),
            Text("What did not move, and why?"),
            Heading("Next"),
            Todo("Choose the most important thing for next week"),
        ],
    },
];

impl StarterTemplate {
    fn pages(self) -> &'static [Page] {
        match self {
            Self::Blank => &[],
            Self::Projects => PROJECTS,
            Self::Wiki => WIKI,
            Self::Journal => JOURNAL,
        }
    }
}

impl VaultManager {
    /// Fills a Space with the template's pages and returns their ids, home page first.
    ///
    /// Safe to call again: existing pages keep the user's edits, and pages the user
    /// deleted for good stay deleted (their ids are left out). Blank returns no ids.
    pub fn apply_starter_template(
        &self,
        space_id: &str,
        template: StarterTemplate,
    ) -> Result<Vec<String>, VaultError> {
        if !self.list_spaces()?.iter().any(|s| s.space_id == space_id) {
            return Err(VaultError::SpaceNotFound(space_id.to_string()));
        }
        let pages = template.pages();
        let mut ids = Vec::new();
        for page in pages {
            let id = page_id(space_id, page.key);
            let doc = match self.get_object(&id)? {
                Some(doc) => doc,
                // A purged object leaves its snapshot behind.
                None if load_snapshot(self.indexer().connection(), &id)?.is_some() => continue,
                None => self.create_object_with_id(
                    &id,
                    space_id,
                    page.object_type.clone(),
                    page.title,
                    None,
                )?,
            };
            // Also finishes a page whose first apply was cut short.
            if has_no_blocks(&doc) {
                self.apply_local(&id, |managed| {
                    write_blocks(managed.automerge_mut(), space_id, &id, page, pages)
                        .map_err(|e| VaultError::InvalidInput(e.to_string()))
                })?;
            }
            ids.push(id);
        }
        Ok(ids)
    }
}

fn page_id(space_id: &str, key: &str) -> String {
    format!("starter-{space_id}-{key}")
}

fn has_no_blocks(doc: &ObjectDoc) -> bool {
    let Ok(am) = AutoCommit::load(&doc.automerge_bytes) else {
        return false;
    };
    match am.get(ROOT, "blocks") {
        Ok(Some((Value::Object(ObjType::List), list))) => am.length(&list) == 0,
        _ => true,
    }
}

/// Writes the block list in the shape `editor-block` reads.
fn write_blocks(
    am: &mut AutoCommit,
    space_id: &str,
    object_id: &str,
    page: &Page,
    pages: &[Page],
) -> Result<(), AutomergeError> {
    let list = match am.get(ROOT, "blocks")? {
        Some((Value::Object(ObjType::List), list)) => list,
        _ => am.put_object(ROOT, "blocks", ObjType::List)?,
    };
    for (index, block) in page.blocks.iter().enumerate() {
        let kind = match block {
            Heading(text) => json!({"block_type": "heading", "level": 2, "text": text}),
            Text(text) => json!({"block_type": "paragraph", "text": text}),
            Bullet(text) => json!({"block_type": "bulleted_item", "text": text}),
            Todo(text) => json!({"block_type": "task_item", "text": text, "checked": false}),
            Link(key) => json!({
                "block_type": "link_card",
                "target_object_id": page_id(space_id, key),
                "title": pages.iter().find(|p| p.key == *key).map_or("", |p| p.title),
                "style": "text",
            }),
        };
        let map = am.insert_object(&list, index, ObjType::Map)?;
        am.put(&map, "id", format!("{object_id}-{index}"))?;
        am.put(&map, "kind_json", kind.to_string())?;
    }
    am.commit();
    Ok(())
}
