//! Dewey: `ENG.OPS.060.101.BLD` — developer guide sections and link gate (#210).

use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn read(root: &Path, rel: &str) -> String {
    let path = root.join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

const EXPECTED_SECTIONS: &[&str] = &[
    "## 1. Vision",
    "## 2. Philosophy",
    "## 3. Tech stack",
    "## 4. Architecture",
    "## 5. Dewey codes",
    "## 6. From Figma to Slint",
    "## 7. Building a tool, plugin or pack",
    "## 8. How work flows",
    "## 9. Where to start",
];

/// Resolve a Markdown link target relative to `docs/developers/README.md`.
fn resolve_link(base_dir: &Path, target: &str) -> PathBuf {
    let target = target.split('#').next().unwrap_or(target).trim();
    if target.is_empty() {
        return base_dir.to_path_buf();
    }
    if target.starts_with("http://") || target.starts_with("https://") {
        return base_dir.join("__external__");
    }
    base_dir.join(target)
}

fn extract_markdown_links(text: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("](") {
        let after = &rest[start + 2..];
        let Some(end) = after.find(')') else {
            break;
        };
        let href = after[..end].trim();
        if !href.is_empty() && !href.starts_with('#') {
            links.push(href.to_string());
        }
        rest = &after[end + 1..];
    }
    links
}

fn line_disallows_bare_extensions_tool(line: &str) -> bool {
    if !line.contains("extensions/tool-") {
        return true;
    }
    line.contains("moving to `plugins/`") || line.contains("moving to `plugins`")
}

/// Dewey: `ENG.OPS.060.101.BLD`
#[test]
fn eng_ops_060_101_developer_guide_sections_and_links() {
    let root = workspace_root();
    let guide_rel = "docs/developers/README.md";
    let guide = read(&root, guide_rel);
    let base_dir = root.join("docs/developers");

    for (idx, heading) in EXPECTED_SECTIONS.iter().enumerate() {
        let pos = guide
            .find(heading)
            .unwrap_or_else(|| panic!("missing section {}: {heading}", idx + 1));
        if idx > 0 {
            let prev = EXPECTED_SECTIONS[idx - 1];
            let prev_pos = guide.find(prev).expect("previous heading");
            assert!(
                pos > prev_pos,
                "section order wrong: {heading} should follow {prev}"
            );
        }
    }

    for link in extract_markdown_links(&guide) {
        if link.starts_with("http://") || link.starts_with("https://") {
            continue;
        }
        let path = resolve_link(&base_dir, &link);
        if path.ends_with("__external__") {
            continue;
        }
        assert!(
            path.is_file(),
            "broken link in {guide_rel}: [{link}] -> {}",
            path.display()
        );
    }

    for line in guide.lines() {
        assert!(
            !line.contains("(proposed)"),
            "guide must not mark codes as proposed: {line}"
        );
        assert!(
            line_disallows_bare_extensions_tool(line),
            "extensions/tool- only allowed when noting the folder move: {line}"
        );
    }

    let readme = read(&root, "README.md");
    assert!(
        readme.contains("docs/developers/README.md"),
        "root README.md must link the developer guide"
    );
}
