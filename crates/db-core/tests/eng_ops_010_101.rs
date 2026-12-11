//! Dewey: `ENG.OPS.010.101.BLD` — Dewey YAML validator & features↔roadmap sync gate.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Owner-approved 2026-12-03 / 2026-12-04; moved into `dewey-draft.md` by CNTRL-T-006.
const APPROVED_CNTRL_T_006_IDS: &[&str] = &[
    "SHL.CHN.130.201.DSK",
    "SHL.SPC.220.204.DSK",
    "SHL.SPC.230.105.DSK",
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
/// `dewey-draft.md` with its Figma component name (CNTRL-T-025). The withdrawn
/// block-menu code is left out on purpose.
const APPROVED_CNTRL_T_025_IDS: &[&str] = &[
    "SHL.TOP.115.101.DSK",
    "SHL.SPC.410.101.DSK",
    "CVS.BLK.180.203.DSK",
    "CVS.BLK.180.201.DSK",
    "CVS.BLK.180.202.DSK",
    "CVS.BLK.180.204.DSK",
    "CVS.BLK.180.301.DSK",
    "SHL.SPC.220.202.DSK",
    "SHL.SET.410.001.DSK",
    "SHL.SET.410.002.DSK",
    "CVS.DSH.310.101.DSK",
    "CVS.DSH.310.102.DSK",
    "CVS.DSH.310.103.DSK",
    "CVS.DSH.310.104.DSK",
    "CVS.DSH.310.105.DSK",
    "SHL.TOP.140.402.DSK",
    "SHL.TOP.150.101.DSK",
    "SHL.TOP.180.101.DSK",
    "SHL.SET.270.101.DSK",
    "TOL.TIM.350.201.DSK",
    "SHL.SPC.220.201.DSK",
    "CVS.SCM.010.001.DSK",
    "SHL.SPC.260.202.DSK",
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

/// Strip `//` comments and the inside of string literals so braces in them do not count.
fn slint_code_only(line: &str) -> String {
    let mut out = String::new();
    let mut in_str = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if in_str {
            if c == '\\' {
                chars.next();
            } else if c == '"' {
                in_str = false;
                out.push('"');
            }
            continue;
        }
        if c == '/' && chars.peek() == Some(&'/') {
            break;
        }
        if c == '"' {
            in_str = true;
        }
        out.push(c);
    }
    out
}

/// A literal that may appear in a label: a Dewey ID, an ID with a legacy `-suffix`
/// (tracked as tech debt in #159), a bare `-suffix` joined to a property, or `""`.
/// `SHL.IO` keeps its two-letter module until the follow-up remap (CNTRL-T-024 decision 7).
fn is_dewey_label_literal(s: &str) -> bool {
    if s.is_empty() {
        return true;
    }
    if let Some(rest) = s.strip_prefix('-') {
        return rest.chars().all(|c| c.is_ascii_lowercase() || c == '-');
    }
    if s.starts_with("SHL.IO.") && s.len() == 18 {
        return true;
    }
    let (id, suffix) = if s.len() > 19 && s.as_bytes()[19] == b'-' {
        (&s[..19], &s[20..])
    } else {
        (s, "")
    };
    is_dewey_v4_id(id) && suffix.chars().all(|c| c.is_ascii_lowercase() || c == '-')
}

/// A label expression passes when every string literal it can evaluate to is a Dewey ID.
/// Literals that are only compared against (`x == "callout"`) are ignored.
fn label_expression_ok(expr: &str) -> bool {
    let parts: Vec<&str> = expr.split('"').collect();
    let mut i = 1;
    while i < parts.len() {
        let before = parts[i - 1].trim_end();
        let after = parts.get(i + 1).map(|s| s.trim_start()).unwrap_or("");
        let compared = before.ends_with("==")
            || before.ends_with("!=")
            || after.starts_with("==")
            || after.starts_with("!=");
        if !compared && !is_dewey_label_literal(parts[i]) {
            return false;
        }
        i += 2;
    }
    true
}

fn line_has_label(code_line: &str) -> bool {
    code_line.contains("accessible-label:")
}

/// CNTRL-T-024: every clickable `TouchArea` and every `TextInput` under the shell UI carries a
/// Dewey label (a literal ID or a property such as `root.dewey`) on itself or its direct
/// parent, unless the line above says `// dewey-exempt: <reason>`. Literal `accessible-label`
/// and `dewey` values must be Dewey IDs. `voice/` and `agt/` are separate windows.
fn unlabelled_slint_controls(root: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let mut stack = vec![root.join("apps/central-shell/ui")];
    while let Some(cur) = stack.pop() {
        let Ok(entries) = fs::read_dir(&cur) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if name != "voice" && name != "agt" {
                    stack.push(path);
                }
                continue;
            }
            if path.extension().and_then(|s| s.to_str()) != Some("slint") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string();
            let lines: Vec<&str> = text.lines().collect();
            let code: Vec<String> = lines.iter().map(|l| slint_code_only(l)).collect();
            let opens = |s: &str| s.matches('{').count() as i32;
            let closes = |s: &str| s.matches('}').count() as i32;
            for (idx, line) in code.iter().enumerate() {
                if !line.contains("property <") {
                    for key in ["accessible-label:", "dewey:"] {
                        let Some(pos) = line.find(key) else {
                            continue;
                        };
                        if line[..pos].ends_with('-') {
                            continue;
                        }
                        let raw = lines[idx];
                        let start = raw.find(key).map(|p| p + key.len()).unwrap_or(raw.len());
                        let expr = raw[start..].split(';').next().unwrap_or("");
                        if !label_expression_ok(expr) {
                            problems.push(format!(
                                "{rel}:{}: non-Dewey label {}",
                                idx + 1,
                                expr.trim()
                            ));
                        }
                    }
                }
                let trimmed = line.trim_start();
                if trimmed.starts_with("component ") || trimmed.starts_with("export component ") {
                    continue;
                }
                let mut words =
                    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'));
                let is_input = line.contains('{') && words.clone().any(|w| w == "TextInput");
                let is_touch = line.contains('{') && words.any(|w| w == "TouchArea");
                if !is_touch && !is_input {
                    continue;
                }
                let exempt = (0..idx)
                    .rev()
                    .map(|k| lines[k].trim())
                    .find(|l| !l.is_empty())
                    .is_some_and(|l| l.starts_with("// dewey-exempt:"));
                if exempt {
                    continue;
                }
                // Walk this element's body; depth-1 lines belong to it.
                let start = line.find('{').unwrap_or(0);
                let mut depth = 0i32;
                let mut handler = false;
                let mut labelled = false;
                'body: for (k, body) in code.iter().enumerate().skip(idx) {
                    let segment = if k == idx {
                        &body[start..]
                    } else {
                        body.as_str()
                    };
                    let line_depth = depth;
                    let mut closed = false;
                    for (j, c) in segment.char_indices() {
                        match c {
                            '{' => {
                                if depth == 1 {
                                    let head = &segment[..j];
                                    if head.contains("clicked")
                                        || head.contains("pointer-event")
                                        || head.contains("moved")
                                    {
                                        handler = true;
                                    }
                                }
                                depth += 1;
                            }
                            '}' => {
                                depth -= 1;
                                if depth == 0 {
                                    closed = true;
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                    if (line_depth <= 1 || k == idx) && line_has_label(segment) {
                        labelled = true;
                    }
                    if closed {
                        break 'body;
                    }
                }
                if (is_input || handler) && !labelled {
                    // The sweep's rule: a label on the direct parent element also counts.
                    let mut d = 0i32;
                    let mut parent = None;
                    for k in (0..idx).rev() {
                        d += closes(&code[k]) - opens(&code[k]);
                        if d < 0 {
                            parent = Some(k);
                            break;
                        }
                    }
                    if let Some(pk) = parent {
                        let mut d = 0i32;
                        for (k, body) in code.iter().enumerate().take(idx).skip(pk) {
                            let segment = if k == pk {
                                &body[body.find('{').unwrap_or(0)..]
                            } else {
                                body.as_str()
                            };
                            if (d == 1 || k == pk) && line_has_label(segment) {
                                labelled = true;
                            }
                            d += opens(segment) - closes(segment);
                        }
                    }
                }
                if (is_input || handler) && !labelled {
                    let what = if is_input { "TextInput" } else { "TouchArea" };
                    problems.push(format!("{rel}:{}: {what} has no Dewey label", idx + 1));
                }
            }
        }
    }
    problems.sort();
    problems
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

/// Dewey: `ENG.OPS.010.101.BLD`
#[test]
fn eng_ops_010_101_dewey_yaml_validator_and_features_roadmap_sync_gate() {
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
        "modules: [VLT, SYN, CAS, VEC, XRT]",
        "docs/taxonomy/v4-platforms.yaml",
    );
    assert_contains(
        &platforms,
        "modules: [QAH, OPS]",
        "docs/taxonomy/v4-platforms.yaml",
    );

    let layers = read_doc(&root, "docs/taxonomy/v4-layers.yaml");
    for code in [
        "SHL", "CVS", "AGT", "MKT", "TOL", "PCK", "PLG", "HUB", "ENG",
    ] {
        assert_contains(
            &layers,
            &format!("code: {code}"),
            "docs/taxonomy/v4-layers.yaml",
        );
    }

    let modules = read_doc(&root, "docs/taxonomy/v4-modules.yaml");
    for code in ["VLT", "SYN", "CAS", "VEC", "XRT", "SRV", "QAH", "OPS"] {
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
        "ENG.VEC.210.101.COR",
        "ENG.XRT.210.201.COR",
        "ENG.SRV.010.201.SVR",
        "ENG.QAH.010.101.BLD",
        "ENG.OPS.010.101.BLD",
    ] {
        assert_contains(&roadmap, id, "docs/roadmap.md");
    }

    // CNTRL-T-006: the 14 owner-approved codes live in the draft tree.
    let draft = read_doc(&root, "docs/taxonomy/dewey-draft.md");
    for id in APPROVED_CNTRL_T_006_IDS {
        assert_contains(&draft, id, "docs/taxonomy/dewey-draft.md");
    }

    // CNTRL-T-025: the Dec 10 Figma component codes live in the draft tree.
    for id in APPROVED_CNTRL_T_025_IDS {
        assert_contains(&draft, id, "docs/taxonomy/dewey-draft.md");
    }

    // Catalog codes never move. Roadmap feature rows must not reuse them.
    let types = read_doc(&root, "docs/content-model/types.md");
    let properties = read_doc(&root, "docs/content-model/properties.md");
    assert_contains(
        &types,
        "`ENG.VLT.310.201.COR`",
        "docs/content-model/types.md",
    );
    assert_contains(&types, "Agent", "docs/content-model/types.md");
    assert_contains(
        &properties,
        "`ENG.VLT.320.201.COR`",
        "docs/content-model/properties.md",
    );
    assert_contains(
        &properties,
        "Added date",
        "docs/content-model/properties.md",
    );
    for line in roadmap.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("- [") && trimmed.contains("`ENG.VLT.310.201.COR`") {
            panic!(
                "roadmap feature row still uses ENG.VLT.310.201.COR; that code is the Agent type"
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
    let undocumented: BTreeSet<String> = code_ids.difference(&documented).cloned().collect();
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

    // CNTRL-T-024: shell controls carry their Dewey code.
    let unlabelled = unlabelled_slint_controls(&root);
    assert!(
        unlabelled.is_empty(),
        "shell controls without a Dewey label (label them, or add `// dewey-exempt: <reason>` \
         on the line above):\n{}",
        unlabelled.join("\n")
    );
}
