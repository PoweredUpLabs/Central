//! Dewey: `SHL.SPC.210.101.DSK` — Space Agents section lists `system/agent` objects.

mod common;

#[test]
fn shl_spc_210_101_agents_section_lists_system_agents() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
        let agent = vault
            .create_object(
                common::SPACE,
                db_core::ObjectType::Agent,
                "Pepper",
                None,
            )
            .expect("agent");
        assert_eq!(agent.object_type, db_core::ObjectType::Agent);
        let snapshot = common::reload(&vault);
        assert_eq!(snapshot.sidebar.agents.len(), 1);
        assert_eq!(snapshot.sidebar.agents[0].name, "Pepper");
        assert!(snapshot.space_agents_summary.contains("Pepper"));
        common::bind(&window, &snapshot);

        let section = common::labeled(&window, "SHL.SPC.210.101.DSK");
        assert_eq!(section.len(), 1);
        let summary = common::accessible_text(section[0].accessible_value());
        assert_eq!(summary, snapshot.space_agents_summary);
        assert!(summary.contains("Pepper"), "{summary}");
    });
}
