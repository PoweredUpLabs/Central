//! Sprint 21 editor marks, structure, and object chrome.
//!
//! The open object lives in an Automerge document. Undo and redo are explicit
//! snapshots of that object so a discarded draft cannot take an edited page with it.
//! Collection names are loaded only through [`collection_titles`], which calls
//! [`db_core::VaultManager::query_objects`].

use std::collections::{BTreeMap, BTreeSet};

use automerge::{transaction::Transactable, AutoCommit};
use db_core::{ObjectType, QueryCapability, VaultManager};
use serde::{Deserialize, Serialize};
use thiserror::Error;

const PASTE_SAMPLE: &str = "\
### Pasted heading

- kept [Central](central://object/obj-edited)
";

const DICTIONARY: &str = include_str!("../dictionaries/central-en.txt");

#[derive(Debug, Error)]
pub enum ChromeError {
    #[error("automerge error: {0}")]
    Automerge(#[from] automerge::AutomergeError),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("dictionary license must be MIT or BSD, found {0}")]
    DictionaryLicense(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpellDictionary {
    words: BTreeSet<String>,
    license: String,
}

impl SpellDictionary {
    pub fn shipped() -> Result<Self, ChromeError> {
        Self::parse(DICTIONARY)
    }

    pub fn parse(src: &str) -> Result<Self, ChromeError> {
        let lowered = src.to_ascii_lowercase();
        if lowered.contains("hunspell")
            || lowered.contains("lgpl")
            || lowered.contains("share-alike")
            || lowered.contains("sharealike")
        {
            return Err(ChromeError::DictionaryLicense(
                "share-alike or hunspell source".into(),
            ));
        }
        let mut license = None;
        let mut words = BTreeSet::new();
        for line in src.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            if let Some(rest) = line.strip_prefix("# license:") {
                let value = rest.trim().to_ascii_uppercase();
                if value != "MIT" && value != "BSD" {
                    return Err(ChromeError::DictionaryLicense(value));
                }
                license = Some(value);
            } else if !line.starts_with('#') {
                words.insert(line.to_ascii_lowercase());
            }
        }
        let license = license.ok_or_else(|| ChromeError::DictionaryLicense("missing".into()))?;
        Ok(Self { words, license })
    }

    pub fn license(&self) -> &str {
        &self.license
    }

    pub fn contains(&self, word: &str) -> bool {
        self.words.contains(&word.to_ascii_lowercase())
    }
}

/// Names of collection objects in a Space. UI code must pass a capability and
/// must not read SQLite itself.
pub fn collection_titles(
    vault: &VaultManager,
    space_id: &str,
    capability: Option<&QueryCapability>,
) -> Vec<String> {
    let Ok(docs) = vault.query_objects(space_id, Some(&ObjectType::Collection), &[], capability)
    else {
        return Vec::new();
    };
    let mut titles: Vec<String> = docs
        .into_iter()
        .map(|doc| doc.title().to_string())
        .collect();
    titles.sort();
    titles.dedup();
    titles
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockFace {
    Paragraph,
    Heading,
    Bullet,
    Numbered,
    Code,
    Equation,
    Diagram,
    Chart,
    Bookmark,
    File,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpanStyle {
    Bold,
    Italic,
    Strike,
    Underline,
    Code,
    Link { href: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlineSpan {
    pub start: usize,
    pub end: usize,
    pub style: SpanStyle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreviewPhase {
    Empty,
    Working,
    Ready,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageLayout {
    Document,
    Note,
    Task,
    Profile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskBucket {
    Unset,
    Inbox,
    Anytime,
    Someday,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverKind {
    None,
    Solid,
    Gradient,
    Image,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkedBlock {
    pub id: String,
    pub kind: BlockFace,
    pub text: String,
    pub indent: u8,
    pub level: u8,
    pub marks: Vec<InlineSpan>,
    pub alignment: TextAlign,
    pub text_color: String,
    pub background_color: String,
    pub collapsed: bool,
    pub column: u8,
    pub language: String,
    pub preview: PreviewPhase,
    pub preview_retries: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    pub id: String,
    pub title: String,
    pub synced: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectPage {
    pub id: String,
    pub title: String,
    pub type_key: String,
    pub description: String,
    pub layout: PageLayout,
    pub cover: CoverKind,
    pub task_done: bool,
    pub bucket: TaskBucket,
    pub planned_day: String,
    pub deadline: String,
    pub profile_name: String,
    pub profile_image: String,
    pub featured: Vec<(String, String)>,
    pub blocks: Vec<MarkedBlock>,
    pub filings: Vec<String>,
    pub created: String,
    pub modified: String,
    pub created_by: String,
    pub modified_by: String,
    pub last_opened: String,
    pub template_record: String,
    pub fresh: bool,
    pub touched: bool,
    pub revisions: Vec<Revision>,
    pub figure_equation: String,
    pub figure_diagram: String,
    pub figure_chart: String,
}

#[derive(Clone)]
struct Snap {
    objects: BTreeMap<String, ObjectPage>,
    open_id: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HistoryAction {
    Idle,
    Undo,
    Redo,
}

pub struct ChromeWorkspace {
    doc: AutoCommit,
    objects: BTreeMap<String, ObjectPage>,
    open_id: String,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    dictionary: SpellDictionary,
    personal: BTreeSet<String>,
    collections: Vec<String>,
    spell_passes: u32,
    history: HistoryAction,
    diff_text: String,
    link_text: String,
    markdown_text: String,
    discard_text: String,
    stamp_refused: bool,
    last_replaced: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChromeReadout {
    pub block_text: String,
    pub description_text: String,
    pub title_text: String,
    pub title_weight: i32,
    pub title_struck: bool,
    pub layout: String,
    pub cover_kind: String,
    pub undo: String,
    pub indent: String,
    pub marks: String,
    pub drag: String,
    pub duplicate: String,
    pub paste: String,
    pub language: String,
    pub heading: String,
    pub find: String,
    pub spell: String,
    pub figure: String,
    pub preview: String,
    pub description: String,
    pub cover: String,
    pub strike: String,
    pub note: String,
    pub profile: String,
    pub task: String,
    pub diff: String,
    pub link: String,
    pub markdown: String,
    pub discard: String,
    pub stamps: String,
    pub filing: String,
    pub profile_name: String,
    pub profile_image: String,
    pub profile_featured: String,
    pub equation: String,
    pub diagram: String,
    pub chart: String,
}

impl ChromeWorkspace {
    pub fn demo(collections: &[String]) -> Result<Self, ChromeError> {
        let dictionary = SpellDictionary::shipped()?;
        let mut objects = BTreeMap::new();
        objects.insert("obj-edited".into(), edited_page());
        objects.insert("obj-fresh".into(), fresh_page());
        let collections = if collections.is_empty() {
            vec!["Reading".into(), "Work".into()]
        } else {
            let mut owned = collections.to_vec();
            owned.sort();
            owned.dedup();
            owned
        };
        let mut workspace = Self {
            doc: AutoCommit::new(),
            objects,
            open_id: "obj-edited".into(),
            undo: Vec::new(),
            redo: Vec::new(),
            dictionary,
            personal: BTreeSet::new(),
            collections,
            spell_passes: 0,
            history: HistoryAction::Idle,
            diff_text: "idle".into(),
            link_text: "idle".into(),
            markdown_text: "idle".into(),
            discard_text: "idle".into(),
            stamp_refused: false,
            last_replaced: 0,
        };
        workspace.persist()?;
        Ok(workspace)
    }

    pub fn apply(&mut self, command: &str) {
        if let Some(text) = command.strip_prefix("text:") {
            self.set_body_text(text);
            return;
        }
        if let Some(text) = command.strip_prefix("description:") {
            self.set_description(text);
            return;
        }
        match command {
            "undo" => self.undo_or_redo(),
            "indent" => self.toggle_indent(),
            "marks" => self.apply_marks(),
            "drag" => self.drag_block(),
            "duplicate" => self.duplicate_block(),
            "paste" => self.paste_structured(),
            "language" => self.choose_language(),
            "heading" => self.insert_heading(),
            "replace" => self.find_replace(),
            "spell" => self.spellcheck(),
            "figure" => self.render_figures(),
            "preview" => self.advance_preview(),
            "cover" => self.cycle_cover(),
            "strike" => self.complete_task(),
            "note" => self.use_layout(PageLayout::Note),
            "profile" => self.use_layout(PageLayout::Profile),
            "task" => self.cycle_bucket(),
            "diff" => self.show_diff(),
            "link" => self.copy_block_link(),
            "markdown" => self.export_markdown(),
            "discard" => self.discard_untouched(),
            "stamp-edit" => self.refuse_stamp_edit(),
            "file" => self.file_or_unfile(),
            _ => {}
        }
    }

    pub fn readout(&self) -> ChromeReadout {
        let page = self.open();
        let layout = layout_label(page.layout);
        let (lead, weight_name, title_weight) = match page.layout {
            PageLayout::Note => ("body", "light", 400),
            PageLayout::Document | PageLayout::Task | PageLayout::Profile => {
                ("title", "regular", 700)
            }
        };
        let featured = page
            .featured
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join(",");
        let body = self.body_text();
        ChromeReadout {
            block_text: body.clone(),
            description_text: page.description.clone(),
            title_text: page.title.clone(),
            title_weight,
            title_struck: page.task_done,
            layout: layout.to_string(),
            cover_kind: cover_kind_label(page.cover).to_string(),
            undo: match self.history {
                HistoryAction::Undo => format!("undo:restored;text:{body}"),
                HistoryAction::Redo => format!("redo:restored;text:{body}"),
                HistoryAction::Idle => format!("idle;text:{body}"),
            },
            indent: self.indent_readout(page),
            marks: self.marks_readout(page),
            drag: self.drag_readout(page),
            duplicate: self.duplicate_readout(page),
            paste: self.paste_readout(page),
            language: self.language_readout(page),
            heading: self.heading_readout(page),
            find: format!("replaced:{};text:{body}", self.last_replaced),
            spell: self.spell_readout(),
            figure: self.figure_readout(page),
            preview: self.preview_readout(page),
            description: format!("slots:1;text:{}", page.description),
            cover: self.cover_readout(page),
            strike: format!(
                "done:{};decoration:{};title:{}",
                page.task_done,
                if page.task_done { "strike" } else { "none" },
                page.title
            ),
            note: format!("layout:{layout};lead:{lead};title-weight:{weight_name}"),
            profile: format!(
                "layout:{layout};name:{};image:{};featured:{featured}",
                page.profile_name, page.profile_image
            ),
            task: format!(
                "bucket:{};planned:{};deadline:{};type:{}",
                bucket_label(page.bucket),
                page.planned_day,
                page.deadline,
                page.type_key
            ),
            diff: self.diff_text.clone(),
            link: self.link_text.clone(),
            markdown: self.markdown_text.clone(),
            discard: self.discard_text.clone(),
            stamps: self.stamps_readout(page),
            filing: format!("type:{};filed:{}", page.type_key, page.filings.join("+")),
            profile_name: page.profile_name.clone(),
            profile_image: page.profile_image.clone(),
            profile_featured: featured,
            equation: page.figure_equation.clone(),
            diagram: page.figure_diagram.clone(),
            chart: page.figure_chart.clone(),
        }
    }

    fn open(&self) -> &ObjectPage {
        self.objects
            .get(&self.open_id)
            .expect("open object stays in the workspace")
    }

    fn set_body_text(&mut self, text: &str) {
        if self.body_text() == text {
            return;
        }
        let owned = text.to_string();
        self.edit(|ws| {
            if let Some(block) = ws.body_mut() {
                block.text = owned;
            }
        });
    }

    fn set_description(&mut self, text: &str) {
        if self.open().description == text {
            return;
        }
        let owned = text.to_string();
        self.edit(|ws| {
            ws.with_open(|page| page.description = owned);
        });
    }

    fn undo_or_redo(&mut self) {
        if let Some(prev) = self.undo.pop() {
            let current = self.snap();
            self.restore(prev);
            self.redo.push(current);
            self.history = HistoryAction::Undo;
        } else if let Some(next) = self.redo.pop() {
            let current = self.snap();
            self.restore(next);
            self.undo.push(current);
            self.history = HistoryAction::Redo;
        }
        let _ = self.persist();
    }

    fn toggle_indent(&mut self) {
        self.edit(|ws| {
            ws.with_open(|page| {
                if let Some(block) = page
                    .blocks
                    .iter_mut()
                    .find(|block| block.kind == BlockFace::Bullet)
                {
                    if block.indent == 0 {
                        block.indent = 1;
                    } else {
                        block.indent -= 1;
                    }
                }
            });
        });
    }

    fn apply_marks(&mut self) {
        self.edit(|ws| {
            let href = format!("central://object/{}", ws.open_id);
            ws.with_open(|page| {
                if let Some(block) = page.blocks.iter_mut().find(|block| block.id == "b-body") {
                    let end = block.text.len();
                    block.marks = vec![
                        InlineSpan {
                            start: 0,
                            end,
                            style: SpanStyle::Bold,
                        },
                        InlineSpan {
                            start: 0,
                            end,
                            style: SpanStyle::Italic,
                        },
                        InlineSpan {
                            start: 0,
                            end,
                            style: SpanStyle::Strike,
                        },
                        InlineSpan {
                            start: 0,
                            end,
                            style: SpanStyle::Underline,
                        },
                        InlineSpan {
                            start: 0,
                            end,
                            style: SpanStyle::Code,
                        },
                        InlineSpan {
                            start: 0,
                            end,
                            style: SpanStyle::Link { href },
                        },
                    ];
                    block.alignment = TextAlign::Center;
                    block.text_color = "#F4F4F6".into();
                    block.background_color = "#3B82F6".into();
                }
            });
        });
    }

    fn drag_block(&mut self) {
        self.edit(|ws| {
            ws.with_open(|page| {
                let Some(index) = page.blocks.iter().position(|block| block.id == "b-body") else {
                    return;
                };
                let mut block = page.blocks.remove(index);
                block.column = 1;
                let beside = page
                    .blocks
                    .iter()
                    .position(|candidate| candidate.kind == BlockFace::Bullet);
                let insert_at = beside.map(|index| index + 1).unwrap_or(page.blocks.len());
                page.blocks.insert(insert_at, block);
            });
        });
    }

    fn duplicate_block(&mut self) {
        self.edit(|ws| {
            ws.with_open(|page| {
                let Some(index) = page.blocks.iter().position(|block| block.id == "b-body") else {
                    return;
                };
                let mut copy = page.blocks[index].clone();
                copy.id = format!("{}-copy", copy.id);
                page.blocks.insert(index + 1, copy);
            });
        });
    }

    fn paste_structured(&mut self) {
        self.edit(|ws| {
            let parsed = parse_structured(PASTE_SAMPLE);
            ws.with_open(|page| page.blocks.extend(parsed));
        });
    }

    fn choose_language(&mut self) {
        self.edit(|ws| {
            ws.with_open(|page| {
                if let Some(block) = page
                    .blocks
                    .iter_mut()
                    .find(|block| block.kind == BlockFace::Code)
                {
                    block.language = "rust".into();
                }
            });
        });
    }

    fn insert_heading(&mut self) {
        self.edit(|ws| {
            ws.with_open(|page| {
                if page.blocks.iter().any(|block| block.id == "h3") {
                    return;
                }
                page.blocks
                    .insert(0, heading_block("h3", 3, "Details", true));
            });
        });
    }

    fn find_replace(&mut self) {
        let mut count = 0;
        self.edit(|ws| {
            ws.with_open(|page| {
                for block in &mut page.blocks {
                    let hits = block.text.matches("Alpha").count() as u32;
                    if hits > 0 {
                        block.text = block.text.replace("Alpha", "Beta");
                        count += hits;
                    }
                }
            });
        });
        self.last_replaced = count;
    }

    fn spellcheck(&mut self) {
        self.spell_passes += 1;
        if self.spell_passes >= 2 {
            for miss in self.misses() {
                self.personal.insert(miss.to_ascii_lowercase());
            }
        }
    }

    fn render_figures(&mut self) {
        self.edit(|ws| {
            ws.with_open(|page| {
                page.figure_equation = render_equation("E=mc^2");
                page.figure_diagram = render_diagram("A->B");
                page.figure_chart = render_chart(&[1, 2, 3]);
            });
        });
    }

    fn advance_preview(&mut self) {
        self.edit(|ws| {
            ws.with_open(|page| {
                if let Some(block) = page.blocks.iter_mut().find(|block| {
                    block.kind == BlockFace::Bookmark || block.kind == BlockFace::File
                }) {
                    match block.preview {
                        PreviewPhase::Empty => block.preview = PreviewPhase::Working,
                        PreviewPhase::Working => block.preview = PreviewPhase::Ready,
                        PreviewPhase::Ready => block.preview = PreviewPhase::Failed,
                        PreviewPhase::Failed => {
                            block.preview_retries += 1;
                            block.preview = PreviewPhase::Working;
                        }
                    }
                }
            });
        });
    }

    fn cycle_cover(&mut self) {
        self.edit(|ws| {
            ws.with_open(|page| {
                page.cover = match page.cover {
                    CoverKind::None | CoverKind::Image => CoverKind::Solid,
                    CoverKind::Solid => CoverKind::Gradient,
                    CoverKind::Gradient => CoverKind::Image,
                };
            });
        });
    }

    fn complete_task(&mut self) {
        self.edit(|ws| {
            ws.with_open(|page| {
                page.layout = PageLayout::Task;
                page.task_done = true;
            });
        });
    }

    fn use_layout(&mut self, layout: PageLayout) {
        self.edit(|ws| {
            ws.with_open(|page| page.layout = layout);
        });
    }

    fn cycle_bucket(&mut self) {
        self.edit(|ws| {
            ws.with_open(|page| {
                page.layout = PageLayout::Task;
                if page.planned_day.is_empty() {
                    page.planned_day = "2026-10-24".into();
                }
                if page.deadline.is_empty() {
                    page.deadline = "2026-10-31".into();
                }
                page.bucket = match page.bucket {
                    TaskBucket::Unset | TaskBucket::Someday => TaskBucket::Inbox,
                    TaskBucket::Inbox => TaskBucket::Anytime,
                    TaskBucket::Anytime => TaskBucket::Someday,
                };
            });
        });
    }

    fn show_diff(&mut self) {
        self.diff_text = diff_revisions(self.open());
    }

    fn copy_block_link(&mut self) {
        let block = self
            .open()
            .blocks
            .iter()
            .find(|block| block.id == "b-body")
            .map(|block| block.id.as_str())
            .unwrap_or("b-body");
        self.link_text = format!("central://object/{}/block/{block}", self.open_id);
    }

    fn export_markdown(&mut self) {
        self.markdown_text = export_markdown(self.open());
    }

    /// Drop a new object the user never edited. An edited object stays.
    fn discard_untouched(&mut self) {
        let mut dropped = Vec::new();
        let mut kept = Vec::new();
        let mut refused = Vec::new();
        let ids: Vec<String> = self.objects.keys().cloned().collect();
        for id in ids {
            let Some(page) = self.objects.get(&id) else {
                continue;
            };
            if page.fresh && !page.touched {
                dropped.push(id);
            } else if page.touched {
                refused.push(id.clone());
                kept.push(id);
            } else {
                kept.push(id);
            }
        }
        for id in &dropped {
            self.objects.remove(id);
        }
        if !self.objects.contains_key(&self.open_id) {
            if let Some(next) = kept.first() {
                self.open_id = next.clone();
            }
        }
        let title = self
            .objects
            .get("obj-edited")
            .map(|page| page.title.as_str())
            .unwrap_or("");
        self.discard_text = format!(
            "dropped:{};kept:{};refused:{};edited-title:{title}",
            dropped.join("+"),
            kept.join("+"),
            refused.join("+")
        );
        let _ = self.persist();
    }

    fn refuse_stamp_edit(&mut self) {
        self.stamp_refused = true;
    }

    fn file_or_unfile(&mut self) {
        let catalog = self.collections.clone();
        self.edit(|ws| {
            ws.with_open(|page| {
                let type_key = page.type_key.clone();
                if let Some(next) = catalog.iter().find(|name| !page.filings.contains(name)) {
                    page.filings.push(next.clone());
                } else {
                    page.filings.pop();
                }
                page.type_key = type_key;
            });
        });
    }

    fn edit(&mut self, f: impl FnOnce(&mut Self)) {
        let snap = self.snap();
        f(self);
        self.undo.push(snap);
        self.redo.clear();
        self.history = HistoryAction::Idle;
        self.touch_open();
        let _ = self.persist();
    }

    fn touch_open(&mut self) {
        if let Some(page) = self.objects.get_mut(&self.open_id) {
            page.touched = true;
            page.fresh = false;
        }
    }

    fn snap(&self) -> Snap {
        Snap {
            objects: self.objects.clone(),
            open_id: self.open_id.clone(),
        }
    }

    fn restore(&mut self, snap: Snap) {
        self.objects = snap.objects;
        self.open_id = snap.open_id;
    }

    fn with_open(&mut self, f: impl FnOnce(&mut ObjectPage)) {
        if let Some(page) = self.objects.get_mut(&self.open_id) {
            f(page);
        }
    }

    fn body_mut(&mut self) -> Option<&mut MarkedBlock> {
        let id = self.open_id.clone();
        self.objects
            .get_mut(&id)
            .and_then(|page| page.blocks.iter_mut().find(|block| block.id == "b-body"))
    }

    fn body_text(&self) -> String {
        self.open()
            .blocks
            .iter()
            .find(|block| block.id == "b-body")
            .map(|block| block.text.clone())
            .unwrap_or_default()
    }

    fn misses(&self) -> Vec<String> {
        let page = self.open();
        let mut blob = format!("{} {}", page.title, page.description);
        for block in &page.blocks {
            match block.kind {
                BlockFace::Code | BlockFace::Equation | BlockFace::Diagram | BlockFace::Chart => {}
                BlockFace::Paragraph
                | BlockFace::Heading
                | BlockFace::Bullet
                | BlockFace::Numbered
                | BlockFace::Bookmark
                | BlockFace::File => {
                    blob.push(' ');
                    blob.push_str(&block.text);
                }
            }
        }
        let mut found = Vec::new();
        for word in words(&blob) {
            if self.dictionary.contains(word) || self.personal.contains(&word.to_ascii_lowercase())
            {
                continue;
            }
            if !found.iter().any(|existing: &String| existing == word) {
                found.push(word.to_string());
            }
        }
        found
    }

    fn spell_readout(&self) -> String {
        let personal = self.personal.iter().cloned().collect::<Vec<_>>().join("+");
        format!(
            "checked:{};miss:{};personal:{personal};license:{}",
            self.spell_passes,
            self.misses().join("+"),
            self.dictionary.license()
        )
    }

    fn indent_readout(&self, page: &ObjectPage) -> String {
        let block = page
            .blocks
            .iter()
            .find(|block| block.kind == BlockFace::Bullet);
        match block {
            Some(block) => format!("kind:bullet;indent:{}", block.indent),
            None => "kind:bullet;indent:0".into(),
        }
    }

    fn marks_readout(&self, page: &ObjectPage) -> String {
        let Some(block) = page.blocks.iter().find(|block| block.id == "b-body") else {
            return "marks:none".into();
        };
        if block.marks.is_empty() {
            return "marks:none".into();
        }
        let mut names = Vec::new();
        let mut href = String::new();
        for mark in &block.marks {
            names.push(match &mark.style {
                SpanStyle::Bold => "bold",
                SpanStyle::Italic => "italic",
                SpanStyle::Strike => "strike",
                SpanStyle::Underline => "underline",
                SpanStyle::Code => "code",
                SpanStyle::Link { href: link } => {
                    href = link.clone();
                    "link"
                }
            });
        }
        format!(
            "marks:{};align:{};fg:{};bg:{};href:{href}",
            names.join("+"),
            align_label(block.alignment),
            block.text_color,
            block.background_color
        )
    }

    fn drag_readout(&self, page: &ObjectPage) -> String {
        let Some(index) = page.blocks.iter().position(|block| block.id == "b-body") else {
            return "dragged:none;column:0".into();
        };
        let block = &page.blocks[index];
        if block.column == 0 {
            return "dragged:none;column:0".into();
        }
        let beside = if index > 0 {
            page.blocks[index - 1].id.as_str()
        } else {
            ""
        };
        format!(
            "dragged:{};beside:{beside};column:{}",
            block.id, block.column
        )
    }

    fn duplicate_readout(&self, page: &ObjectPage) -> String {
        let copies = page
            .blocks
            .iter()
            .filter(|block| block.id.contains("-copy"))
            .map(|block| block.id.as_str())
            .collect::<Vec<_>>()
            .join("+");
        format!("count:{};copy:{copies}", page.blocks.len())
    }

    fn paste_readout(&self, page: &ObjectPage) -> String {
        let pasted: Vec<&MarkedBlock> = page
            .blocks
            .iter()
            .filter(|block| block.id.starts_with("paste-"))
            .collect();
        if pasted.is_empty() {
            return "pasted:none".into();
        }
        let mut kinds = Vec::new();
        let mut linked = false;
        for block in pasted {
            let name = match block.kind {
                BlockFace::Heading => "heading",
                BlockFace::Bullet | BlockFace::Numbered => "bullet",
                BlockFace::Paragraph => "paragraph",
                BlockFace::Code => "code",
                BlockFace::Equation => "equation",
                BlockFace::Diagram => "diagram",
                BlockFace::Chart => "chart",
                BlockFace::Bookmark => "bookmark",
                BlockFace::File => "file",
            };
            if !kinds.contains(&name) {
                kinds.push(name);
            }
            if block
                .marks
                .iter()
                .any(|mark| matches!(mark.style, SpanStyle::Link { .. }))
            {
                linked = true;
            }
        }
        if linked {
            kinds.push("link");
        }
        format!("pasted:{}", kinds.join("+"))
    }

    fn language_readout(&self, page: &ObjectPage) -> String {
        let language = page
            .blocks
            .iter()
            .find(|block| block.kind == BlockFace::Code)
            .map(|block| block.language.as_str())
            .unwrap_or("");
        if language.is_empty() {
            "language:unset".into()
        } else {
            format!("language:{language}")
        }
    }

    fn heading_readout(&self, page: &ObjectPage) -> String {
        let Some(index) = page.blocks.iter().position(|block| block.id == "h3") else {
            return "level:0;collapsed:false;under:".into();
        };
        let heading = &page.blocks[index];
        let under = page.blocks[index + 1..]
            .iter()
            .take_while(|block| block.kind != BlockFace::Heading)
            .map(|block| block.id.as_str())
            .collect::<Vec<_>>()
            .join("+");
        format!(
            "level:{};collapsed:{};under:{under}",
            heading.level, heading.collapsed
        )
    }

    fn figure_readout(&self, page: &ObjectPage) -> String {
        if page.figure_equation.is_empty() {
            return "rendered:none".into();
        }
        format!(
            "rendered:equation+diagram+chart;eq:{};diagram:{};chart:{}",
            page.figure_equation, page.figure_diagram, page.figure_chart
        )
    }

    fn preview_readout(&self, page: &ObjectPage) -> String {
        let Some(block) = page
            .blocks
            .iter()
            .find(|block| block.kind == BlockFace::Bookmark || block.kind == BlockFace::File)
        else {
            return "preview:empty;retried:0".into();
        };
        format!(
            "preview:{};retried:{}",
            preview_label(block.preview),
            block.preview_retries
        )
    }

    fn cover_readout(&self, page: &ObjectPage) -> String {
        match page.cover {
            CoverKind::None => "cover:none".into(),
            CoverKind::Solid => "cover:solid:#1C1C21".into(),
            CoverKind::Gradient => "cover:gradient:#1C1C21>#3B82F6".into(),
            CoverKind::Image => "cover:image:cover.webp".into(),
        }
    }

    fn stamps_readout(&self, page: &ObjectPage) -> String {
        let mut value = format!(
            "created:{};modified:{};created_by:{};modified_by:{};last_opened:{};template:{};read-only",
            page.created,
            page.modified,
            page.created_by,
            page.modified_by,
            page.last_opened,
            page.template_record
        );
        if self.stamp_refused {
            value.push_str(";edit:refused");
        }
        value
    }

    fn persist(&mut self) -> Result<(), ChromeError> {
        let json = serde_json::to_string(&self.objects)?;
        self.doc
            .put(automerge::ROOT, "open_id", self.open_id.as_str())?;
        self.doc.put(automerge::ROOT, "objects", json.as_str())?;
        let _ = self.doc.save();
        Ok(())
    }
}

pub fn render_equation(source: &str) -> String {
    source.replace("^2", "²").replace("^3", "³")
}

pub fn render_diagram(source: &str) -> String {
    source.replace("->", "→")
}

pub fn render_chart(series: &[i32]) -> String {
    let sum: i32 = series.iter().sum();
    format!("sum:{sum}")
}

fn edited_page() -> ObjectPage {
    ObjectPage {
        id: "obj-edited".into(),
        title: "Ship marks".into(),
        type_key: "task".into(),
        description: "Marks notes".into(),
        layout: PageLayout::Task,
        cover: CoverKind::None,
        task_done: false,
        bucket: TaskBucket::Unset,
        planned_day: String::new(),
        deadline: String::new(),
        profile_name: "Ada".into(),
        profile_image: "ada.webp".into(),
        featured: vec![("role".into(), "Builder".into())],
        blocks: vec![
            text_block("b-body", BlockFace::Paragraph, "Alpha meets Helo Central"),
            text_block("b-list", BlockFace::Bullet, "item"),
            {
                let mut code = text_block("b-code", BlockFace::Code, "return item");
                code.language.clear();
                code
            },
            {
                let mut preview = text_block("b-preview", BlockFace::Bookmark, "item");
                preview.preview = PreviewPhase::Empty;
                preview
            },
        ],
        filings: Vec::new(),
        created: "2026-10-01".into(),
        modified: "2026-10-02".into(),
        created_by: "owner".into(),
        modified_by: "owner".into(),
        last_opened: "2026-10-03".into(),
        template_record: "weekly-review".into(),
        fresh: false,
        touched: true,
        revisions: vec![
            Revision {
                id: "rev-1".into(),
                title: "Ship marks".into(),
                synced: vec![
                    ("status".into(), "Backlog".into()),
                    ("priority".into(), "Medium".into()),
                ],
            },
            Revision {
                id: "rev-2".into(),
                title: "Ship marks today".into(),
                synced: vec![
                    ("status".into(), "Doing".into()),
                    ("priority".into(), "Medium".into()),
                ],
            },
        ],
        figure_equation: String::new(),
        figure_diagram: String::new(),
        figure_chart: String::new(),
    }
}

fn fresh_page() -> ObjectPage {
    ObjectPage {
        id: "obj-fresh".into(),
        title: "Untitled".into(),
        type_key: "page".into(),
        description: String::new(),
        layout: PageLayout::Document,
        cover: CoverKind::None,
        task_done: false,
        bucket: TaskBucket::Unset,
        planned_day: String::new(),
        deadline: String::new(),
        profile_name: String::new(),
        profile_image: String::new(),
        featured: Vec::new(),
        blocks: Vec::new(),
        filings: Vec::new(),
        created: "2026-10-24".into(),
        modified: "2026-10-24".into(),
        created_by: "owner".into(),
        modified_by: "owner".into(),
        last_opened: "2026-10-24".into(),
        template_record: String::new(),
        fresh: true,
        touched: false,
        revisions: Vec::new(),
        figure_equation: String::new(),
        figure_diagram: String::new(),
        figure_chart: String::new(),
    }
}

fn text_block(id: &str, kind: BlockFace, text: &str) -> MarkedBlock {
    MarkedBlock {
        id: id.into(),
        kind,
        text: text.into(),
        indent: 0,
        level: 0,
        marks: Vec::new(),
        alignment: TextAlign::Left,
        text_color: String::new(),
        background_color: String::new(),
        collapsed: false,
        column: 0,
        language: String::new(),
        preview: PreviewPhase::Empty,
        preview_retries: 0,
    }
}

fn heading_block(id: &str, level: u8, text: &str, collapsed: bool) -> MarkedBlock {
    let mut block = text_block(id, BlockFace::Heading, text);
    block.level = level;
    block.collapsed = collapsed;
    block
}

fn words(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = None;
    for (index, ch) in text.char_indices() {
        if ch.is_ascii_alphabetic() {
            if start.is_none() {
                start = Some(index);
            }
        } else if let Some(from) = start.take() {
            out.push(&text[from..index]);
        }
    }
    if let Some(from) = start {
        out.push(&text[from..]);
    }
    out
}

fn parse_structured(source: &str) -> Vec<MarkedBlock> {
    let mut blocks = Vec::new();
    for (index, line) in source.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let id = format!("paste-{index}");
        if let Some(rest) = line.strip_prefix("### ") {
            blocks.push(heading_block(&id, 3, rest, false));
        } else if let Some(rest) = line.strip_prefix("## ") {
            blocks.push(heading_block(&id, 2, rest, false));
        } else if let Some(rest) = line.strip_prefix("# ") {
            blocks.push(heading_block(&id, 1, rest, false));
        } else if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            blocks.push(linked_block(&id, BlockFace::Bullet, rest));
        } else if let Some(rest) = numbered_rest(line) {
            blocks.push(linked_block(&id, BlockFace::Numbered, rest));
        } else {
            blocks.push(linked_block(&id, BlockFace::Paragraph, line));
        }
    }
    blocks
}

fn numbered_rest(line: &str) -> Option<&str> {
    let mut chars = line.chars();
    if !chars.next().is_some_and(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let rest = line.trim_start_matches(|ch: char| ch.is_ascii_digit());
    rest.strip_prefix(". ")
}

fn linked_block(id: &str, kind: BlockFace, source: &str) -> MarkedBlock {
    let (text, marks) = extract_link(source);
    let mut block = text_block(id, kind, &text);
    block.marks = marks;
    block
}

fn extract_link(input: &str) -> (String, Vec<InlineSpan>) {
    let Some(start) = input.find('[') else {
        return (input.to_string(), Vec::new());
    };
    let Some(mid) = input[start..].find("](") else {
        return (input.to_string(), Vec::new());
    };
    let Some(end) = input[start + mid..].find(')') else {
        return (input.to_string(), Vec::new());
    };
    let label = &input[start + 1..start + mid];
    let url = &input[start + mid + 2..start + mid + end];
    let plain = format!(
        "{}{}{}",
        &input[..start],
        label,
        &input[start + mid + end + 1..]
    );
    let span = InlineSpan {
        start,
        end: start + label.len(),
        style: SpanStyle::Link {
            href: url.to_string(),
        },
    };
    (plain, vec![span])
}

fn diff_revisions(page: &ObjectPage) -> String {
    let Some(before) = page.revisions.first() else {
        return "idle".into();
    };
    let Some(after) = page.revisions.get(1) else {
        return "idle".into();
    };
    let mut parts = vec![
        format!("rev-1:{}", before.id),
        format!("rev-2:{}", after.id),
        format!("- title:{}", before.title),
        format!("+ title:{}", after.title),
    ];
    let mut keys: BTreeSet<&str> = BTreeSet::new();
    for (key, _) in before.synced.iter().chain(after.synced.iter()) {
        keys.insert(key.as_str());
    }
    for key in keys {
        let left = synced_value(&before.synced, key);
        let right = synced_value(&after.synced, key);
        parts.push(format!("synced:{key}:{left}->{right}"));
    }
    parts.join(";")
}

fn synced_value<'a>(pairs: &'a [(String, String)], key: &str) -> &'a str {
    pairs
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
        .unwrap_or("")
}

fn export_markdown(page: &ObjectPage) -> String {
    let mut out = format!("# {}\n\n", page.title);
    if !page.description.is_empty() {
        out.push_str(&page.description);
        out.push_str("\n\n");
    }
    let mut hiding = false;
    for block in &page.blocks {
        match block.kind {
            BlockFace::Heading => {
                hiding = block.collapsed;
                let level = block.level.max(1) as usize;
                out.push_str(&"#".repeat(level));
                out.push(' ');
                out.push_str(&render_inlines(block));
                out.push_str("\n\n");
            }
            BlockFace::Paragraph
            | BlockFace::Bullet
            | BlockFace::Numbered
            | BlockFace::Code
            | BlockFace::Equation
            | BlockFace::Diagram
            | BlockFace::Chart
            | BlockFace::Bookmark
            | BlockFace::File => {
                if hiding {
                    continue;
                }
                match block.kind {
                    BlockFace::Bullet => {
                        out.push_str(&"  ".repeat(block.indent as usize));
                        out.push_str("- ");
                        out.push_str(&render_inlines(block));
                        out.push('\n');
                    }
                    BlockFace::Numbered => {
                        out.push_str("1. ");
                        out.push_str(&render_inlines(block));
                        out.push('\n');
                    }
                    BlockFace::Code => {
                        out.push_str(&format!("```{}\n{}\n```\n\n", block.language, block.text));
                    }
                    BlockFace::Equation => {
                        out.push_str(&format!("$$\n{}\n$$\n\n", block.text));
                    }
                    BlockFace::Diagram => {
                        out.push_str(&format!("```diagram\n{}\n```\n\n", block.text));
                    }
                    BlockFace::Chart => {
                        out.push_str(&format!("```chart\n{}\n```\n\n", block.text));
                    }
                    BlockFace::Bookmark | BlockFace::File => {
                        out.push_str(&format!(
                            "[{}]({})\n\n",
                            block.text,
                            preview_label(block.preview)
                        ));
                    }
                    BlockFace::Paragraph => {
                        out.push_str(&render_inlines(block));
                        out.push_str("\n\n");
                    }
                    BlockFace::Heading => {}
                }
            }
        }
    }
    out
}

fn render_inlines(block: &MarkedBlock) -> String {
    let mut text = block.text.clone();
    if let Some((start, end, href)) = block.marks.iter().find_map(|mark| {
        let SpanStyle::Link { href } = &mark.style else {
            return None;
        };
        if mark.start <= mark.end && mark.end <= block.text.len() {
            Some((mark.start, mark.end, href.clone()))
        } else {
            None
        }
    }) {
        text = format!(
            "{}[{}]({href}){}",
            &block.text[..start],
            &block.text[start..end],
            &block.text[end..]
        );
    }
    if has_full_mark(block, MarkKind::Code) {
        text = format!("`{text}`");
    }
    if has_full_mark(block, MarkKind::Underline) {
        text = format!("<u>{text}</u>");
    }
    if has_full_mark(block, MarkKind::Strike) {
        text = format!("~~{text}~~");
    }
    if has_full_mark(block, MarkKind::Italic) {
        text = format!("*{text}*");
    }
    if has_full_mark(block, MarkKind::Bold) {
        text = format!("**{text}**");
    }
    text
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MarkKind {
    Bold,
    Italic,
    Strike,
    Underline,
    Code,
}

fn has_full_mark(block: &MarkedBlock, kind: MarkKind) -> bool {
    block.marks.iter().any(|mark| {
        mark.start == 0 && mark.end == block.text.len() && span_kind(&mark.style) == Some(kind)
    })
}

fn span_kind(style: &SpanStyle) -> Option<MarkKind> {
    match style {
        SpanStyle::Bold => Some(MarkKind::Bold),
        SpanStyle::Italic => Some(MarkKind::Italic),
        SpanStyle::Strike => Some(MarkKind::Strike),
        SpanStyle::Underline => Some(MarkKind::Underline),
        SpanStyle::Code => Some(MarkKind::Code),
        SpanStyle::Link { .. } => None,
    }
}

fn layout_label(layout: PageLayout) -> &'static str {
    match layout {
        PageLayout::Document => "document",
        PageLayout::Note => "note",
        PageLayout::Task => "task",
        PageLayout::Profile => "profile",
    }
}

fn bucket_label(bucket: TaskBucket) -> &'static str {
    match bucket {
        TaskBucket::Unset => "unset",
        TaskBucket::Inbox => "inbox",
        TaskBucket::Anytime => "anytime",
        TaskBucket::Someday => "someday",
    }
}

fn cover_kind_label(cover: CoverKind) -> &'static str {
    match cover {
        CoverKind::None => "none",
        CoverKind::Solid => "solid",
        CoverKind::Gradient => "gradient",
        CoverKind::Image => "image",
    }
}

fn align_label(align: TextAlign) -> &'static str {
    match align {
        TextAlign::Left => "left",
        TextAlign::Center => "center",
        TextAlign::Right => "right",
    }
}

fn preview_label(phase: PreviewPhase) -> &'static str {
    match phase {
        PreviewPhase::Empty => "empty",
        PreviewPhase::Working => "working",
        PreviewPhase::Ready => "ready",
        PreviewPhase::Failed => "failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use automerge::ReadDoc;

    #[test]
    fn shipped_dictionary_is_mit_and_rejects_share_alike() {
        let dictionary = SpellDictionary::shipped().expect("shipped list");
        assert_eq!(dictionary.license(), "MIT");
        assert!(dictionary.contains("central"));
        assert!(!dictionary.contains("helo"));
        let rejected = SpellDictionary::parse("# license: LGPL\nword\n").unwrap_err();
        assert!(matches!(rejected, ChromeError::DictionaryLicense(_)));
        let hunspell =
            SpellDictionary::parse("# license: MIT\n# from Hunspell\nword\n").unwrap_err();
        assert!(matches!(hunspell, ChromeError::DictionaryLicense(_)));
    }

    #[test]
    fn collection_titles_use_query_objects() {
        let dir = tempfile::tempdir().expect("temp");
        let vault = VaultManager::init_or_load(dir.path()).expect("vault");
        assert!(collection_titles(&vault, "space-personal-vault", None).is_empty());
        vault
            .create_object(
                "space-personal-vault",
                ObjectType::Collection,
                "Archive",
                None,
            )
            .expect("collection");
        let titles = collection_titles(
            &vault,
            "space-personal-vault",
            Some(&QueryCapability::Owner),
        );
        assert_eq!(titles, vec!["Archive".to_string()]);
    }

    #[test]
    fn automerge_round_trip_keeps_the_open_object() {
        let mut workspace = ChromeWorkspace::demo(&[]).expect("demo");
        workspace.apply("indent");
        let bytes = workspace.doc.save();
        let restored = AutoCommit::load(&bytes).expect("load");
        let (value, _) = restored
            .get(automerge::ROOT, "objects")
            .expect("read")
            .expect("objects");
        let json = match value {
            automerge::Value::Scalar(scalar) => match scalar.as_ref() {
                automerge::ScalarValue::Str(text) => text.to_string(),
                other => panic!("objects scalar {other:?}"),
            },
            other => panic!("objects value {other:?}"),
        };
        assert!(json.contains("obj-edited"));
        assert!(json.contains("obj-fresh"));
    }
}
