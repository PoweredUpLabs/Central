//! Dewey test `shl_cfl_410_501_conflict_pick_winner_card`.

use db_core::{ManagedDoc, ObjectType, PropertyValue, Visibility};

include!("../harness.rs");

pub fn shl_cfl_410_501_conflict_pick_winner_card() {
    run(|window| async move {
        let mut node_a = ManagedDoc::new(
            "person-alice",
            "space-shared",
            ObjectType::Profile,
            Visibility::SharedSpace,
        )
        .expect("doc")
        .with_actor_id(&[1u8; 16]);
        node_a
            .set_property(false, "full_name", PropertyValue::Text("Alice V.".into()))
            .expect("seed");
        let mut node_b = node_a.fork_with_actor(&[2u8; 16]).expect("fork");
        node_a
            .set_property(
                false,
                "email",
                PropertyValue::Text("alice@central.local".into()),
            )
            .expect("local edit");
        node_b
            .set_property(
                false,
                "email",
                PropertyValue::Text("alice@example.org".into()),
            )
            .expect("remote edit");
        let conflicts = node_a.merge_remote(&mut node_b).expect("merge");
        assert_eq!(conflicts.len(), 1);
        let branches: Vec<String> = conflicts[0]
            .branches
            .iter()
            .map(|value| match value {
                PropertyValue::Text(text) => text.clone(),
                other => panic!("expected text branch, got {other:?}"),
            })
            .collect();
        assert_eq!(branches.len(), 2);

        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        bridge.set_conflict_object_id(conflicts[0].object_id.clone().into());
        bridge.set_conflict_property(conflicts[0].property_key.clone().into());
        bridge.set_conflict_branch_0(branches[0].clone().into());
        bridge.set_conflict_branch_1(branches[1].clone().into());
        bridge.set_conflict_open(true);
        bridge.set_conflict_resolution("open".into());
        bridge.set_conflict_selected_branch(-1);
        assert_value(&window, "SHL.CFL.410.501.DSK", "open|email|2");

        click_id(&window, "AgtConflictCard::pick-branch-0").await;
        assert_value(&window, "SHL.CFL.410.501.DSK", "open|email|2");
        assert_eq!(bridge.get_conflict_selected_branch(), 0);
        let branch0 = i_slint_backend_testing::ElementHandle::find_by_element_id(
            &window,
            "AgtConflictCard::pick-branch-0",
        )
        .next()
        .expect("branch 0");
        let branch1 = i_slint_backend_testing::ElementHandle::find_by_element_id(
            &window,
            "AgtConflictCard::pick-branch-1",
        )
        .next()
        .expect("branch 1");
        assert_eq!(branch0.accessible_checked(), Some(true));
        assert_eq!(branch1.accessible_checked(), Some(false));
        click_id(&window, "AgtConflictCard::pick-branch-1").await;
        assert_eq!(bridge.get_conflict_selected_branch(), 1);
        assert_eq!(branch0.accessible_checked(), Some(false));
        assert_eq!(branch1.accessible_checked(), Some(true));
        click_id(&window, "AgtConflictCard::pick-branch-0").await;
        assert_eq!(bridge.get_conflict_selected_branch(), 0);
        assert_eq!(branch0.accessible_checked(), Some(true));
        click_id(&window, "AgtConflictCard::use-selected").await;
        assert!(
            !bridge.get_conflict_open(),
            "card closes after picking a winner"
        );
        assert_eq!(bridge.get_conflict_resolution().as_str(), "winner");
        let winner = bridge.get_conflict_winner().to_string();
        node_a
            .resolve_conflict(false, "email", PropertyValue::Text(winner.clone()))
            .expect("resolve");
        match node_a.doc.public_properties.get("email") {
            Some(PropertyValue::Text(text)) => assert_eq!(text, &winner),
            other => panic!("expected resolved text, got {other:?}"),
        }

        bridge.set_conflict_open(true);
        bridge.set_conflict_resolution("open".into());
        bridge.set_conflict_selected_branch(-1);
        bridge.set_conflict_branch_0(branches[0].clone().into());
        bridge.set_conflict_branch_1(branches[1].clone().into());
        click_id(&window, "AgtConflictCard::later-btn").await;
        assert!(!bridge.get_conflict_open());
        assert_eq!(bridge.get_conflict_resolution().as_str(), "later");
        assert!(
            i_slint_backend_testing::ElementHandle::find_by_element_id(
                &window,
                "AgtConflictCard::pick-branch-0",
            )
            .next()
            .is_none(),
            "conflict card should hide after Later"
        );

        bridge.set_conflict_open(true);
        bridge.set_conflict_resolution("open".into());
        bridge.set_conflict_selected_branch(-1);
        click_id(&window, "AgtConflictCard::merge-branches").await;
        assert!(!bridge.get_conflict_open());
        assert_eq!(bridge.get_conflict_resolution().as_str(), "merged");
        assert_eq!(
            bridge.get_conflict_winner().as_str(),
            format!("{} · {}", branches[0], branches[1])
        );
    });
}
