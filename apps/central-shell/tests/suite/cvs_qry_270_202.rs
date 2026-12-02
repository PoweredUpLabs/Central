//! Dewey: `CVS.QRY.270.202.DSK` — graph controls for type, cluster, neighborhood, relations, drag, fit, link, and delete.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::sprint28::{DragRect, GraphControls};
use db_core::{ObjectType, PropertyValue, VaultManager};
use support::{drive, owner, show, SPACE};

pub fn cvs_qry_270_202_graph_controls_filter_cluster_neighborhood_and_selection() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let north = vault
        .create_object(SPACE, ObjectType::Task, "North", None)
        .expect("north");
    let south = vault
        .create_object(SPACE, ObjectType::Task, "South", None)
        .expect("south");
    let east = vault
        .create_object(SPACE, ObjectType::Task, "East", None)
        .expect("east");
    let _island = vault
        .create_object(SPACE, ObjectType::Note, "Island", None)
        .expect("island");
    let gone = vault
        .create_object(SPACE, ObjectType::Task, "Gone", None)
        .expect("gone");
    vault
        .set_object_links(&north.id, std::slice::from_ref(&south.id))
        .expect("link");
    vault
        .set_typed_property(
            &north.id,
            "related",
            PropertyValue::Relation(east.id.clone()),
            true,
        )
        .expect("relation");

    let full = vault
        .graph_scene(
            SPACE,
            &GraphControls {
                cluster: true,
                fit_to_window: true,
                ..GraphControls::default()
            },
            Some(&cap),
        )
        .expect("scene");
    assert!(full.fitted);
    assert!(full.scale <= 1.0);
    assert!(full.nodes.iter().all(|node| node.x <= 1.0 && node.y <= 1.0));
    let island_node = full
        .nodes
        .iter()
        .find(|node| node.title == "Island")
        .expect("island");
    assert!(island_node.unlinked);
    let north_node = full
        .nodes
        .iter()
        .find(|node| node.title == "North")
        .expect("north");
    assert_eq!(north_node.cluster, "task");
    assert!(!north_node.unlinked);
    assert!(full
        .edges
        .iter()
        .any(|edge| edge.kind == "link" && edge.target_id == south.id));
    assert!(full
        .edges
        .iter()
        .any(|edge| edge.kind == "relation" && edge.target_id == east.id));

    let notes = vault
        .graph_scene(
            SPACE,
            &GraphControls {
                type_name: "note".to_string(),
                fit_to_window: true,
                ..GraphControls::default()
            },
            Some(&cap),
        )
        .expect("notes");
    assert_eq!(notes.nodes.len(), 1);
    assert_eq!(notes.nodes[0].title, "Island");
    assert!(notes.nodes[0].unlinked);

    let relations = vault
        .graph_scene(
            SPACE,
            &GraphControls {
                relation_only: true,
                ..GraphControls::default()
            },
            Some(&cap),
        )
        .expect("relations");
    assert!(relations.edges.iter().all(|edge| edge.kind == "relation"));
    assert!(relations.edges.iter().any(|edge| edge.target_id == east.id));
    let south_face = relations
        .nodes
        .iter()
        .find(|node| node.id == south.id)
        .expect("south");
    assert!(south_face.unlinked);

    let near = vault
        .graph_scene(
            SPACE,
            &GraphControls {
                neighborhood_id: north.id.clone(),
                ..GraphControls::default()
            },
            Some(&cap),
        )
        .expect("near");
    let near_titles: Vec<_> = near.nodes.iter().map(|node| node.title.as_str()).collect();
    assert_eq!(near_titles, vec!["East", "North", "South"]);

    let drag = vault
        .graph_scene(
            SPACE,
            &GraphControls {
                fit_to_window: true,
                drag: Some(DragRect {
                    x: island_node.x,
                    y: island_node.y,
                    width: 0.01,
                    height: 0.01,
                }),
                ..GraphControls::default()
            },
            Some(&cap),
        )
        .expect("drag");
    let selected: Vec<_> = drag
        .nodes
        .iter()
        .filter(|node| node.selected)
        .map(|node| node.title.as_str())
        .collect();
    assert_eq!(selected, vec!["Island"]);

    let left = vault
        .create_object(SPACE, ObjectType::Note, "Left", None)
        .expect("left");
    let right = vault
        .create_object(SPACE, ObjectType::Note, "Right", None)
        .expect("right");
    let linked = vault
        .link_graph_selection(&[left.id.clone(), right.id.clone()], Some(&cap))
        .expect("link selection");
    assert!(!linked.inserted_block);
    assert_eq!(linked.blocks_before, linked.blocks_after);
    assert!(linked.edges_present);

    let remaining = vault
        .delete_graph_selection(SPACE, std::slice::from_ref(&gone.id), Some(&cap))
        .expect("delete");
    assert!(!remaining.iter().any(|id| id == &gone.id));

    let summary = "type:note|cluster:task|near:East,North,South|relation:1|unlinked:Island|fit:1|selected:Island|linked:1|deleted:Gone".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                graph_controls: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.270.202.DSK",
            &expected,
        )
    });
}
