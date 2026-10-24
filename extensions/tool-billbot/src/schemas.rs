use std::iter;

use db_core::schema::finance::invoice_schema;
use db_core::schema::SchemaRegistry;

/// Registers the Invoice type on a Space schema registry and returns its Dewey-facing summary.
pub fn inject_invoice_schemas(registry: &mut SchemaRegistry) -> String {
    let schema = invoice_schema();
    let summary = iter::once(schema.display_name.as_str())
        .chain(
            schema
                .properties
                .iter()
                .map(|property| property.key.as_str()),
        )
        .collect::<Vec<_>>()
        .join("|");
    registry.register(schema);
    summary
}
