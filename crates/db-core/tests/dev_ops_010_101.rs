//! Dewey: `DEV.OPS.010.101.BLD` — Dewey YAML validator & features↔roadmap sync gate.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Owner-approved 2026-12-03 / 2026-12-04; moved into `dewey.md` by CNTRL-T-006.
const APPROVED_CNTRL_T_006_IDS: &[&str] = &[
    "SHL.DOK.130.201.DSK",
    "SHL.RAL.210.206.DSK",
    "SHL.RAL.210.207.DSK",
    "CVS.SCM.010.001.DSK",
    "CVS.SCM.010.002.DSK",
    "CVS.BLK.010.002.DSK",
    "CVS.BLK.120.102.DSK",
    "CVS.BLK.110.401.DSK",
    "CVS.BLK.210.201.DSK",
    "SHL.TOP.020.001.DSK",
    "SHL.TOP.140.402.DSK",
    "SHL.TOP.150.101.DSK",
    "SHL.TOP.180.101.DSK",
    "SHL.SET.270.101.DSK",
];

/// Codes behind the Dec 10 Figma components, owner-approved 2026-12-11; every one is in
/// `dewey.md` with its Figma component name (CNTRL-T-025). The withdrawn
/// block-menu code is left out on purpose.
const APPROVED_CNTRL_T_025_IDS: &[&str] = &[
    "SHL.TTL.115.101.DSK",
    "SHL.RAL.410.101.DSK",
    "CVS.BLK.180.203.DSK",
    "CVS.BLK.180.201.DSK",
    "CVS.BLK.180.202.DSK",
    "CVS.BLK.180.204.DSK",
    "CVS.BLK.180.301.DSK",
    "SHL.RAL.430.002.DSK",
    "SHL.SET.410.001.DSK",
    "SHL.SET.410.002.DSK",
    "SHL.BNT.310.101.DSK",
    "SHL.BNT.310.102.DSK",
    "SHL.BNT.310.103.DSK",
    "SHL.BNT.310.104.DSK",
    "SHL.BNT.310.105.DSK",
    "SHL.TOP.140.402.DSK",
    "SHL.TOP.150.101.DSK",
    "SHL.TOP.180.101.DSK",
    "SHL.SET.270.101.DSK",
    "PLG.TPO.350.201.DSK",
    "SHL.RAL.210.205.DSK",
    "CVS.SCM.010.001.DSK",
    "SHL.RAL.210.006.DSK",
    "CVS.QRY.110.204.DSK",
    "CVS.QRY.120.201.DSK",
    "CVS.QRY.120.202.DSK",
    "CVS.QRY.120.203.DSK",
    "CVS.QRY.010.202.DSK",
    "CVS.BLK.140.002.DSK",
    "CVS.BLK.110.205.DSK",
    "SHL.TOP.120.301.DSK",
];

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn read_doc(root: &Path, relative: &str) -> String {
    let path = root.join(relative);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn assert_contains(haystack: &str, needle: &str, file: &str) {
    assert!(
        haystack.contains(needle),
        "{file} missing expected marker: {needle}"
    );
}

/// Names these modules had before `SHL.DOK` and `SHL.RAL`, for rows written before `dewey.md` 5.0.0.
fn dewey_legacy_module_id(id: &str) -> String {
    id.replace("SHL.DOK.", "SHL.CHN.")
        .replace("SHL.ARL.", "SHL.SPC.")
}

fn assert_dewey_contains(haystack: &str, id: &str) {
    let legacy = dewey_legacy_module_id(id);
    assert!(
        haystack.contains(id) || haystack.contains(&legacy),
        "docs/taxonomy/dewey.md missing expected marker: {id} (or legacy {legacy})"
    );
}

fn documented_module_aliases(id: &str) -> Vec<String> {
    let mut out = vec![id.to_string()];
    let legacy = dewey_legacy_module_id(id);
    if legacy != id {
        out.push(legacy);
    }
    if id == "CVS.QRY.210.101.DSK" {
        out.push("SHL.SPC.260.101.DSK".into());
        out.push("SHL.ARL.260.101.DSK".into());
    }
    out
}

/// Extract Dewey v4 IDs like `ENG.VLT.220.101.COR` from markdown.
fn extract_dewey_ids(text: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 14 < bytes.len() {
        // Look for backtick-wrapped IDs: `LLL.MMM.SSS.FFF.PPP`
        if bytes[i] == b'`' {
            if let Some(end) = text[i + 1..].find('`') {
                let candidate = &text[i + 1..i + 1 + end];
                if is_dewey_v4_id(candidate) {
                    ids.push(candidate.to_string());
                }
                i += 1 + end + 1;
                continue;
            }
        }
        i += 1;
    }
    ids.sort();
    ids.dedup();
    ids
}

fn is_dewey_v4_id(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 5 {
        return false;
    }
    let [lll, mmm, sss, fff, ppp] = [parts[0], parts[1], parts[2], parts[3], parts[4]];
    lll.len() == 3
        && lll.chars().all(|c| c.is_ascii_uppercase())
        && mmm.len() == 3
        && mmm.chars().all(|c| c.is_ascii_uppercase())
        && sss.len() == 3
        && sss.chars().all(|c| c.is_ascii_digit())
        && fff.len() == 3
        && fff.chars().all(|c| c.is_ascii_digit())
        && ppp.len() == 3
        && ppp.chars().all(|c| c.is_ascii_uppercase())
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Extract Dewey v4 IDs anywhere in text (word-bounded), matching the CNTRL-T-006 grep.
fn extract_dewey_ids_anywhere(text: &str) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 19 <= bytes.len() {
        let prev_ok = i == 0 || !is_word_byte(bytes[i - 1]);
        if prev_ok {
            if let Ok(candidate) = std::str::from_utf8(&bytes[i..i + 19]) {
                if candidate.is_ascii() && is_dewey_v4_id(candidate) {
                    let end = i + 19;
                    let next_ok = end == bytes.len() || !is_word_byte(bytes[end]);
                    if next_ok {
                        ids.insert(candidate.to_string());
                        i = end;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    ids
}

fn collect_dewey_ids_from_tree(
    root: &Path,
    dirs: &[&str],
    extensions: Option<&[&str]>,
) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for dir in dirs {
        let mut stack = vec![root.join(dir)];
        while let Some(cur) = stack.pop() {
            let Ok(entries) = fs::read_dir(&cur) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    if name == "target" || name == ".git" || name.starts_with('.') {
                        continue;
                    }
                    stack.push(path);
                    continue;
                }
                if let Some(exts) = extensions {
                    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
                    if !exts.contains(&ext) {
                        continue;
                    }
                }
                let Ok(text) = fs::read_to_string(&path) else {
                    continue;
                };
                ids.extend(extract_dewey_ids_anywhere(&text));
            }
        }
    }
    ids
}

fn load_undocumented_allowlist(root: &Path) -> BTreeSet<String> {
    let rel = "docs/testing/dewey-undocumented-allowlist.txt";
    let body = read_doc(root, rel);
    let mut ids = BTreeSet::new();
    let mut prev = String::new();
    for (idx, line) in body.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        assert!(
            is_dewey_v4_id(line),
            "{rel}:{} is not a Dewey v4 ID: {line}",
            idx + 1
        );
        assert!(
            prev.is_empty() || line > prev.as_str(),
            "{rel} must be sorted unique; {line} follows {prev}"
        );
        assert!(ids.insert(line.to_string()), "{rel} duplicate {line}");
        prev = line.to_string();
    }
    ids
}

/// UI trees outside `CentralShell` that the coded-controls check skips: separate
/// windows (`voice/`, `installed/action.slint`, the AI workspace in `agt/`) and
/// `blocks.slint`, which only the `EditorLayoutPreview` root uses.
const UNCHECKED_UI_PATHS: &[&str] = &["voice/", "agt/", "blocks.slint", "installed/action.slint"];

/// Blank out comments and the braces inside string literals so brace matching
/// sees only Slint structure. Offsets and line breaks are kept.
fn slint_structure(src: &str) -> Vec<u8> {
    let bytes = src.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"//") {
            while i < bytes.len() && bytes[i] != b'\n' {
                out[i] = b' ';
                i += 1;
            }
        } else if bytes[i..].starts_with(b"/*") {
            while i < bytes.len() && !bytes[i..].starts_with(b"*/") {
                if bytes[i] != b'\n' {
                    out[i] = b' ';
                }
                i += 1;
            }
            for _ in 0..2 {
                if i < bytes.len() {
                    out[i] = b' ';
                    i += 1;
                }
            }
        } else if bytes[i] == b'"' {
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' {
                if bytes[i] == b'\\' {
                    i += 1;
                } else if bytes[i] == b'{' || bytes[i] == b'}' {
                    out[i] = b' ';
                }
                i += 1;
            }
            i += 1;
        } else {
            i += 1;
        }
    }
    out
}

/// The text of a block with its nested blocks removed: the element's own
/// properties and handlers, not its children's.
fn direct_text(body: &[u8]) -> String {
    let mut depth = 0usize;
    let mut out = Vec::new();
    for &b in body {
        match b {
            b'{' => depth += 1,
            b'}' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(b),
            _ => {}
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The expression bound to `name:` in an element's own properties, if any.
fn bound_expression<'a>(direct: &'a str, name: &str) -> Option<&'a str> {
    let mut from = 0;
    while let Some(pos) = direct[from..].find(name) {
        let start = from + pos;
        let before_ok = start == 0
            || !direct.as_bytes()[start - 1].is_ascii_alphanumeric()
                && direct.as_bytes()[start - 1] != b'-';
        let rest = direct[start + name.len()..].trim_start();
        if before_ok && rest.starts_with(':') && !rest.starts_with(":=") {
            let expr = &rest[1..];
            return Some(expr.split(';').next().unwrap_or("").trim());
        }
        from = start + name.len();
    }
    None
}

fn string_literals(expr: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = expr.chars();
    while let Some(c) = chars.next() {
        if c == '"' {
            let mut lit = String::new();
            while let Some(c) = chars.next() {
                match c {
                    '\\' => {
                        chars.next();
                    }
                    '"' => break,
                    _ => lit.push(c),
                }
            }
            out.push(lit);
        }
    }
    out
}

/// A label literal must be a Dewey code (or a code with a legacy suffix), never
/// a phrase such as `run-import` or `Save property dialog`.
fn is_phrase_label(lit: &str) -> bool {
    let mut chars = lit.chars();
    match (chars.next(), chars.next()) {
        (Some(a), _) if a.is_ascii_lowercase() => true,
        (Some(a), Some(b)) if a.is_ascii_uppercase() && b.is_ascii_lowercase() => true,
        _ => false,
    }
}

fn slint_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            slint_files(&path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("slint") {
            out.push(path);
        }
    }
}

/// Every `TouchArea` with a click, move or pointer handler and every `TextInput`
/// in the shell UI carries a Dewey `accessible-label`, on itself or its parent
/// element, unless the line above says `// dewey-exempt: <reason>`. Label and
/// `dewey:` literals are codes, never phrases.
fn uncoded_slint_controls(root: &Path) -> Vec<String> {
    let ui = root.join("apps/central-shell/ui");
    let mut files = Vec::new();
    slint_files(&ui, &mut files);
    files.sort();
    let mut problems = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(&ui)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if UNCHECKED_UI_PATHS.iter().any(|p| rel.starts_with(p)) {
            continue;
        }
        let Ok(src) = fs::read_to_string(&path) else {
            continue;
        };
        let lines: Vec<&str> = src.lines().collect();
        let s = slint_structure(&src);
        let line_of = |offset: usize| s[..offset].iter().filter(|&&b| b == b'\n').count();
        // (element name, offset of its `{`, is an element)
        let mut stack: Vec<(String, usize, bool)> = Vec::new();
        for i in 0..s.len() {
            match s[i] {
                b'{' => {
                    let pre = String::from_utf8_lossy(&s[i.saturating_sub(160)..i]);
                    let pre = pre.trim_end();
                    let name: String = pre
                        .chars()
                        .rev()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect();
                    let before = pre[..pre.len() - name.len()].trim_end();
                    let is_element = name.starts_with(|c: char| c.is_ascii_uppercase())
                        && !before.ends_with("=>");
                    stack.push((name, i, is_element));
                }
                b'}' => {
                    let Some((name, start, is_element)) = stack.pop() else {
                        continue;
                    };
                    if !is_element || (name != "TouchArea" && name != "TextInput") {
                        continue;
                    }
                    let own = direct_text(&s[start + 1..i]);
                    if name == "TouchArea"
                        && !own.contains("clicked")
                        && !own.contains("moved")
                        && !own.contains("pointer-event")
                    {
                        continue;
                    }
                    let decl = line_of(start);
                    if decl > 0
                        && lines
                            .get(decl - 1)
                            .is_some_and(|l| l.contains("dewey-exempt:"))
                    {
                        continue;
                    }
                    let mut label = bound_expression(&own, "accessible-label").map(str::to_string);
                    if label.is_none() {
                        if let Some((_, parent, _)) = stack.iter().rev().find(|f| f.2) {
                            let parent_own = direct_text(&s[parent + 1..i]);
                            label = bound_expression(&parent_own, "accessible-label")
                                .map(str::to_string);
                        }
                    }
                    if label.is_none() {
                        problems.push(format!("{rel}:{} {name} has no Dewey label", decl + 1));
                    }
                }
                _ => {}
            }
        }
        for (idx, line) in src.lines().enumerate() {
            for key in ["accessible-label", "dewey"] {
                let Some(expr) = bound_expression(line, key) else {
                    continue;
                };
                for lit in string_literals(expr) {
                    if is_phrase_label(&lit) {
                        problems.push(format!(
                            "{rel}:{} {key} uses \"{lit}\"; use a Dewey code and accessible-value",
                            idx + 1
                        ));
                    }
                }
            }
        }
    }
    problems
}

/// Dewey: `DEV.OPS.010.101.BLD`
#[test]
fn dev_ops_010_101_dewey_yaml_validator_and_features_roadmap_sync_gate() {
    let root = workspace_root();

    let yaml_files = [
        "docs/taxonomy/v4-layers.yaml",
        "docs/taxonomy/v4-modules.yaml",
        "docs/taxonomy/v4-platforms.yaml",
        "docs/taxonomy/v4-sss-core.yaml",
        "docs/taxonomy/v4-sss-mount.yaml",
        "docs/taxonomy/v4-fff.yaml",
    ];

    for rel in yaml_files {
        let body = read_doc(&root, rel);
        assert_contains(&body, "schemaVersion: 4", rel);
        assert_contains(&body, "segment:", rel);
    }

    let platforms = read_doc(&root, "docs/taxonomy/v4-platforms.yaml");
    for code in ["COR", "DSK", "SVR", "BLD", "WEB", "MOB"] {
        assert_contains(
            &platforms,
            &format!("code: {code}"),
            "docs/taxonomy/v4-platforms.yaml",
        );
    }
    assert_contains(
        &platforms,
        "modules: [VLT, SYN, CAS, VEC, EXH]",
        "docs/taxonomy/v4-platforms.yaml",
    );
    assert_contains(
        &platforms,
        "modules: [TST, OPS]",
        "docs/taxonomy/v4-platforms.yaml",
    );

    let layers = read_doc(&root, "docs/taxonomy/v4-layers.yaml");
    for code in [
        "SHL", "CVS", "AGT", "EXT", "TOL", "PCK", "PLG", "HUB", "APP", "ENG", "DEV",
    ] {
        assert_contains(
            &layers,
            &format!("code: {code}"),
            "docs/taxonomy/v4-layers.yaml",
        );
    }

    let modules = read_doc(&root, "docs/taxonomy/v4-modules.yaml");
    for code in ["VLT", "SYN", "CAS", "VEC", "EXH", "SRV", "TST", "OPS"] {
        assert_contains(
            &modules,
            &format!("code: {code}"),
            "docs/taxonomy/v4-modules.yaml",
        );
    }

    // features↔roadmap sync: promoted (✅) IDs must not remain unchecked on the roadmap.
    let features = read_doc(&root, "docs/features.md");
    let roadmap = read_doc(&root, "docs/roadmap.md");
    let feature_ids = extract_dewey_ids(&features);
    let mut collisions = Vec::new();
    for id in &feature_ids {
        // Only treat Features rows that look promoted (contain the ID near ✅).
        let promoted = features.lines().any(|line| {
            line.contains(id.as_str())
                && (line.contains("✅") || line.contains("[x]") || line.contains("[X]"))
        });
        if !promoted {
            continue;
        }
        let still_open = roadmap.lines().any(|line| {
            line.contains(id.as_str()) && (line.contains("- [ ]") || line.contains("* [ ]"))
        });
        if still_open {
            collisions.push(id.clone());
        }
    }
    assert!(
        collisions.is_empty(),
        "features↔roadmap sync gate failed; still open on roadmap: {collisions:?}"
    );

    // Sanity: Sprint 1 engine IDs remain listed on the roadmap (not silently dropped).
    for id in [
        "ENG.VLT.210.201.COR",
        "ENG.SYN.210.401.COR",
        "ENG.CAS.210.201.COR",
        "AGT.VEC.210.101.COR",
        "ENG.EXH.210.201.COR",
        "ENG.SRV.010.201.SVR",
        "DEV.TST.010.101.BLD",
        "DEV.OPS.010.101.BLD",
    ] {
        assert_contains(&roadmap, id, "docs/roadmap.md");
    }

    // CNTRL-T-006: the 14 owner-approved codes live in the draft tree.
    let draft = read_doc(&root, "docs/taxonomy/dewey.md");
    for id in APPROVED_CNTRL_T_006_IDS {
        assert_dewey_contains(&draft, id);
    }

    // CNTRL-T-025: the Dec 10 Figma component codes live in the draft tree.
    for id in APPROVED_CNTRL_T_025_IDS {
        assert_dewey_contains(&draft, id);
    }

    // Catalog codes never move. Roadmap feature rows must not reuse them.
    let types = read_doc(&root, "docs/types-and-properties/types.md");
    let properties = read_doc(&root, "docs/types-and-properties/properties.md");
    assert_contains(
        &types,
        "`ENG.VLT.310.201.COR`",
        "docs/types-and-properties/types.md",
    );
    assert_contains(&types, "Bookmark", "docs/types-and-properties/types.md");
    assert_contains(
        &properties,
        "`ENG.VLT.320.201.COR`",
        "docs/types-and-properties/properties.md",
    );
    assert_contains(
        &properties,
        "Added date",
        "docs/types-and-properties/properties.md",
    );
    for line in roadmap.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("- [") && trimmed.contains("`ENG.VLT.310.201.COR`") {
            panic!(
                "roadmap feature row still uses ENG.VLT.310.201.COR; that code is the Bookmark type"
            );
        }
        if trimmed.starts_with("- [") && trimmed.contains("`ENG.VLT.320.201.COR`") {
            panic!(
                "roadmap feature row still uses ENG.VLT.320.201.COR; that code is the Added date property"
            );
        }
    }
    assert_contains(&roadmap, "ENG.VLT.390.201.COR", "docs/roadmap.md");
    assert_contains(&roadmap, "ENG.VLT.390.202.COR", "docs/roadmap.md");

    // Every Dewey ID used in code is documented, or is on the shrink-only allow-list.
    let code_ids = collect_dewey_ids_from_tree(
        &root,
        &["apps", "crates", "extensions", "plugins"],
        Some(&["rs", "slint"]),
    );
    let mut documented = collect_dewey_ids_from_tree(&root, &["docs/taxonomy"], None);
    documented.extend(extract_dewey_ids_anywhere(&roadmap));
    documented.extend(extract_dewey_ids_anywhere(&read_doc(
        &root,
        "docs/sprint-plan.md",
    )));
    // Type and property codes (`ENG.VLT.310`, `320`) are documented in the catalog.
    documented.extend(collect_dewey_ids_from_tree(&root, &["docs/catalog"], None));
    let is_documented = |id: &str| {
        documented.contains(id)
            || documented_module_aliases(id)
                .iter()
                .any(|alias| documented.contains(alias))
    };
    let undocumented: BTreeSet<String> = code_ids
        .iter()
        .filter(|id| !is_documented(id))
        .cloned()
        .collect();
    let allowlist = load_undocumented_allowlist(&root);
    let newly_undocumented: Vec<_> = undocumented.difference(&allowlist).cloned().collect();
    let stale_allowlist: Vec<_> = allowlist.difference(&undocumented).cloned().collect();
    assert!(
        newly_undocumented.is_empty(),
        "code uses Dewey IDs that are not in docs/taxonomy, docs/roadmap.md, docs/sprint-plan.md, \
         or docs/testing/dewey-undocumented-allowlist.txt (document the ID; do not grow the allow-list): {newly_undocumented:?}"
    );
    assert!(
        stale_allowlist.is_empty(),
        "docs/testing/dewey-undocumented-allowlist.txt may only shrink; remove IDs that are now \
         documented or unused: {stale_allowlist:?}"
    );

    // CNTRL-T-024: every clickable or typeable control in the shell reports a code.
    let uncoded = uncoded_slint_controls(&root);
    assert!(
        uncoded.is_empty(),
        "shell controls without a Dewey accessible-label (label them, or mark a backdrop \
         with `// dewey-exempt: <reason>` on the line above):\n{}",
        uncoded.join("\n")
    );
}
