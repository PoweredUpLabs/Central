//! Dewey: `DEV.OPS.080.*.BLD` — plugin layout gates (#213).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn toml_at(path: &Path) -> toml::Table {
    let body = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    body.parse::<toml::Table>()
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn package_name(cargo: &toml::Table) -> Option<String> {
    cargo
        .get("package")?
        .get("name")?
        .as_str()
        .map(str::to_string)
}

/// `(name, table)` for `[dependencies]` and every `[target.*.dependencies]`.
fn normal_deps(cargo: &toml::Table) -> Vec<(String, toml::Value)> {
    let mut out = Vec::new();
    let mut take = |t: Option<&toml::Value>| {
        if let Some(t) = t.and_then(toml::Value::as_table) {
            for (k, v) in t {
                let name = v
                    .get("package")
                    .and_then(toml::Value::as_str)
                    .unwrap_or(k)
                    .to_string();
                out.push((name, v.clone()));
            }
        }
    };
    take(cargo.get("dependencies"));
    if let Some(targets) = cargo.get("target").and_then(toml::Value::as_table) {
        for t in targets.values() {
            take(t.get("dependencies"));
        }
    }
    out
}

fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.join("Cargo.toml").is_file())
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

/// Dewey: `DEV.OPS.080.101.BLD`
#[test]
#[ignore = "Dewey 2.0.0: rewrite later"]
fn dev_ops_080_101_plugin_layout() {
    let root = workspace_root();
    let shell_cargo = fs::read_to_string(root.join("apps/central-shell/Cargo.toml")).unwrap();
    let registry = fs::read_to_string(root.join("apps/central-shell/src/plugins.rs")).unwrap();
    let exceptions: BTreeSet<String> =
        fs::read_to_string(root.join("docs/testing/plugin-core-deps-exceptions.txt"))
            .expect("docs/testing/plugin-core-deps-exceptions.txt")
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_string)
            .collect();

    let mut workspace_crates = BTreeSet::new();
    for group in ["crates", "apps", "extensions", "plugins"] {
        for dir in subdirs(&root.join(group)) {
            if let Some(name) = package_name(&toml_at(&dir.join("Cargo.toml"))) {
                workspace_crates.insert(name);
            }
        }
    }

    let mut problems = Vec::new();
    let mut plugin_packages = BTreeSet::new();
    let mut used_exceptions = BTreeSet::new();
    let plugin_dirs = subdirs(&root.join("plugins"));
    assert!(!plugin_dirs.is_empty(), "no crates under plugins/");

    for dir in &plugin_dirs {
        let short = dir.file_name().unwrap().to_string_lossy().to_string();
        let cargo = toml_at(&dir.join("Cargo.toml"));
        let pkg = package_name(&cargo).unwrap_or_default();
        plugin_packages.insert(pkg.clone());

        let manifest_path = dir.join("plugin.toml");
        if !manifest_path.is_file() {
            problems.push(format!("{pkg}: plugins/{short}/plugin.toml is missing"));
        } else {
            let manifest = toml_at(&manifest_path);
            let plugin = manifest.get("plugin");
            let id = plugin
                .and_then(|p| p.get("id"))
                .and_then(toml::Value::as_str);
            if id != Some(pkg.as_str()) {
                problems.push(format!(
                    "{pkg}: plugin.toml id is {id:?}, expected the package name"
                ));
            }
            let tier = plugin
                .and_then(|p| p.get("tier"))
                .and_then(toml::Value::as_str);
            if tier != Some("central-verified") {
                problems.push(format!(
                    "{pkg}: first-party plugin.toml must say tier = \"central-verified\", got {tier:?}"
                ));
            }
        }

        let feature = format!("plugin-{short} = [\"dep:{pkg}\"]");
        if !shell_cargo.contains(&feature) {
            problems.push(format!(
                "{pkg}: apps/central-shell/Cargo.toml needs the feature `{feature}`"
            ));
        }
        let cfg = format!("#[cfg(feature = \"plugin-{short}\")]");
        let call = format!("{}::central_plugin()", pkg.replace('-', "_"));
        let registered = registry
            .lines()
            .collect::<Vec<_>>()
            .windows(2)
            .any(|w| w[0].trim() == cfg && w[1].contains(&call));
        if !registered {
            problems.push(format!(
                "{pkg}: apps/central-shell/src/plugins.rs needs `{cfg}` above `out.push({call});`"
            ));
        }

        for (dep, _) in normal_deps(&cargo) {
            if dep == "central-plugin-sdk" || !workspace_crates.contains(&dep) {
                continue;
            }
            let line = format!("{pkg} {dep}");
            if exceptions.contains(&line) {
                used_exceptions.insert(line);
            } else {
                problems.push(format!(
                    "{pkg}: depends on workspace crate `{dep}`; plugins use only central-plugin-sdk \
                     (or list `{line}` in docs/testing/plugin-core-deps-exceptions.txt)"
                ));
            }
        }
    }

    for stale in exceptions.difference(&used_exceptions) {
        problems.push(format!(
            "docs/testing/plugin-core-deps-exceptions.txt: `{stale}` is no longer needed; remove it"
        ));
    }

    for (group, optional_ok) in [("crates", false), ("apps", true)] {
        for dir in subdirs(&root.join(group)) {
            let cargo = toml_at(&dir.join("Cargo.toml"));
            let name = package_name(&cargo).unwrap_or_default();
            for (dep, spec) in normal_deps(&cargo) {
                if !plugin_packages.contains(&dep) {
                    continue;
                }
                let optional = spec
                    .get("optional")
                    .and_then(toml::Value::as_bool)
                    .unwrap_or(false);
                if !(optional_ok && optional) {
                    problems.push(format!(
                        "{name}: {group}/ may not depend on plugin `{dep}`{}",
                        if optional_ok {
                            " unless it is optional behind a feature"
                        } else {
                            ""
                        }
                    ));
                }
            }
        }
    }

    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
