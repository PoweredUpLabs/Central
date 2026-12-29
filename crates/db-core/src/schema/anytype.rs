use crate::types::{
    HeaderPosition, ObjectLayout, ObjectType, ObjectTypeCategory, ObjectTypeLayoutConfig,
    PropertiesViewMode, PropertyDefinition, PropertyFormat, PropertyKind, RegisteredProperty,
    SelectOptionPill, SpaceId, TypeSchema,
};

/// Returns the 1:1 Anytype `My Types` and `System Types` schemas shown in Screenshot 03.
pub fn anytype_builtin_schemas() -> Vec<TypeSchema> {
    let types = [
        // My Types (Screenshot 03)
        (
            ObjectType::Book,
            "Book",
            "Published book, monograph, or audiobook",
        ),
        (
            ObjectType::Organization,
            "Organization",
            "Organization, vendor, or client entity",
        ),
        (
            ObjectType::Document,
            "Document",
            "Structured long-form document",
        ),
        (
            ObjectType::Efforts,
            "Efforts",
            "Ongoing initiative or effort bucket",
        ),
        (
            ObjectType::Errand,
            "Errand",
            "Physical or local action item",
        ),
        (ObjectType::Expense, "Expense", "Outflow or purchase item"),
        (ObjectType::Goal, "Goal", "Strategic objective or milestone"),
        (ObjectType::Human, "Human", "Person or contact profile"),
        (
            ObjectType::Items,
            "Items",
            "Physical inventory or gear item",
        ),
        (ObjectType::Movie, "Movie", "Film or documentary reference"),
        (ObjectType::Recipe, "Recipe", "Culinary or technical recipe"),
        // System Types (Screenshot 03)
        (ObjectType::Audio, "Audio", "Audio clip, stem, or recording"),
        (ObjectType::Bookmark, "Bookmark", "Saved web URI bookmark"),
        (
            ObjectType::Collection,
            "Collection",
            "Ordered collection of objects",
        ),
        (ObjectType::File, "File", "Arbitrary binary file attachment"),
        (ObjectType::Image, "Image", "Image asset"),
        (ObjectType::Page, "Page", "Bento dashboard or wiki page"),
        (ObjectType::Query, "Query", "Saved dynamic set/view query"),
        (ObjectType::Video, "Video", "Video asset or stream"),
    ];

    types
        .into_iter()
        .map(|(object_type, display_name, description)| TypeSchema {
            object_type,
            display_name: display_name.to_string(),
            description: description.to_string(),
            properties: vec![
                PropertyDefinition {
                    key: "title".to_string(),
                    kind: PropertyKind::Text,
                    required: true,
                    default_private: false,
                    description: "Object title".to_string(),
                },
                PropertyDefinition {
                    key: "access".to_string(),
                    kind: PropertyKind::MultiSelect(vec![
                        "Errand".to_string(),
                        "Computer".to_string(),
                        "Home".to_string(),
                        "Phone".to_string(),
                    ]),
                    required: false,
                    default_private: false,
                    description: "Context access tags (Errand, Computer, Home, Phone)".to_string(),
                },
            ],
        })
        .collect()
}

/// Returns the exact `Editing type` layout configuration for `Book` shown in Screenshot 03.
pub fn default_book_layout_config() -> ObjectTypeLayoutConfig {
    ObjectTypeLayoutConfig {
        object_type: ObjectType::Book,
        singular_name: "Book".to_string(),
        plural_name: "Books".to_string(),
        icon_token: "icon-book-orange".to_string(),
        category: ObjectTypeCategory::MyType,
        layout: ObjectLayout::Basic,
        header_position: HeaderPosition::Center,
        properties_view: PropertiesViewMode::Line,
        full_width: false,
        template_ids: vec!["template-new-book".to_string()],
        header_properties: vec![
            "Object type".to_string(),
            "Up".to_string(),
            "X".to_string(),
            "Tag".to_string(),
            "Status".to_string(),
        ],
        panel_properties: vec![
            "Author".to_string(),
            "Created Date".to_string(),
            "Audio genre".to_string(),
            "URL".to_string(),
            "Last modified by".to_string(),
            "Last modified date".to_string(),
            "Last opened date".to_string(),
            "Created by".to_string(),
            "Creation date".to_string(),
            "Owner".to_string(),
        ],
        hidden_properties: vec!["Links".to_string(), "Backlinks".to_string()],
    }
}

/// Returns the default space-wide Anytype Property Registry (Screenshot 04),
/// headed by the `Access` Multi-select property (`Errand` green, `Computer` purple, `Home` blue, `Phone` red).
pub fn default_powerline_property_registry(
    space_id: impl Into<SpaceId>,
) -> Vec<RegisteredProperty> {
    let space_id = space_id.into();
    let mut list = vec![RegisteredProperty {
        property_id: "prop-access".to_string(),
        space_id: space_id.clone(),
        key: "access".to_string(),
        name: "Access".to_string(),
        format: PropertyFormat::MultiSelect,
        icon_token: "icon-grid-multiselect".to_string(),
        options: vec![
            SelectOptionPill {
                option_id: "opt-errand".to_string(),
                name: "Errand".to_string(),
                color_token: "green".to_string(),
            },
            SelectOptionPill {
                option_id: "opt-computer".to_string(),
                name: "Computer".to_string(),
                color_token: "purple".to_string(),
            },
            SelectOptionPill {
                option_id: "opt-home".to_string(),
                name: "Home".to_string(),
                color_token: "blue".to_string(),
            },
            SelectOptionPill {
                option_id: "opt-phone".to_string(),
                name: "Phone".to_string(),
                color_token: "red".to_string(),
            },
        ],
        is_system: false,
    }];

    let catalog: &[(&str, &str, PropertyFormat, bool)] = &[
        ("address", "Address", PropertyFormat::Text, false),
        ("album", "Album", PropertyFormat::Text, false),
        ("artist", "Artist", PropertyFormat::Text, false),
        ("assignee", "Assignee", PropertyFormat::Objects, false),
        (
            "attachments",
            "Attachments",
            PropertyFormat::FilesMedia,
            false,
        ),
        ("audio_genre", "Audio genre", PropertyFormat::Select, false),
        ("author", "Author", PropertyFormat::Text, false),
        ("birthday", "Birthday", PropertyFormat::Date, false),
        ("block_count", "Block Count", PropertyFormat::Number, true),
        ("category", "Category", PropertyFormat::Select, false),
        ("class", "Class", PropertyFormat::Select, false),
        ("composer", "Composer", PropertyFormat::Text, false),
        ("created_date", "Created Date", PropertyFormat::Date, true),
        ("diet", "Diet", PropertyFormat::MultiSelect, false),
        ("director", "Director", PropertyFormat::Text, false),
        ("due_date", "Due date", PropertyFormat::Date, false),
        ("email", "Email", PropertyFormat::Email, false),
        ("facebook", "Facebook", PropertyFormat::Url, false),
        (
            "ingredients",
            "Ingredients",
            PropertyFormat::MultiSelect,
            false,
        ),
        ("instagram", "Instagram", PropertyFormat::Url, false),
        ("library", "Library", PropertyFormat::Select, false),
        (
            "number_of_employees",
            "Number of employees",
            PropertyFormat::Number,
            false,
        ),
        ("occupation", "Occupation", PropertyFormat::Text, false),
        ("status", "Status", PropertyFormat::Select, false),
        ("tag", "Tag", PropertyFormat::MultiSelect, true),
        ("url", "URL", PropertyFormat::Url, false),
        ("links", "Links", PropertyFormat::Objects, true),
        ("backlinks", "Backlinks", PropertyFormat::Objects, true),
    ];

    for (key, name, format, is_system) in catalog {
        list.push(RegisteredProperty {
            property_id: format!("prop-{key}"),
            space_id: space_id.clone(),
            key: (*key).to_string(),
            name: (*name).to_string(),
            format: format.clone(),
            icon_token: format!("icon-prop-{key}"),
            options: Vec::new(),
            is_system: *is_system,
        });
    }

    list
}
