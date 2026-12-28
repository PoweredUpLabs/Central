//! Fails when a Slint component exists but the running app can never show it.
//!
//! A screen built only into a demo, or never placed in the shell, compiles and
//! can pass element tests. This walks the component tree from the app's roots
//! (`CentralShell`, plus anything Rust imports in a `slint!` block) and compares
//! what is left over with `screen_reach_allowed.txt`.
//!
//! It reads source only. It cannot tell whether an `if` that guards a screen is
//! ever true, so a screenshot of the running app is still needed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component as Part, Path, PathBuf};

#[derive(Default)]
struct SlintFile {
    /// Component name to the source of its declaration.
    components: BTreeMap<String, String>,
    /// Local name to (file, name there), for imports and re-exports.
    imports: BTreeMap<String, (PathBuf, String)>,
}

type Files = BTreeMap<PathBuf, SlintFile>;
type Id = (PathBuf, String);

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Part::ParentDir => {
                out.pop();
            }
            Part::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

/// Drops comments and the contents of strings, keeping `import` paths.
fn strip(source: &str) -> String {
    let mut out = String::new();
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = ' ';
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
            }
            '"' => {
                let mut text = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => {
                            chars.next();
                        }
                        '"' => break,
                        c => text.push(c),
                    }
                }
                out.push('"');
                if text.ends_with(".slint") {
                    out.push_str(&text);
                }
                out.push('"');
            }
            c => out.push(c),
        }
    }
    out
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-'
}

/// Identifiers that are followed by `{`: element uses and `inherits` bases.
fn opened_names(body: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for (at, _) in body.match_indices('{') {
        let before = body[..at].trim_end();
        let start = before.rfind(|c| !is_word(c)).map_or(0, |i| {
            i + before[i..].chars().next().map_or(1, char::len_utf8)
        });
        if start < before.len() {
            names.insert(before[start..].to_string());
        }
    }
    names
}

/// Reads `{ A, B as C } from "x.slint"` clauses that follow `keyword`.
fn clauses(source: &str, keyword: &str, dir: &Path, out: &mut BTreeMap<String, (PathBuf, String)>) {
    for (at, _) in source.match_indices(keyword) {
        let rest = source[at + keyword.len()..].trim_start();
        let Some(rest) = rest.strip_prefix('{') else {
            continue;
        };
        let Some((list, tail)) = rest.split_once('}') else {
            continue;
        };
        let Some(tail) = tail.trim_start().strip_prefix("from") else {
            continue;
        };
        let Some(path) = tail.trim_start().strip_prefix('"') else {
            continue;
        };
        let Some((path, _)) = path.split_once('"') else {
            continue;
        };
        if path.is_empty() || path.starts_with('@') {
            continue;
        }
        let target = normalize(&dir.join(path));
        for item in list.split(',') {
            let words: Vec<&str> = item.split_whitespace().collect();
            let (there, here) = match words.as_slice() {
                [name] => (name, name),
                [name, "as", alias] => (name, alias),
                _ => continue,
            };
            out.insert(here.to_string(), (target.clone(), there.to_string()));
        }
    }
}

fn parse(path: &Path, source: &str) -> SlintFile {
    let source = strip(source);
    let dir = path.parent().unwrap_or(Path::new(""));
    let mut file = SlintFile::default();
    clauses(&source, "import", dir, &mut file.imports);
    clauses(&source, "export", dir, &mut file.imports);

    let starts: Vec<usize> = source
        .match_indices("component")
        .filter(|(at, word)| {
            !source[..*at].ends_with(is_word) && source[at + word.len()..].starts_with(' ')
        })
        .map(|(at, word)| at + word.len())
        .collect();
    for (i, &start) in starts.iter().enumerate() {
        let body = &source[start..starts.get(i + 1).copied().unwrap_or(source.len())];
        let name: String = body
            .trim_start()
            .chars()
            .take_while(|c| is_word(*c))
            .collect();
        if !name.is_empty() {
            file.components.insert(name, body.to_string());
        }
    }
    file
}

/// Follows imports until the file that declares `name`.
fn resolve(files: &Files, from: &Path, name: &str) -> Option<Id> {
    let (mut path, mut name) = (from.to_path_buf(), name.to_string());
    for _ in 0..16 {
        let file = files.get(&path)?;
        if file.components.contains_key(&name) {
            return Some((path, name));
        }
        let (next, there) = file.imports.get(&name)?;
        (path, name) = (next.clone(), there.clone());
    }
    None
}

fn unreachable(files: &Files, roots: Vec<Id>) -> Vec<Id> {
    let mut seen: BTreeSet<Id> = BTreeSet::new();
    let mut todo = roots;
    while let Some((path, name)) = todo.pop() {
        if !seen.insert((path.clone(), name.clone())) {
            continue;
        }
        let body = &files[&path].components[&name];
        todo.extend(
            opened_names(body)
                .iter()
                .filter_map(|used| resolve(files, &path, used)),
        );
    }
    files
        .iter()
        .flat_map(|(path, file)| {
            file.components
                .keys()
                .map(move |name| (path.clone(), name.clone()))
        })
        .filter(|id| !seen.contains(id))
        .collect()
}

fn walk(dir: &Path, extension: &str, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read dir").flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, extension, out);
        } else if path.extension().is_some_and(|e| e == extension) {
            out.push(path);
        }
    }
}

#[test]
fn every_component_can_be_shown_by_the_app() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ui = root.join("ui");
    let mut paths = Vec::new();
    walk(&ui, "slint", &mut paths);
    let files: Files = paths
        .iter()
        .map(|path| {
            let source = std::fs::read_to_string(path).expect("read slint");
            (path.clone(), parse(path, &source))
        })
        .collect();

    let mut roots = vec![resolve(&files, &ui.join("shell.slint"), "CentralShell")
        .expect("CentralShell is declared in ui/shell.slint")];
    let mut sources = Vec::new();
    walk(&root.join("src"), "rs", &mut sources);
    for path in sources {
        let source = std::fs::read_to_string(&path).expect("read rust");
        if !source.contains("slint::slint!") {
            continue;
        }
        let mut imports = BTreeMap::new();
        let dir = path.parent().expect("source dir");
        clauses(&source, "import", dir, &mut imports);
        roots.extend(
            imports
                .values()
                .filter_map(|(file, name)| resolve(&files, file, name)),
        );
    }

    let found: BTreeSet<String> = unreachable(&files, roots)
        .into_iter()
        .map(|(path, name)| {
            let path = path.strip_prefix(&ui).expect("under ui/");
            format!("{}::{name}", path.to_string_lossy().replace('\\', "/"))
        })
        .collect();
    let allowed: BTreeSet<String> = include_str!("screen_reach_allowed.txt")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(String::from)
        .collect();

    let new: Vec<&String> = found.difference(&allowed).collect();
    let stale: Vec<&String> = allowed.difference(&found).collect();
    assert!(
        new.is_empty() && stale.is_empty(),
        "\nThe app can never show these. Place them in the shell:\n{}\n\
         \nThese are now connected or gone. Delete them from tests/screen_reach_allowed.txt:\n{}\n",
        new.iter().map(|s| format!("  {s}\n")).collect::<String>(),
        stale.iter().map(|s| format!("  {s}\n")).collect::<String>(),
    );
}

#[test]
fn a_screen_only_a_demo_opens_is_reported() {
    let files: Files = [
        (
            "ui/shell.slint",
            r#"import { Page as Shown } from "page.slint";
               export component CentralShell inherits Window {
                   // Orphan { }
                   Text { text: "Orphan {"; }
                   if true: Shown { }
               }"#,
        ),
        (
            "ui/page.slint",
            "component Base inherits Rectangle { } export component Page inherits Base { }",
        ),
        (
            "ui/orphan.slint",
            "export component Orphan inherits Rectangle { }",
        ),
        (
            "ui/demo.slint",
            r#"import { Orphan } from "orphan.slint";
               export component Demo inherits Window { Orphan { } }"#,
        ),
    ]
    .into_iter()
    .map(|(path, source)| (PathBuf::from(path), parse(Path::new(path), source)))
    .collect();

    let roots = vec![(PathBuf::from("ui/shell.slint"), "CentralShell".into())];
    let names: Vec<String> = unreachable(&files, roots)
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    assert_eq!(names, ["Demo", "Orphan"]);
}
