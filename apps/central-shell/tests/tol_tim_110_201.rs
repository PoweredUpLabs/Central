use db_core::{ObjectType, SchemaRegistry};

/// Dewey: `TOL.TIM.110.201.DSK`
///
/// Shell dock UI for this control is deferred (plugin toolbar). Engine behaviour stays covered.
#[test]
fn tol_tim_110_201_inject_time_block_schema() {
    let mut registry = SchemaRegistry::default();
    assert!(registry.get(&ObjectType::TimeBlock).is_none());
    let schema = tool_time_engine::inject_time_block_schema(&mut registry);
    let again = tool_time_engine::inject_time_block_schema(&mut registry);
    assert_eq!(schema.object_type, ObjectType::TimeBlock);
    assert_eq!(again.display_name, "TimeBlock");
    let keys: Vec<_> = schema
        .properties
        .iter()
        .map(|prop| prop.key.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "label",
            "start_minute_24h",
            "duration_minutes",
            "billable",
            "task_id"
        ]
    );
    let doc = tool_time_engine::create_radial_time_block(
        "time-block-sample",
        "space-personal-vault",
        "Deep work",
        540,
        60,
        true,
    );
    registry
        .validate(&doc)
        .expect("injected TimeBlock accepts a block");
}
