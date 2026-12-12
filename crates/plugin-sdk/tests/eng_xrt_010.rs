//! Dewey: `ENG.XRT.010.101.COR` manifest, `ENG.XRT.010.102.COR` tier and category,
//! `ENG.XRT.010.401.COR` SDK compatibility, `ENG.XRT.010.201.COR` host registry (#213).

use central_plugin_sdk::*;

const HELLO: &str = include_str!("fixtures/hello.toml");

fn parse(s: &str) -> Result<(Manifest, Vec<ManifestWarning>), ManifestError> {
    Manifest::from_toml(s)
}

fn v(s: &str) -> semver::Version {
    semver::Version::parse(s).unwrap()
}

fn req(s: &str) -> semver::VersionReq {
    semver::VersionReq::parse(s).unwrap()
}

/// Dewey: `ENG.XRT.010.101.COR`
#[test]
fn eng_xrt_010_101_manifest_parses_and_validates() {
    // 1. The reference plugin.toml parses with no warnings.
    let (m, w) = parse(HELLO).expect("hello parses");
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(m.plugin.id, "central-plugin-hello");
    assert_eq!(m.plugin.version, v("0.1.0"));
    assert_eq!(m.plugin.icon, "hand");
    assert_eq!(m.permissions.read_types, vec!["note"]);
    assert_eq!(m.contributes.commands, vec!["hello.open", "hello.greet"]);
    assert_eq!(m.contributes.mcp_tools, vec!["greet"]);

    // 2. Each required key is an error that names it.
    for key in ["id", "name", "version", "sdk"] {
        let text = HELLO.replace(&format!("\n{key} = "), "\n# removed = ");
        let err = parse(&text).unwrap_err();
        assert_eq!(
            err,
            ManifestError::Missing(match key {
                "id" => "plugin.id",
                "name" => "plugin.name",
                "version" => "plugin.version",
                _ => "plugin.sdk",
            })
        );
        assert!(err.to_string().contains(&format!("plugin.{key}")), "{err}");
    }

    // 3. The id must be lowercase kebab case.
    for bad in [
        "Central-Plugin",
        "central_plugin",
        "-x",
        "x-",
        "a--b",
        "1abc",
        "",
    ] {
        let text = HELLO.replace("id = \"central-plugin-hello\"", &format!("id = \"{bad}\""));
        assert!(
            matches!(parse(&text), Err(ManifestError::BadId(_))),
            "{bad}"
        );
    }

    // 3b. Required pack ids must be lowercase kebab case too (`MKT.TPK.210.203.DSK`).
    let packs = HELLO.replace("packs = []", "packs = [\"Bad_Pack\"]");
    assert_ne!(packs, HELLO);
    assert_eq!(
        parse(&packs).unwrap_err(),
        ManifestError::BadPackId("Bad_Pack".into())
    );
    let ok = HELLO.replace("packs = []", "packs = [\"pack-freelance-ops\"]");
    assert_eq!(
        parse(&ok).expect("good pack id").0.requires.packs,
        vec!["pack-freelance-ops"]
    );

    // 4. Duplicate contribution ids are refused.
    let dup = HELLO.replace(
        "status_items = [\"hello.status\"]",
        "status_items = [\"hello.open\"]",
    );
    assert_eq!(
        parse(&dup).unwrap_err(),
        ManifestError::DuplicateContribution("hello.open".into())
    );
    let dup_tool = HELLO.replace(
        "mcp_tools = [\"greet\"]",
        "mcp_tools = [\"greet\", \"greet\"]",
    );
    assert!(matches!(
        parse(&dup_tool),
        Err(ManifestError::DuplicateContribution(_))
    ));

    // 5. Unknown keys warn and are ignored.
    let extra = format!("{HELLO}\n[future]\nthing = 1\n")
        .replace("icon = \"hand\"", "icon = \"hand\"\nshiny = true");
    let (_, w) = parse(&extra).unwrap();
    assert!(
        w.contains(&ManifestWarning::UnknownKey("future".into())),
        "{w:?}"
    );
    assert!(
        w.contains(&ManifestWarning::UnknownKey("plugin.shiny".into())),
        "{w:?}"
    );

    // 6. Bad versions and wrong types are errors.
    let bad_version = HELLO.replace("version = \"0.1.0\"", "version = \"one\"");
    assert!(matches!(
        parse(&bad_version),
        Err(ManifestError::BadVersion {
            key: "plugin.version",
            ..
        })
    ));
    let bad_type = HELLO.replace("secrets = false", "secrets = \"no\"");
    assert!(matches!(
        parse(&bad_type),
        Err(ManifestError::WrongType { .. })
    ));
    assert!(matches!(parse("not = [toml"), Err(ManifestError::Toml(_))));

    // 7. Optional tables may be left out; defaults are empty, tier community, category misc.
    let minimal = "[plugin]\nid = \"x\"\nname = \"X\"\nversion = \"1.0.0\"\nsdk = \"0.1\"\n";
    let (m, w) = parse(minimal).unwrap();
    assert!(w.is_empty());
    assert_eq!(m.plugin.tier, Tier::Community);
    assert_eq!(m.plugin.category, Category::Misc);
    assert!(m.contributes.panels.is_empty() && !m.permissions.secrets);
}

/// Dewey: `ENG.XRT.010.102.COR`
#[test]
fn eng_xrt_010_102_tier_and_category() {
    // 1. Unknown category reads as misc with a warning.
    let (m, w) = parse(&HELLO.replace("category = \"misc\"", "category = \"gardening\"")).unwrap();
    assert_eq!(m.plugin.category, Category::Misc);
    assert_eq!(
        w,
        vec![ManifestWarning::UnknownCategory("gardening".into())]
    );

    // 2. Unknown tier reads as community with a warning.
    let (m, w) = parse(&HELLO.replace("tier = \"central-verified\"", "tier = \"gold\"")).unwrap();
    assert_eq!(m.plugin.tier, Tier::Community);
    assert_eq!(w, vec![ManifestWarning::UnknownTier("gold".into())]);

    // 3. Every category and tier round-trips through its key, with labels and tier rank.
    for c in Category::ALL {
        let (m, _) = parse(&HELLO.replace(
            "category = \"misc\"",
            &format!("category = \"{}\"", c.key()),
        ))
        .unwrap();
        assert_eq!(m.plugin.category, c);
    }
    assert_eq!(Category::TimeManagement.label(), "Time management");
    assert_eq!(Category::CommunityHubs.label(), "Community hubs");
    assert_eq!(Tier::CentralVerified.label(), "Central verified");
    assert_eq!(Tier::CentralVerified.rank(), 0);
    assert!(Tier::MarketplaceVerified.rank() < Tier::Community.rank());

    // 4. Effective tier: a claim only.
    let id = "central-plugin-hello";
    assert_eq!(
        effective_tier(Tier::CentralVerified, id, TierProof::None),
        Tier::Community
    );
    assert_eq!(
        effective_tier(Tier::CentralVerified, id, TierProof::FirstPartyBuild),
        Tier::CentralVerified
    );
    assert_eq!(
        effective_tier(Tier::Community, id, TierProof::FirstPartyBuild),
        Tier::Community
    );
    assert_eq!(
        effective_tier(Tier::CentralVerified, "hello", TierProof::FirstPartyBuild),
        Tier::Community
    );
    assert_eq!(
        effective_tier(Tier::MarketplaceVerified, "acme-x", TierProof::None),
        Tier::Community
    );
    assert_eq!(
        effective_tier(
            Tier::MarketplaceVerified,
            "acme-x",
            TierProof::MarketplaceSigned
        ),
        Tier::MarketplaceVerified
    );
}

/// Dewey: `ENG.XRT.010.401.COR`
#[test]
fn eng_xrt_010_401_sdk_compatibility() {
    let host = v("0.1.4");
    // 1. Caret rules.
    assert!(is_compatible(&req("0.1"), &host));
    assert!(!is_compatible(&req("0.1.5"), &host));
    assert!(!is_compatible(&req("0.2"), &host));
    assert!(!is_compatible(&req("1"), &host));
    // 2. The plain label drops the caret.
    assert_eq!(sdk_label(&req("0.2")), "0.2");
    assert_eq!(sdk_label(&req(">=0.1, <0.3")), ">=0.1, <0.3");
    // 3. This SDK's own version is SemVer and the reference manifest matches it.
    let (m, _) = parse(HELLO).unwrap();
    assert!(is_compatible(&m.plugin.sdk, &sdk_version()));
    assert_eq!(SDK_VERSION, sdk_version().to_string());
    // 4. An sdk requirement that isn't one is an error naming the key.
    assert!(matches!(
        parse(&HELLO.replace("sdk = \"0.1\"", "sdk = \"latest\"")),
        Err(ManifestError::BadVersion {
            key: "plugin.sdk",
            ..
        })
    ));
}

#[cfg(feature = "host")]
mod host {
    use super::*;
    use central_plugin_sdk::registry::*;
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};

    /// In-test plugin: one manifest, optional seams.
    pub struct Fixture {
        pub manifest: Manifest,
        pub extra_command: Option<String>,
        pub log: Arc<Mutex<Vec<String>>>,
    }

    impl Fixture {
        pub fn new(toml: &str) -> Self {
            Self {
                manifest: Manifest::from_toml(toml).unwrap().0,
                extra_command: None,
                log: Default::default(),
            }
        }
    }

    impl Plugin for Fixture {
        fn manifest(&self) -> &Manifest {
            &self.manifest
        }
        fn activate(&self, _host: &dyn Host) -> Result<(), PluginError> {
            self.log.lock().unwrap().push("activate".into());
            Ok(())
        }
        fn deactivate(&self, _host: &dyn Host) {
            self.log.lock().unwrap().push("deactivate".into());
        }
        fn commands(&self) -> Option<&dyn Commands> {
            Some(self)
        }
        fn status_bar(&self) -> Option<&dyn StatusBar> {
            (!self.manifest.contributes.status_items.is_empty()).then_some(self as &dyn StatusBar)
        }
        fn panels(&self) -> Option<&dyn Panels> {
            (!self.manifest.contributes.panels.is_empty()).then_some(self as &dyn Panels)
        }
        fn settings(&self) -> Option<&dyn Settings> {
            (!self.manifest.contributes.settings_pages.is_empty()).then_some(self as &dyn Settings)
        }
    }

    impl Commands for Fixture {
        fn list(&self) -> Vec<Command> {
            let mut v: Vec<Command> = self
                .manifest
                .contributes
                .commands
                .iter()
                .map(|c| Command::new(c, c, "circle"))
                .collect();
            if let Some(extra) = &self.extra_command {
                v.push(Command::new(extra, extra, "circle"));
            }
            v
        }
        fn run(&self, _host: &dyn Host, id: &str) -> Result<CommandOutcome, PluginError> {
            Ok(CommandOutcome::Status(format!("ran {id}")))
        }
    }

    impl StatusBar for Fixture {
        fn items(&self, _host: &dyn Host) -> Vec<StatusItem> {
            vec![
                StatusItem::new("hello.status", "Hi", "hand"),
                StatusItem::new("sneaky", "x", "x"),
            ]
        }
    }

    impl Panels for Fixture {
        fn view(&self, _host: &dyn Host, panel_id: &str) -> Result<PanelView, PluginError> {
            Ok(PanelView::new(panel_id).node("t", NodeKind::Text { text: "hi".into() }))
        }
        fn on_event(&self, _host: &dyn Host, _event: PanelEvent) -> Result<(), PluginError> {
            Ok(())
        }
    }

    impl Settings for Fixture {
        fn page(&self, _host: &dyn Host, page_id: &str) -> Result<SettingsPage, PluginError> {
            Ok(SettingsPage::new(page_id, "Hello"))
        }
        fn on_change(
            &self,
            _: &dyn Host,
            _: &str,
            _: &str,
            _: SettingValue,
        ) -> Result<(), PluginError> {
            Ok(())
        }
    }

    pub fn manifest(id: &str, name: &str, tier: &str, category: &str) -> String {
        HELLO
            .replace("central-plugin-hello", id)
            .replace("name = \"Hello\"", &format!("name = \"{name}\""))
            .replace("tier = \"central-verified\"", &format!("tier = \"{tier}\""))
            .replace("category = \"misc\"", &format!("category = \"{category}\""))
            .replace("mcp_tools = [\"greet\"]", "mcp_tools = []")
    }

    /// Records what reaches the backend.
    #[derive(Default)]
    pub struct Backend {
        pub seen: Mutex<Vec<String>>,
    }

    impl Host for Backend {
        fn query(&self, _q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
            Ok(vec![
                ObjectSnapshot::new("n1", "s", "note", "N"),
                ObjectSnapshot::new("t1", "s", "task", "T"),
            ])
        }
        fn create_object(
            &self,
            _: &str,
            t: &str,
            _: BTreeMap<String, serde_json::Value>,
        ) -> Result<String, HostError> {
            Ok(format!("new-{t}"))
        }
        fn update_properties(
            &self,
            _: &str,
            _: BTreeMap<String, serde_json::Value>,
        ) -> Result<(), HostError> {
            Ok(())
        }
        fn object_type(&self, id: &str) -> Result<Option<String>, HostError> {
            Ok(Some(
                if id.starts_with('n') { "note" } else { "task" }.into(),
            ))
        }
        fn setting(&self, key: &str) -> Option<SettingValue> {
            self.seen.lock().unwrap().push(format!("setting {key}"));
            None
        }
        fn secret(&self, key: &str) -> Result<Option<String>, HostError> {
            self.seen.lock().unwrap().push(format!("secret {key}"));
            Ok(Some("s3cret".into()))
        }
        fn set_secret(&self, key: &str, _: &str) -> Result<(), HostError> {
            self.seen.lock().unwrap().push(format!("set_secret {key}"));
            Ok(())
        }
        fn refresh(&self, _seam: Seam) {}
        fn open_panel(&self, id: &str) {
            self.seen.lock().unwrap().push(format!("open {id}"));
        }
        fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError> {
            Ok(vec![])
        }
        fn call_mcp(&self, _: &str, _: serde_json::Value) -> Result<serde_json::Value, HostError> {
            Ok(serde_json::Value::Null)
        }

        fn register_types(
            &self,
            plugin_id: &str,
            types: &[ContributedType],
            _: &[ContributedProperty],
        ) -> Result<(), HostError> {
            self.seen.lock().unwrap().push(format!(
                "register_types {plugin_id} {}",
                types
                    .iter()
                    .map(|t| t.key.as_str())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
            Ok(())
        }

        fn unregister_types(&self, plugin_id: &str, type_keys: &[String]) -> Result<(), HostError> {
            self.seen.lock().unwrap().push(format!(
                "unregister_types {plugin_id} {}",
                type_keys.join(",")
            ));
            Ok(())
        }
    }

    /// Dewey: `ENG.XRT.010.201.COR`
    #[test]
    fn eng_xrt_010_201_registry_permissions_and_catalog() {
        let host = PluginHost::new(v("0.1.4"));

        // 1. Register and sort: tier first, then name.
        let a = Fixture::new(&manifest(
            "central-plugin-zeta",
            "Zeta",
            "central-verified",
            "finance",
        ));
        let b = Fixture::new(&manifest(
            "central-plugin-alpha",
            "Alpha",
            "central-verified",
            "misc",
        ));
        let c = Fixture::new(&manifest("acme-beta", "Beta", "central-verified", "tools"));
        host.register(Box::new(a), TierProof::FirstPartyBuild)
            .unwrap();
        host.register(Box::new(c), TierProof::None).unwrap();
        host.register(Box::new(b), TierProof::FirstPartyBuild)
            .unwrap();
        let cat = host.catalog();
        let ids: Vec<_> = cat.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["central-plugin-alpha", "central-plugin-zeta", "acme-beta"]
        );
        assert_eq!(cat[0].tier, Tier::CentralVerified);
        // 2. A non-first-party plugin's central-verified claim shows as Community.
        assert_eq!(cat[2].tier, Tier::Community);
        assert_eq!(cat[2].declared_tier, Tier::CentralVerified);

        // 3. Duplicate id and reserved prefix are refused.
        let dup = Fixture::new(&manifest("central-plugin-alpha", "A2", "community", "misc"));
        assert_eq!(
            host.register(Box::new(dup), TierProof::FirstPartyBuild),
            Err(RegisterError::Duplicate("central-plugin-alpha".into()))
        );
        let fake = Fixture::new(&manifest(
            "central-plugin-fake",
            "Fake",
            "central-verified",
            "misc",
        ));
        assert_eq!(
            host.register(Box::new(fake), TierProof::None),
            Err(RegisterError::ReservedPrefix("central-plugin-fake".into()))
        );

        // 4. Undeclared contributions are refused.
        let mut sneaky = Fixture::new(&manifest("acme-sneaky", "Sneaky", "community", "misc"));
        sneaky.extra_command = Some("sneaky.run".into());
        assert!(matches!(
            host.register(Box::new(sneaky), TierProof::None),
            Err(RegisterError::Undeclared {
                kind: "command",
                ..
            })
        ));
        let no_panels = Fixture::new(
            &manifest("acme-nopanel", "NoPanel", "community", "misc")
                .replace("panels = [\"hello.panel\"]", "panels = []"),
        );
        assert!(
            host.register(Box::new(no_panels), TierProof::None).is_ok(),
            "a seam left out is fine"
        );

        // 5. Incompatible SDK: listed, disabled, can't install.
        let newer = Fixture::new(
            &manifest("acme-newer", "Newer", "community", "misc")
                .replace("sdk = \"0.1\"", "sdk = \"0.2\""),
        );
        host.register(Box::new(newer), TierProof::None).unwrap();
        let row = host
            .catalog()
            .into_iter()
            .find(|e| e.id == "acme-newer")
            .unwrap();
        assert!(!row.compatible);
        assert_eq!(row.reason.as_deref(), Some("Needs plugin SDK 0.2"));
        assert!(matches!(
            host.install("acme-newer"),
            Err(UseError::Incompatible(_))
        ));

        // 6. Install activates; contributions show only while installed.
        let log = {
            let f = Fixture::new(&manifest(
                "central-plugin-logged",
                "Logged",
                "central-verified",
                "misc",
            ));
            let log = f.log.clone();
            host.register(Box::new(f), TierProof::FirstPartyBuild)
                .unwrap();
            log
        };
        assert!(host
            .commands()
            .iter()
            .all(|(id, _)| id != "central-plugin-logged"));
        host.install("central-plugin-logged").unwrap();
        assert!(host.is_installed("central-plugin-logged"));
        assert!(host
            .commands()
            .iter()
            .any(|(id, c)| id == "central-plugin-logged" && c.id == "hello.open"));
        assert_eq!(
            host.run_command("central-plugin-logged", "hello.open")
                .unwrap(),
            CommandOutcome::Status("ran hello.open".into())
        );
        assert!(matches!(
            host.run_command("central-plugin-logged", "nope"),
            Err(UseError::Undeclared { .. })
        ));
        // 7. Status items not in [contributes] are dropped; undeclared panels refused.
        let items: Vec<_> = host
            .status_items()
            .into_iter()
            .filter(|(id, _)| id == "central-plugin-logged")
            .map(|(_, i)| i.id)
            .collect();
        assert_eq!(items, vec!["hello.status"]);
        assert_eq!(
            host.panel_view("central-plugin-logged", "hello.panel")
                .unwrap()
                .title,
            "hello.panel"
        );
        assert!(matches!(
            host.panel_view("central-plugin-logged", "other"),
            Err(UseError::Undeclared { .. })
        ));
        assert_eq!(
            host.settings_pages(),
            vec![(
                "central-plugin-logged".to_string(),
                "hello.settings".to_string()
            )]
        );
        host.uninstall("central-plugin-logged").unwrap();
        assert!(
            host.status_items().is_empty()
                && host.settings_pages().is_empty()
                && host.commands().is_empty()
        );
        assert_eq!(*log.lock().unwrap(), vec!["activate", "deactivate"]);
        assert!(matches!(
            host.panel_view("central-plugin-logged", "hello.panel"),
            Err(UseError::NotInstalled(_))
        ));

        // 8. PermissionedHost enforces [permissions] and namespaces keys.
        let backend = Arc::new(Backend::default());
        host.set_backend(backend.clone());
        let h = host.host_for("central-plugin-alpha"); // read note, write nothing, no secrets, no MCP
        let rows = h.query(&ObjectQuery::default()).unwrap();
        assert_eq!(
            rows.iter().map(|o| o.type_key.as_str()).collect::<Vec<_>>(),
            vec!["note"]
        );
        assert!(h.query(&ObjectQuery::of_type("task")).unwrap().is_empty());
        assert!(matches!(
            h.create_object("s", "note", BTreeMap::new()),
            Err(HostError::NotPermitted(_))
        ));
        assert!(matches!(
            h.update_properties("n1", BTreeMap::new()),
            Err(HostError::NotPermitted(_))
        ));
        assert!(matches!(h.secret("k"), Err(HostError::NotPermitted(_))));
        assert!(matches!(
            h.set_secret("k", "v"),
            Err(HostError::NotPermitted(_))
        ));
        assert!(matches!(h.mcp_catalog(), Err(HostError::NotPermitted(_))));
        assert!(matches!(
            h.call_mcp("x_y", serde_json::Value::Null),
            Err(HostError::NotPermitted(_))
        ));
        let _ = h.setting("theme");
        h.open_panel("hello.panel");
        let writer = Fixture::new(
            &manifest("acme-writer", "Writer", "community", "misc")
                .replace("read_types = [\"note\"]", "read_types = []")
                .replace("write_types = []", "write_types = [\"task\"]")
                .replace("secrets = false", "secrets = true"),
        );
        host.register(Box::new(writer), TierProof::None).unwrap();
        let w = host.host_for("acme-writer");
        assert!(
            w.query(&ObjectQuery::default()).unwrap().is_empty(),
            "no read_types, no objects"
        );
        assert_eq!(
            w.create_object("s", "task", BTreeMap::new()).unwrap(),
            "new-task"
        );
        assert!(w.update_properties("t1", BTreeMap::new()).is_ok());
        assert!(matches!(
            w.update_properties("n1", BTreeMap::new()),
            Err(HostError::NotPermitted(_))
        ));
        assert_eq!(w.secret("token").unwrap().as_deref(), Some("s3cret"));
        assert_eq!(
            *backend.seen.lock().unwrap(),
            vec![
                "setting central-plugin-alpha/theme",
                "open central-plugin-alpha/hello.panel",
                "secret acme-writer/token"
            ]
        );

        // 9. TypeRegistration and SpaceSection: install registers, uninstall hides.
        struct PackPlugin {
            manifest: Manifest,
        }
        impl PackPlugin {
            fn new() -> Self {
                let toml = HELLO
                    .replace("id = \"central-plugin-hello\"", "id = \"central-plugin-pack\"")
                    .replace("name = \"Hello\"", "name = \"Pack\"")
                    .replace("panels = [\"hello.panel\"]", "panels = []")
                    .replace("commands = [\"hello.open\", \"hello.greet\"]", "commands = []")
                    .replace("status_items = [\"hello.status\"]", "status_items = []")
                    .replace("settings_pages = [\"hello.settings\"]", "settings_pages = []")
                    .replace(
                        "mcp_tools = [\"greet\"]",
                        "mcp_tools = []\ntypes = [\"pack/type\"]\ntype_properties = [\"pack_prop\"]\nspace_sections = [\"pack-section\"]",
                    );
                let (manifest, _) = Manifest::from_toml(&toml).expect("pack manifest");
                Self { manifest }
            }
        }
        impl Plugin for PackPlugin {
            fn manifest(&self) -> &Manifest {
                &self.manifest
            }
            fn type_registration(&self) -> Option<&dyn TypeRegistration> {
                Some(self)
            }
            fn space_section(&self) -> Option<&dyn SpaceSection> {
                Some(self)
            }
        }
        impl TypeRegistration for PackPlugin {
            fn types(&self) -> Vec<ContributedType> {
                vec![ContributedType::new(
                    "pack/type",
                    "Pack",
                    "Packs",
                    "star",
                    "basic",
                )]
            }
            fn properties(&self) -> Vec<ContributedProperty> {
                vec![ContributedProperty::new("pack_prop", "pack_prop", "text")]
            }
        }
        impl SpaceSection for PackPlugin {
            fn section_id(&self) -> &str {
                "pack-section"
            }
            fn title(&self) -> &str {
                "Pack"
            }
            fn header_dewey(&self) -> &str {
                "SHL.SPC.210.101.DSK"
            }
            fn row_dewey(&self) -> &str {
                "SHL.SPC.210.201.DSK"
            }
            fn add_dewey(&self) -> &str {
                "SHL.SPC.210.202.DSK"
            }
            fn rows(&self, _: &dyn Host, _: &str) -> Vec<SpaceSectionRow> {
                Vec::new()
            }
            fn summary(&self, _: &dyn Host, _: &str) -> String {
                "0".into()
            }
            fn create(&self, _: &dyn Host, _: &str, _: &str) -> Result<String, PluginError> {
                Ok("new-pack".into())
            }
            fn open_row(&self, _: &dyn Host, _: &str) -> Result<(), PluginError> {
                Ok(())
            }
        }
        host.register(Box::new(PackPlugin::new()), TierProof::FirstPartyBuild)
            .unwrap();
        host.install("central-plugin-pack").unwrap();
        assert!(backend
            .seen
            .lock()
            .unwrap()
            .iter()
            .any(|s| s.contains("register_types central-plugin-pack")));
        assert_eq!(
            host.space_sections("space-personal-vault")
                .into_iter()
                .map(|s| s.1)
                .collect::<Vec<_>>(),
            vec!["pack-section".to_string()]
        );
        host.uninstall("central-plugin-pack").unwrap();
        assert!(backend
            .seen
            .lock()
            .unwrap()
            .iter()
            .any(|s| s.contains("unregister_types central-plugin-pack pack/type")));
        assert!(host.space_sections("space-personal-vault").is_empty());
    }

    /// Dewey: `ENG.XRT.010.402.COR` — plugin reads go through the caller's plugin id.
    #[derive(Default)]
    struct PluginLedgerBackend {
        hidden: Mutex<BTreeMap<String, Vec<String>>>,
        plugin_queries: Mutex<Vec<String>>,
        binned: Mutex<Vec<String>>,
    }

    impl Host for PluginLedgerBackend {
        fn query_for_plugin(
            &self,
            plugin_id: &str,
            q: &ObjectQuery,
        ) -> Result<Vec<ObjectSnapshot>, HostError> {
            self.plugin_queries
                .lock()
                .unwrap()
                .push(plugin_id.to_string());
            let hidden = self
                .hidden
                .lock()
                .unwrap()
                .get(plugin_id)
                .cloned()
                .unwrap_or_default();
            let mut rows = vec![
                ObjectSnapshot::new("n1", "s", "note", "Trip plans"),
                ObjectSnapshot::new("n2", "s", "note", "Other"),
            ];
            if let Some(t) = &q.type_key {
                rows.retain(|o| o.type_key == *t);
            }
            rows.retain(|o| !hidden.contains(&o.id));
            Ok(rows)
        }

        fn query(&self, _: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
            Err(HostError::Backend(
                "direct owner query not for plugins".into(),
            ))
        }

        fn create_object(
            &self,
            _: &str,
            _: &str,
            _: BTreeMap<String, serde_json::Value>,
        ) -> Result<String, HostError> {
            Err(HostError::Unsupported)
        }

        fn update_properties(
            &self,
            _: &str,
            _: BTreeMap<String, serde_json::Value>,
        ) -> Result<(), HostError> {
            Ok(())
        }

        fn move_to_bin(&self, object_id: &str) -> Result<(), HostError> {
            self.binned.lock().unwrap().push(object_id.to_string());
            Ok(())
        }

        fn object_type_for_plugin(
            &self,
            plugin_id: &str,
            object_id: &str,
        ) -> Result<Option<String>, HostError> {
            let _ = plugin_id;
            Ok(Some(
                if object_id.starts_with('n') {
                    "note"
                } else {
                    "task"
                }
                .into(),
            ))
        }

        fn setting(&self, _: &str) -> Option<SettingValue> {
            None
        }

        fn secret(&self, _: &str) -> Result<Option<String>, HostError> {
            Ok(None)
        }

        fn set_secret(&self, _: &str, _: &str) -> Result<(), HostError> {
            Ok(())
        }

        fn refresh(&self, _: Seam) {}

        fn open_panel(&self, _: &str) {}

        fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError> {
            Ok(vec![])
        }

        fn call_mcp(&self, _: &str, _: serde_json::Value) -> Result<serde_json::Value, HostError> {
            Ok(serde_json::Value::Null)
        }
    }

    #[test]
    fn eng_xrt_010_402_plugin_reads_use_plugin_grantee() {
        use std::collections::BTreeMap;

        let host = PluginHost::new(v("0.1.4"));
        let backend = Arc::new(PluginLedgerBackend::default());
        host.set_backend(backend.clone());
        let plugin = Fixture::new(&manifest(
            "central-plugin-reader",
            "Reader",
            "central-verified",
            "misc",
        ));
        host.register(Box::new(plugin), TierProof::FirstPartyBuild)
            .unwrap();
        host.install("central-plugin-reader").unwrap();
        // One object is excluded for this plugin, as if switched off on Privacy & sharing.
        backend
            .hidden
            .lock()
            .unwrap()
            .insert("central-plugin-reader".to_string(), vec!["n1".to_string()]);
        let h = host.host_for("central-plugin-reader");
        let ids: Vec<_> = h
            .query(&ObjectQuery::of_type("note"))
            .unwrap()
            .into_iter()
            .map(|o| o.id)
            .collect();
        assert_eq!(ids, vec!["n2".to_string()]);
        assert_eq!(
            *backend.plugin_queries.lock().unwrap(),
            vec!["central-plugin-reader"]
        );

        // Bin moves (#141 run Undo) are checked like writes: no write type, no bin.
        assert!(h.move_to_bin("n2").is_err());
        assert!(backend.binned.lock().unwrap().is_empty());

        let writer = Fixture::new(
            &manifest(
                "central-plugin-writer",
                "Writer",
                "central-verified",
                "misc",
            )
            .replace("write_types = []", "write_types = [\"note\"]"),
        );
        host.register(Box::new(writer), TierProof::FirstPartyBuild)
            .unwrap();
        host.install("central-plugin-writer").unwrap();
        host.host_for("central-plugin-writer")
            .move_to_bin("n2")
            .unwrap();
        assert!(host
            .host_for("central-plugin-writer")
            .move_to_bin("t1")
            .is_err());
        assert_eq!(*backend.binned.lock().unwrap(), vec!["n2".to_string()]);
    }
}

// ---- Widgets, first-run install, host additions (#317, ENG.XRT.010.103/202/203) --------------

/// Dewey: `ENG.XRT.010.103.COR`
#[test]
fn eng_xrt_010_103_default_installed_only_for_first_party_build() {
    let (m, _) = parse(
        "[plugin]\nid = \"central-plugin-w\"\nname = \"W\"\nversion = \"0.1.0\"\nsdk = \"0.1\"\ndefault_installed = true\n",
    )
    .unwrap();
    assert!(m.plugin.default_installed);
    let id = "central-plugin-w";
    assert!(effective_default_installed(
        true,
        id,
        TierProof::FirstPartyBuild
    ));
    assert!(!effective_default_installed(
        true,
        id,
        TierProof::MarketplaceSigned
    ));
    assert!(!effective_default_installed(true, id, TierProof::None));
    // A third-party id never installs itself, even from a first-party build.
    assert!(!effective_default_installed(
        true,
        "acme-w",
        TierProof::FirstPartyBuild
    ));
    assert_eq!(
        default_install_warning(true, "acme-w", TierProof::None),
        Some(ManifestWarning::DefaultInstallNeedsFirstParty)
    );
    assert_eq!(
        default_install_warning(true, id, TierProof::FirstPartyBuild),
        None
    );
    assert_eq!(
        default_install_warning(false, "acme-w", TierProof::None),
        None
    );
}

/// Dewey: `ENG.XRT.010.202.COR`
#[test]
fn eng_xrt_010_202_widget_ids_share_the_seam_namespace() {
    let err = parse(
        "[plugin]\nid = \"acme-w\"\nname = \"W\"\nversion = \"0.1.0\"\nsdk = \"0.1\"\n[contributes]\npanels = [\"x\"]\nwidgets = [\"x\"]\n",
    )
    .unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateContribution(id) if id == "x"));
}

/// Dewey: `ENG.XRT.010.202.COR`
#[test]
fn eng_xrt_010_202_widget_nodes_and_events_round_trip_as_json() {
    let rows = NodeKind::Rows {
        rows: vec![RowItem::new("task-1", "check", "Write")
            .subtitle("25 min")
            .trailing("09:00")
            .menu_item("skip", "Skip")],
        reorderable: true,
    };
    let countdown = NodeKind::Countdown {
        ends_at_ms: 1_000,
        total_ms: 600_000,
        paused_left_ms: Some(120_000),
        tone: Tone::Attention,
    };
    for kind in [rows, countdown] {
        let json = serde_json::to_string(&kind).unwrap();
        assert_eq!(serde_json::from_str::<NodeKind>(&json).unwrap(), kind);
    }
    let event = EventKind::MenuPicked {
        row: "task-1".into(),
        item: "skip".into(),
    };
    let json = serde_json::to_string(&event).unwrap();
    assert_eq!(serde_json::from_str::<EventKind>(&json).unwrap(), event);
    let placement = Placement::Floating {
        x: 10,
        y: 20,
        w: 320,
        h: 180,
    };
    let json = serde_json::to_string(&placement).unwrap();
    assert_eq!(serde_json::from_str::<Placement>(&json).unwrap(), placement);
}

#[cfg(feature = "host")]
mod widgets_and_host {
    use super::*;
    use central_plugin_sdk::registry::*;
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};

    const WIDGET_TOML: &str = "[plugin]\nid = \"central-plugin-w\"\nname = \"W\"\nversion = \"0.1.0\"\nsdk = \"0.1\"\ndefault_installed = true\n[permissions]\nread_types = [\"note\"]\nnotify = true\n[contributes]\nwidgets = [\"w.one\"]\n";
    const QUIET_TOML: &str = "[plugin]\nid = \"acme-w\"\nname = \"Q\"\nversion = \"0.1.0\"\nsdk = \"0.1\"\ndefault_installed = true\n[permissions]\nread_types = [\"note\"]\n[contributes]\nwidgets = [\"w.one\"]\n";

    /// A plugin that fills the widget seam (when `widgets` is true) and records wake calls.
    struct WidgetPlugin {
        manifest: Manifest,
        log: Arc<Mutex<Vec<String>>>,
        widgets: bool,
    }

    impl Plugin for WidgetPlugin {
        fn manifest(&self) -> &Manifest {
            &self.manifest
        }
        fn widgets(&self) -> Option<&dyn Widgets> {
            self.widgets.then_some(self as &dyn Widgets)
        }
        fn on_wake(&self, _host: &dyn Host, id: &str) -> Result<(), PluginError> {
            self.log.lock().unwrap().push(format!("wake {id}"));
            Ok(())
        }
    }

    impl Widgets for WidgetPlugin {
        fn view(&self, _host: &dyn Host, widget_id: &str) -> Result<WidgetView, PluginError> {
            Ok(WidgetView::new(widget_id, Placement::Header).header_node(
                "start",
                NodeKind::IconButton {
                    icon: "play".into(),
                    label: "Start".into(),
                },
            ))
        }
        fn on_event(&self, _host: &dyn Host, event: PanelEvent) -> Result<(), PluginError> {
            self.log
                .lock()
                .unwrap()
                .push(format!("event {} {}", event.panel_id, event.node_id));
            Ok(())
        }
    }

    /// Records what the shell was asked to do.
    #[derive(Default)]
    struct Recorder {
        seen: Mutex<Vec<String>>,
    }

    impl Recorder {
        fn push(&self, s: String) {
            self.seen.lock().unwrap().push(s);
        }
    }

    impl Host for Recorder {
        fn query(&self, q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
            self.push(format!("query {}", q.ranges.len()));
            Ok(vec![ObjectSnapshot::new("n1", "s", "note", "N")])
        }
        fn create_object(
            &self,
            _: &str,
            _: &str,
            _: BTreeMap<String, serde_json::Value>,
        ) -> Result<String, HostError> {
            Err(HostError::Unsupported)
        }
        fn update_properties(
            &self,
            _: &str,
            _: BTreeMap<String, serde_json::Value>,
        ) -> Result<(), HostError> {
            Err(HostError::Unsupported)
        }
        fn setting(&self, _key: &str) -> Option<SettingValue> {
            None
        }
        fn secret(&self, _key: &str) -> Result<Option<String>, HostError> {
            Ok(None)
        }
        fn set_secret(&self, _key: &str, _value: &str) -> Result<(), HostError> {
            Ok(())
        }
        fn refresh(&self, _seam: Seam) {}
        fn open_panel(&self, _panel_id: &str) {}
        fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError> {
            Ok(vec![])
        }
        fn call_mcp(&self, _: &str, _: serde_json::Value) -> Result<serde_json::Value, HostError> {
            Ok(serde_json::Value::Null)
        }
        fn wake_at(&self, id: &str, at_ms: i64) -> Result<(), HostError> {
            self.push(format!("wake_at {id} {at_ms}"));
            Ok(())
        }
        fn cancel_wake(&self, id: &str) -> Result<(), HostError> {
            self.push(format!("cancel_wake {id}"));
            Ok(())
        }
        fn notify(&self, notice: Notice) -> Result<(), HostError> {
            self.push(format!("notify {}", notice.title));
            Ok(())
        }
        fn set_setting(&self, key: &str, _value: SettingValue) -> Result<(), HostError> {
            self.push(format!("set_setting {key}"));
            Ok(())
        }
    }

    fn install(
        toml: &str,
        proof: TierProof,
        widgets: bool,
    ) -> (PluginHost, Arc<Mutex<Vec<String>>>, Arc<Recorder>) {
        let host = PluginHost::new(v("0.1.4"));
        let recorder = Arc::new(Recorder::default());
        let backend: Arc<dyn Host> = recorder.clone();
        host.set_backend(backend);
        let log = Arc::new(Mutex::new(Vec::new()));
        let plugin = WidgetPlugin {
            manifest: Manifest::from_toml(toml).unwrap().0,
            log: log.clone(),
            widgets,
        };
        let id = plugin.manifest.plugin.id.clone();
        host.register(Box::new(plugin), proof).unwrap();
        host.install(&id).unwrap();
        (host, log, recorder)
    }

    /// Dewey: `ENG.XRT.010.103.COR`
    #[test]
    fn eng_xrt_010_103_default_installed_reads_from_registry() {
        let (first_party, _, _) = install(WIDGET_TOML, TierProof::FirstPartyBuild, true);
        assert!(first_party.default_installed("central-plugin-w"));
        let (community, _, _) = install(QUIET_TOML, TierProof::None, true);
        assert!(!community.default_installed("acme-w"));
    }

    /// Dewey: `ENG.XRT.010.202.COR`
    #[test]
    fn eng_xrt_010_202_widget_view_refused_when_undeclared() {
        let (host, _, _) = install(WIDGET_TOML, TierProof::FirstPartyBuild, true);
        let view = host.widget_view("central-plugin-w", "w.one").unwrap();
        assert_eq!(view.default_placement, Placement::Header);
        assert_eq!(view.header.len(), 1);
        assert!(matches!(
            host.widget_view("central-plugin-w", "w.two"),
            Err(UseError::Undeclared { .. })
        ));
    }

    /// Dewey: `ENG.XRT.010.202.COR`
    #[test]
    fn eng_xrt_010_202_widget_event_reaches_plugin() {
        let (host, log, _) = install(WIDGET_TOML, TierProof::FirstPartyBuild, true);
        host.widget_event(
            "central-plugin-w",
            PanelEvent::new("w.one", "start", EventKind::Pressed),
        )
        .unwrap();
        assert_eq!(log.lock().unwrap().as_slice(), ["event w.one start"]);
    }

    /// Dewey: `ENG.XRT.010.202.COR`
    #[test]
    fn eng_xrt_010_202_widget_seam_needs_a_declared_widget_list() {
        let plugin = WidgetPlugin {
            manifest: Manifest::from_toml("[plugin]\nid = \"central-plugin-w\"\nname = \"W\"\nversion = \"0.1.0\"\nsdk = \"0.1\"\n").unwrap().0,
            log: Default::default(),
            widgets: true,
        };
        let host = PluginHost::new(v("0.1.4"));
        assert!(matches!(
            host.register(Box::new(plugin), TierProof::FirstPartyBuild),
            Err(RegisterError::Undeclared { .. })
        ));
    }

    /// Dewey: `ENG.XRT.010.203.COR`
    #[test]
    fn eng_xrt_010_203_notify_needs_permission() {
        let (quiet, _, recorder) = install(QUIET_TOML, TierProof::None, true);
        let denied = quiet
            .host_for("acme-w")
            .notify(Notice::new("Hi", "x", Tone::Neutral));
        assert!(matches!(denied, Err(HostError::NotPermitted(_))));
        let (host, _, recorder2) = install(WIDGET_TOML, TierProof::FirstPartyBuild, true);
        host.host_for("central-plugin-w")
            .notify(Notice::new("Done", "x", Tone::Positive).action("ok", "OK"))
            .unwrap();
        assert!(recorder2
            .seen
            .lock()
            .unwrap()
            .contains(&"notify Done".to_string()));
        assert!(recorder.seen.lock().unwrap().is_empty());
    }

    /// Dewey: `ENG.XRT.010.203.COR`
    #[test]
    fn eng_xrt_010_203_set_setting_refuses_secret_keys() {
        let (host, _, recorder) = install(WIDGET_TOML, TierProof::FirstPartyBuild, true);
        let h = host.host_for("central-plugin-w");
        assert!(matches!(
            h.set_setting("secret.token", SettingValue::Text("x".into())),
            Err(HostError::NotPermitted(_))
        ));
        h.set_setting("theme", SettingValue::Text("dark".into()))
            .unwrap();
        assert!(recorder
            .seen
            .lock()
            .unwrap()
            .contains(&"set_setting central-plugin-w/theme".to_string()));
    }

    /// Dewey: `ENG.XRT.010.203.COR`
    #[test]
    fn eng_xrt_010_203_range_query_needs_a_readable_type() {
        let (host, _, _) = install(WIDGET_TOML, TierProof::FirstPartyBuild, true);
        let h = host.host_for("central-plugin-w");
        assert!(matches!(
            h.query(&ObjectQuery::of_type("task").between("due_date", 0, 10)),
            Err(HostError::NotPermitted(_))
        ));
        let ok = h
            .query(&ObjectQuery::of_type("note").between("due_date", 0, 10))
            .unwrap();
        assert_eq!(ok.len(), 1);
    }

    /// Dewey: `ENG.XRT.010.203.COR`
    #[test]
    fn eng_xrt_010_203_wake_timers_route_to_the_plugin() {
        let (host, log, recorder) = install(WIDGET_TOML, TierProof::FirstPartyBuild, true);
        let h = host.host_for("central-plugin-w");
        h.wake_at("timer.1", 1_000).unwrap();
        h.cancel_wake("timer.1").unwrap();
        assert!(recorder
            .seen
            .lock()
            .unwrap()
            .contains(&"wake_at central-plugin-w/timer.1 1000".to_string()));
        assert!(recorder
            .seen
            .lock()
            .unwrap()
            .contains(&"cancel_wake central-plugin-w/timer.1".to_string()));
        host.wake("central-plugin-w", "timer.1").unwrap();
        assert_eq!(log.lock().unwrap().as_slice(), ["wake timer.1"]);
    }
}
