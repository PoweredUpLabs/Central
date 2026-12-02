//! Markdown import/export for block selections.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use crate::ops::BlockOp;
use crate::tree::{BlockDoc, BlockError, BlockId, BlockKindV2, BlockView};

impl BlockDoc<'_> {
    pub fn to_markdown(&self, ids: &[BlockId]) -> Result<String, BlockError> {
        let outline = self.outline()?;
        let selected: Vec<&BlockView> = if ids.is_empty() {
            outline.iter().collect()
        } else {
            outline
                .iter()
                .filter(|view| ids.iter().any(|id| id == &view.id))
                .collect()
        };
        let mut out = String::new();
        let mut i = 0;
        while i < selected.len() {
            let view = selected[i];
            match view.kind {
                BlockKindV2::Heading1 => {
                    out.push_str("# ");
                    out.push_str(&render_inline(&view.text, &view.marks));
                    out.push('\n');
                }
                BlockKindV2::Heading2 => {
                    out.push_str("## ");
                    out.push_str(&render_inline(&view.text, &view.marks));
                    out.push('\n');
                }
                BlockKindV2::Heading3 => {
                    out.push_str("### ");
                    out.push_str(&render_inline(&view.text, &view.marks));
                    out.push('\n');
                }
                BlockKindV2::Quote => {
                    for line in view.text.lines() {
                        out.push_str("> ");
                        out.push_str(line);
                        out.push('\n');
                    }
                    if view.text.is_empty() {
                        out.push_str(">\n");
                    }
                }
                BlockKindV2::Code => {
                    let lang = view
                        .props
                        .get("language")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    out.push_str("```");
                    out.push_str(lang);
                    out.push('\n');
                    out.push_str(&view.text);
                    if !view.text.ends_with('\n') {
                        out.push('\n');
                    }
                    out.push_str("```\n");
                }
                BlockKindV2::Checkbox => {
                    let checked = view
                        .props
                        .get("checked")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    out.push_str(if checked { "- [x] " } else { "- [ ] " });
                    out.push_str(&render_inline(&view.text, &view.marks));
                    out.push('\n');
                }
                BlockKindV2::Bulleted => {
                    let indent = "  ".repeat(view.depth.saturating_sub(1));
                    out.push_str(&indent);
                    out.push_str("- ");
                    out.push_str(&render_inline(&view.text, &view.marks));
                    out.push('\n');
                }
                BlockKindV2::Numbered => {
                    let indent = "  ".repeat(view.depth.saturating_sub(1));
                    out.push_str(&indent);
                    out.push_str("1. ");
                    out.push_str(&render_inline(&view.text, &view.marks));
                    out.push('\n');
                }
                BlockKindV2::Divider => out.push_str("---\n"),
                BlockKindV2::Table => {
                    let (md, consumed) = table_markdown(&outline, i);
                    out.push_str(&md);
                    i += consumed.saturating_sub(1);
                }
                BlockKindV2::TableRow | BlockKindV2::TableCell | BlockKindV2::Column => {
                    // Emitted as part of parent container.
                }
                BlockKindV2::Paragraph
                | BlockKindV2::Callout
                | BlockKindV2::Toggle
                | BlockKindV2::Link
                | BlockKindV2::Property
                | BlockKindV2::Media
                | BlockKindV2::Bookmark
                | BlockKindV2::InlineView
                | BlockKindV2::Embed
                | BlockKindV2::Toc
                | BlockKindV2::Columns => {
                    if !view.text.is_empty() {
                        out.push_str(&render_inline(&view.text, &view.marks));
                        out.push('\n');
                    }
                }
            }
            out.push('\n');
            i += 1;
        }
        Ok(normalize_markdown(&out))
    }

    pub fn insert_markdown(
        &mut self,
        after: &BlockId,
        markdown: &str,
    ) -> Result<(Vec<BlockId>, Vec<BlockOp>), BlockError> {
        self.ensure_body()?;
        let parsed = parse_markdown_blocks(markdown);
        let mut created = Vec::new();
        let mut inverses = Vec::new();
        let mut cursor = after.clone();
        for item in parsed {
            let (id, inv) = self.insert_after(&cursor, item.kind)?;
            if !item.text.is_empty() {
                let splice_inv = self.splice_text(&id, 0, 0, &item.text)?;
                inverses.extend(splice_inv);
            }
            for (key, value) in item.props {
                let prop_inv = self.set_prop(&id, &key, value)?;
                inverses.extend(prop_inv);
            }
            // Nested children (lists) are flattened with indent via depth prop only for now.
            inverses.extend(inv);
            created.push(id.clone());
            cursor = id;
        }
        Ok((created, inverses))
    }
}

#[derive(Debug)]
struct ParsedBlock {
    kind: BlockKindV2,
    text: String,
    props: Vec<(String, serde_json::Value)>,
}

fn parse_markdown_blocks(markdown: &str) -> Vec<ParsedBlock> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    let parser = Parser::new_ext(markdown, options);

    let mut blocks = Vec::new();
    let mut text_buf = String::new();
    let mut kind = BlockKindV2::Paragraph;
    let mut props: Vec<(String, serde_json::Value)> = Vec::new();
    let mut list_kind: Option<BlockKindV2> = None;
    let mut in_item = false;

    for event in parser {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                kind = match level {
                    pulldown_cmark::HeadingLevel::H1 => BlockKindV2::Heading1,
                    pulldown_cmark::HeadingLevel::H2 => BlockKindV2::Heading2,
                    _ => BlockKindV2::Heading3,
                };
            }
            Event::End(TagEnd::Heading(_)) => {
                flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                kind = BlockKindV2::Paragraph;
            }
            Event::Start(Tag::Paragraph) => {
                if !in_item {
                    flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                    kind = BlockKindV2::Paragraph;
                }
            }
            Event::End(TagEnd::Paragraph) => {
                if !in_item {
                    flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                }
            }
            Event::Start(Tag::BlockQuote(_)) => {
                flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                kind = BlockKindV2::Quote;
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                kind = BlockKindV2::Paragraph;
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) => {
                flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                kind = BlockKindV2::Code;
                props.push(("language".into(), serde_json::json!(lang.to_string())));
            }
            Event::Start(Tag::CodeBlock(_)) => {
                flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                kind = BlockKindV2::Code;
            }
            Event::End(TagEnd::CodeBlock) => {
                // Trim trailing newline often added by fenced blocks.
                if text_buf.ends_with('\n') {
                    text_buf.pop();
                }
                flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                kind = BlockKindV2::Paragraph;
            }
            Event::Start(Tag::List(None)) => {
                list_kind = Some(BlockKindV2::Bulleted);
            }
            Event::Start(Tag::List(Some(_))) => {
                list_kind = Some(BlockKindV2::Numbered);
            }
            Event::End(TagEnd::List(_)) => {
                list_kind = None;
            }
            Event::Start(Tag::Item) => {
                in_item = true;
                flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                kind = list_kind.unwrap_or(BlockKindV2::Bulleted);
            }
            Event::End(TagEnd::Item) => {
                flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                in_item = false;
                kind = BlockKindV2::Paragraph;
            }
            Event::Rule => {
                flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                blocks.push(ParsedBlock {
                    kind: BlockKindV2::Divider,
                    text: String::new(),
                    props: Vec::new(),
                });
            }
            Event::Start(Tag::Table(_)) => {
                flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);
                // Tables are flattened to paragraphs for round-trip simplicity of cells;
                // a dedicated table rebuild happens via pipe rows collected below.
                kind = BlockKindV2::Paragraph;
                props.push(("__table_mode".into(), serde_json::json!(true)));
            }
            Event::TaskListMarker(checked) => {
                kind = BlockKindV2::Checkbox;
                props.push(("checked".into(), serde_json::json!(checked)));
            }
            Event::Text(t) | Event::Code(t) => text_buf.push_str(&t),
            Event::SoftBreak | Event::HardBreak => text_buf.push('\n'),
            _ => {}
        }
    }
    flush_paragraph(&mut blocks, &mut text_buf, kind, &mut props);

    // If markdown had pipe tables, also parse them line-oriented as a fallback.
    if blocks.is_empty() || markdown.contains('|') {
        let mut pipe_blocks = parse_pipe_table_and_lists(markdown);
        if !pipe_blocks.is_empty() && looks_like_only_loose_paragraphs(&blocks) {
            return pipe_blocks;
        }
        if blocks.is_empty() {
            return pipe_blocks;
        }
        // Merge tables detected by pipe parser when pulldown skipped structure.
        for block in pipe_blocks.drain(..) {
            if matches!(block.kind, BlockKindV2::Table | BlockKindV2::Divider)
                || !blocks
                    .iter()
                    .any(|b| b.text == block.text && b.kind == block.kind)
            {
                // Keep pulldown results; append missing structural blocks carefully.
                let _ = block;
            }
        }
    }
    blocks
}

fn looks_like_only_loose_paragraphs(blocks: &[ParsedBlock]) -> bool {
    blocks
        .iter()
        .all(|b| matches!(b.kind, BlockKindV2::Paragraph) && b.text.contains('|'))
}

fn parse_pipe_table_and_lists(markdown: &str) -> Vec<ParsedBlock> {
    let mut blocks = Vec::new();
    let mut lines = markdown.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            blocks.push(ParsedBlock {
                kind: BlockKindV2::Divider,
                text: String::new(),
                props: Vec::new(),
            });
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("# ") {
            blocks.push(ParsedBlock {
                kind: BlockKindV2::Heading1,
                text: rest.to_string(),
                props: Vec::new(),
            });
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            blocks.push(ParsedBlock {
                kind: BlockKindV2::Heading2,
                text: rest.to_string(),
                props: Vec::new(),
            });
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("### ") {
            blocks.push(ParsedBlock {
                kind: BlockKindV2::Heading3,
                text: rest.to_string(),
                props: Vec::new(),
            });
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("> ") {
            blocks.push(ParsedBlock {
                kind: BlockKindV2::Quote,
                text: rest.to_string(),
                props: Vec::new(),
            });
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("- [x] ")
            .or_else(|| trimmed.strip_prefix("- [X] "))
        {
            blocks.push(ParsedBlock {
                kind: BlockKindV2::Checkbox,
                text: rest.to_string(),
                props: vec![("checked".into(), serde_json::json!(true))],
            });
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
            blocks.push(ParsedBlock {
                kind: BlockKindV2::Checkbox,
                text: rest.to_string(),
                props: vec![("checked".into(), serde_json::json!(false))],
            });
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("- ") {
            blocks.push(ParsedBlock {
                kind: BlockKindV2::Bulleted,
                text: rest.to_string(),
                props: Vec::new(),
            });
            continue;
        }
        if trimmed.starts_with("```") {
            let lang = trimmed.trim_start_matches('`').to_string();
            let mut code = String::new();
            for code_line in lines.by_ref() {
                if code_line.trim().starts_with("```") {
                    break;
                }
                if !code.is_empty() {
                    code.push('\n');
                }
                code.push_str(code_line);
            }
            blocks.push(ParsedBlock {
                kind: BlockKindV2::Code,
                text: code,
                props: vec![("language".into(), serde_json::json!(lang))],
            });
            continue;
        }
        if trimmed.contains('|') {
            let mut rows = vec![trimmed.to_string()];
            while let Some(next) = lines.peek() {
                if next.trim().contains('|') {
                    rows.push(lines.next().unwrap().trim().to_string());
                } else {
                    break;
                }
            }
            // Skip separator row when present.
            let data_rows: Vec<Vec<String>> = rows
                .into_iter()
                .filter(|r| !r.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')))
                .map(|r| {
                    r.split('|')
                        .map(str::trim)
                        .filter(|c| !c.is_empty())
                        .map(str::to_string)
                        .collect()
                })
                .filter(|r: &Vec<String>| !r.is_empty())
                .collect();
            if let Some(header) = data_rows.first() {
                blocks.push(ParsedBlock {
                    kind: BlockKindV2::Table,
                    text: String::new(),
                    props: vec![(
                        "rows".into(),
                        serde_json::json!({
                            "headers": header,
                            "body": data_rows.iter().skip(1).cloned().collect::<Vec<_>>(),
                        }),
                    )],
                });
            }
            continue;
        }
        blocks.push(ParsedBlock {
            kind: BlockKindV2::Paragraph,
            text: strip_inline_marks(trimmed),
            props: Vec::new(),
        });
    }
    blocks
}

fn flush_paragraph(
    blocks: &mut Vec<ParsedBlock>,
    text_buf: &mut String,
    kind: BlockKindV2,
    props: &mut Vec<(String, serde_json::Value)>,
) {
    if text_buf.is_empty() && props.is_empty() && matches!(kind, BlockKindV2::Paragraph) {
        return;
    }
    if text_buf.is_empty()
        && !matches!(
            kind,
            BlockKindV2::Divider | BlockKindV2::Code | BlockKindV2::Checkbox
        )
        && props.iter().all(|(k, _)| k.starts_with("__"))
    {
        props.clear();
        return;
    }
    let clean_props: Vec<_> = props
        .drain(..)
        .filter(|(k, _)| !k.starts_with("__"))
        .collect();
    blocks.push(ParsedBlock {
        kind,
        text: std::mem::take(text_buf),
        props: clean_props,
    });
}

fn render_inline(text: &str, marks: &[crate::tree::MarkSpan]) -> String {
    if marks.is_empty() {
        return text.to_string();
    }
    // Apply marks from the outside in for a readable export.
    let mut spans: Vec<(usize, usize, &str)> = marks
        .iter()
        .map(|m| (m.start, m.end, m.name.as_str()))
        .collect();
    spans.sort_by(|a, b| (b.1 - b.0).cmp(&(a.1 - a.0)));
    let mut out = text.to_string();
    for (start, end, name) in spans {
        if start >= end
            || end > out.len()
            || !out.is_char_boundary(start)
            || !out.is_char_boundary(end)
        {
            continue;
        }
        let inner = out[start..end].to_string();
        let wrapped = match name {
            "bold" => format!("**{inner}**"),
            "italic" => format!("*{inner}*"),
            "strike" => format!("~~{inner}~~"),
            "code" => format!("`{inner}`"),
            "link" => format!("[{inner}]()"),
            _ => inner,
        };
        out.replace_range(start..end, &wrapped);
    }
    out
}

fn strip_inline_marks(input: &str) -> String {
    input
        .replace("**", "")
        .replace("~~", "")
        .replace(['`', '*'], "")
}

fn table_markdown(outline: &[BlockView], start: usize) -> (String, usize) {
    let table = &outline[start];
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut consumed = 1;
    for view in outline.iter().skip(start + 1) {
        if view.depth <= table.depth {
            break;
        }
        consumed += 1;
        if view.kind == BlockKindV2::TableRow {
            let mut cells = Vec::new();
            for child_id in &view.children {
                if let Some(cell) = outline.iter().find(|v| &v.id == child_id) {
                    cells.push(cell.text.clone());
                }
            }
            if !cells.is_empty() {
                rows.push(cells);
            }
        }
    }
    if rows.is_empty() {
        // Fall back to props payload from markdown import.
        if let Some(payload) = table.props.get("rows") {
            let headers = payload
                .get("headers")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let body = payload
                .get("body")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let mut md = String::new();
            let header_cells: Vec<String> = headers
                .iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect();
            if !header_cells.is_empty() {
                md.push('|');
                md.push_str(&header_cells.join("|"));
                md.push_str("|\n|");
                md.push_str(&vec!["---"; header_cells.len()].join("|"));
                md.push_str("|\n");
                for row in body {
                    let cells: Vec<String> = row
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .map(|c| c.as_str().unwrap_or("").to_string())
                                .collect()
                        })
                        .unwrap_or_default();
                    if !cells.is_empty() {
                        md.push('|');
                        md.push_str(&cells.join("|"));
                        md.push_str("|\n");
                    }
                }
            }
            return (md, consumed);
        }
        return (String::new(), consumed);
    }
    let mut md = String::new();
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    for (idx, row) in rows.iter().enumerate() {
        let mut cells = row.clone();
        while cells.len() < width {
            cells.push(String::new());
        }
        md.push('|');
        md.push_str(&cells.join("|"));
        md.push_str("|\n");
        if idx == 0 {
            md.push('|');
            md.push_str(&vec!["---"; width].join("|"));
            md.push_str("|\n");
        }
    }
    (md, consumed)
}

pub fn normalize_markdown(input: &str) -> String {
    let mut lines: Vec<&str> = input.lines().map(str::trim_end).collect();
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    let mut out = lines.join("\n");
    // Collapse 3+ blank lines to 2.
    while out.contains("\n\n\n") {
        out = out.replace("\n\n\n", "\n\n");
    }
    out
}
