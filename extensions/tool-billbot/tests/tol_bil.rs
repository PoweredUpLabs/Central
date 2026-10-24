use db_core::schema::{SchemaRegistry, SchemaValidationError};
use db_core::types::{ObjectDoc, ObjectType, PropertyValue, ViewLayoutMode, Visibility};
use tool_billbot::{
    format_cents, inject_invoice_schemas, invoice_object, invoice_total_cents,
    mount_invoice_preview, parse_invoice_slash, unpaid_invoices, BillbotError, BillbotMcpRegistry,
    GenerateInvoiceRequest, GENERATE_INVOICE, INVOICE_SLASH,
};

fn sample_invoices() -> Vec<ObjectDoc> {
    vec![
        invoice_object(
            "invoice-1042",
            "space-personal-vault",
            "INV-1042",
            "client-northwind",
            180_000,
            "Sent",
            1_700_000_000_000,
        ),
        invoice_object(
            "invoice-1043",
            "space-personal-vault",
            "INV-1043",
            "client-contoso",
            60_000,
            "Overdue",
            1_700_000_100_000,
        ),
        invoice_object(
            "invoice-1044",
            "space-personal-vault",
            "INV-1044",
            "client-fabrikam",
            5_000,
            "Paid",
            1_700_000_200_000,
        ),
    ]
}

fn two_hour_request() -> GenerateInvoiceRequest {
    GenerateInvoiceRequest {
        invoice_id: "invoice-1042".to_string(),
        space_id: "space-personal-vault".to_string(),
        invoice_number: "INV-1042".to_string(),
        client_id: "client-northwind".to_string(),
        hourly_rate_cents: 15_000,
        billable_minutes: 120,
        issued_at_ms: 1_700_000_000_000,
    }
}

/// Dewey: `TOL.BIL.110.201.DSK`
#[test]
fn tol_bil_110_201_inject_invoice_schemas() {
    let mut registry = SchemaRegistry::default();
    assert!(registry.get(&ObjectType::Invoice).is_none());
    let summary = inject_invoice_schemas(&mut registry);
    assert_eq!(
        summary,
        "Invoice|invoice_number|client_id|total_cents|status|issued_at"
    );
    let invoice = invoice_object(
        "invoice-1042",
        "space-personal-vault",
        "INV-1042",
        "client-northwind",
        180_000,
        "Sent",
        1_700_000_000_000,
    );
    registry.validate(&invoice).unwrap();

    let mut missing_status = invoice.clone();
    missing_status.public_properties.remove("status");
    assert!(matches!(
        registry.validate(&missing_status),
        Err(SchemaValidationError::MissingRequiredProperty { .. })
    ));
}

/// Dewey: `TOL.BIL.210.201.DSK`
#[test]
fn tol_bil_210_201_mount_invoice_preview() {
    let mut docs = sample_invoices();
    let mut task = ObjectDoc::new(
        "task-1",
        "space-personal-vault",
        ObjectType::Task,
        Visibility::Private,
    );
    task.public_properties.insert(
        "title".to_string(),
        PropertyValue::Text("Not an invoice".to_string()),
    );
    docs.push(task);

    let board = mount_invoice_preview("space-personal-vault", &docs);
    assert_eq!(board.view.layout_mode, ViewLayoutMode::InvoicePreview);
    assert_eq!(board.view.view_id, "tol-bil-invoices:space-personal-vault");
    assert_eq!(board.view.target_type, Some(ObjectType::Invoice));
    assert_eq!(board.rows.len(), 3);
    assert_eq!(board.rows[0].invoice_number, "INV-1042");
    assert_eq!(board.rows[0].status, "Sent");
    assert_eq!(board.rows[0].total_label, "$1800.00");
    assert!(board.rows[0].unpaid);
    assert!(!board.rows[2].unpaid);
    assert_eq!(board.accessible_value(), "INV-1042|Sent|180000|rows:3");
}

/// Dewey: `TOL.BIL.310.101.DSK`
#[test]
fn tol_bil_310_101_unpaid_invoices_bento() {
    let widget = unpaid_invoices(&sample_invoices());
    assert_eq!(widget.count, 2);
    assert_eq!(widget.total_cents, 240_000);
    assert_eq!(widget.headline, "2 unpaid");
    assert_eq!(widget.amount_label, "$2400.00");
    assert_eq!(format_cents(widget.total_cents), "$2400.00");
    assert_eq!(
        widget.invoice_numbers,
        vec!["INV-1042".to_string(), "INV-1043".to_string()]
    );
    assert_eq!(widget.accessible_value(), "count:2|total:240000");
}

/// Dewey: `TOL.BIL.350.201.DSK`
#[test]
fn tol_bil_350_201_invoice_slash_embed() {
    let embed = parse_invoice_slash("  /invoice INV-1042  ").unwrap();
    assert_eq!(embed.command, INVOICE_SLASH);
    assert_eq!(embed.invoice_ref, "INV-1042");
    assert_eq!(embed.accessible_value(), "/invoice|INV-1042");
    assert_eq!(embed.accessible_description(), "/invoice INV-1042");
    assert!(parse_invoice_slash("/invoices INV-1").is_none());
    assert!(parse_invoice_slash("/invoice").is_none());
    assert!(parse_invoice_slash("note /invoice INV-1").is_none());
    assert!(parse_invoice_slash("/embed INV-1").is_none());
}

/// Dewey: `TOL.BIL.510.501.DSK`
#[test]
fn tol_bil_510_501_register_generate_invoice() {
    let request = two_hour_request();
    let mut registry = BillbotMcpRegistry::default();
    assert!(registry.registered_tool_names().is_empty());
    assert_eq!(
        registry.generate_invoice(&request).unwrap_err(),
        BillbotError::ToolNotRegistered {
            tool: GENERATE_INVOICE,
        }
    );

    registry.register_generate_invoice();
    assert_eq!(registry.registered_tool_names(), vec![GENERATE_INVOICE]);
    let doc = registry.generate_invoice(&request).unwrap();
    assert_eq!(doc.object_type, ObjectType::Invoice);
    assert_eq!(invoice_total_cents(&doc), Some(30_000));
    assert_eq!(
        BillbotMcpRegistry::accessible_value(30_000),
        "generate_invoice|30000"
    );

    let mut schemas = SchemaRegistry::default();
    inject_invoice_schemas(&mut schemas);
    schemas.validate(&doc).unwrap();
}
