//! Document orchestration: preprocessing, top-level `parse`,
//! `<dampen>` wrapper handling, and nesting constraints.

use super::node::{get_span, parse_node};
use super::version::validate_widget_versions_strict;
use super::*;

/// Preprocess XML to handle state attributes without XML namespaces.
///
/// Converts attributes like `hover:background` to `hover__state__background`
/// to avoid "unknown namespace prefix" errors from roxmltree.
pub(super) fn preprocess_xml(xml: &str) -> String {
    let mut result = xml.to_string();
    let states = ["hover", "active", "focus", "disabled"];
    let prefixes = [' ', '\n', '\t', '\r'];

    for state in states {
        for prefix in prefixes {
            // We want to replace " hover:" with " hover__state__"
            // Note: We deliberately remove the colon to make it a valid non-namespaced attribute
            let target = format!("{}{}:", prefix, state);
            let sub = format!("{}{}_state_", prefix, state);
            result = result.replace(&target, &sub);
        }
    }
    result
}

/// Parse XML markup into a DampenDocument.
///
/// This is the main entry point for the parser. It takes XML markup and
/// converts it into the Intermediate Representation (IR) suitable for
/// rendering or code generation.
///
/// # Arguments
///
/// * `xml` - XML markup string
///
/// # Returns
///
/// `Ok(DampenDocument)` on success, `Err(ParseError)` on failure
///
/// # Examples
///
/// ```rust
/// use dampen_core::parse;
///
/// let xml = r#"<dampen><column><text value="Hello" /></column></dampen>"#;
/// let doc = parse(xml).unwrap();
/// assert_eq!(doc.root.children.len(), 1);
/// ```
///
/// # Errors
///
/// Returns `ParseError` for:
/// - Invalid XML syntax
/// - Unknown widget elements
/// - Invalid attribute values
/// - Malformed binding expressions
pub fn parse(xml: &str) -> Result<DampenDocument, ParseError> {
    // Preprocess XML to handle state attributes
    let processed_xml = preprocess_xml(xml);

    // Parse XML using roxmltree
    let doc = Document::parse(&processed_xml).map_err(|e| ParseError {
        kind: ParseErrorKind::XmlSyntax,
        message: e.to_string(),
        span: Span::new(0, 0, 1, 1),
        suggestion: None,
    })?;

    // Find root element (skip XML declaration)
    let root = doc.root().first_child().ok_or_else(|| ParseError {
        kind: ParseErrorKind::XmlSyntax,
        message: "No root element found".to_string(),
        span: Span::new(0, 0, 1, 1),
        suggestion: None,
    })?;

    // Check if root is <dampen> wrapper
    let root_tag = root.tag_name().name();

    if root_tag == "dampen" {
        // Parse <dampen> document with themes and widgets
        parse_dampen_document(root, xml)
    } else {
        // Parse direct widget (backward compatibility)
        // Default to version 1.0 for backward compatibility
        let root_widget = parse_node(root, xml)?;

        // Validate nesting constraints
        validate_nesting_constraints(&root_widget, None)?;

        Ok(DampenDocument {
            version: SchemaVersion::default(),
            root: root_widget,
            themes: HashMap::new(),
            style_classes: HashMap::new(),
            global_theme: None,
            follow_system: true,
        })
    }
}

/// Parse a `<dampen>` document with themes and widgets
pub(super) fn parse_dampen_document(
    root: Node,
    source: &str,
) -> Result<DampenDocument, ParseError> {
    let mut themes = HashMap::new();
    let mut style_classes = HashMap::new();
    let mut root_widget = None;
    let mut global_theme = None;
    let mut follow_system = true;

    // Parse version attribute from <dampen> root element
    let span = get_span(root, source);
    let version = if let Some(version_attr) = root.attribute("version") {
        let parsed = parse_version_string(version_attr, span)?;
        validate_version_supported(&parsed, span)?;
        parsed
    } else {
        // Default to version 1.0 for backward compatibility
        SchemaVersion::default()
    };

    // Iterate through children of <dampen>
    for child in root.children() {
        if child.node_type() != NodeType::Element {
            continue;
        }

        let tag_name = child.tag_name().name();

        match tag_name {
            "themes" => {
                // Parse themes section
                for theme_node in child.children() {
                    if theme_node.node_type() == NodeType::Element
                        && theme_node.tag_name().name() == "theme"
                    {
                        let theme =
                            crate::parser::theme_parser::parse_theme_from_node(theme_node, source)?;
                        let name = theme_node
                            .attribute("name")
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| "default".to_string());
                        themes.insert(name, theme);
                    }
                }
            }
            "style_classes" | "classes" | "styles" => {
                // Parse style classes
                for class_node in child.children() {
                    if class_node.node_type() == NodeType::Element {
                        let tag = class_node.tag_name().name();
                        if tag == "class" || tag == "style" {
                            let class = crate::parser::theme_parser::parse_style_class_from_node(
                                class_node, source,
                            )?;
                            style_classes.insert(class.name.clone(), class);
                        }
                    }
                }
            }
            "global_theme" | "default_theme" => {
                // Set global theme reference
                if let Some(theme_name) = child.attribute("name") {
                    global_theme = Some(theme_name.to_string());
                }
            }
            "follow_system" => {
                if let Some(enabled) = child.attribute("enabled") {
                    follow_system = enabled.parse::<bool>().unwrap_or(true);
                }
            }
            _ => {
                // This should be a widget - parse as root
                if root_widget.is_some() {
                    return Err(ParseError {
                        kind: ParseErrorKind::XmlSyntax,
                        message: "Multiple root widgets found in <dampen>".to_string(),
                        span: get_span(child, source),
                        suggestion: Some("Only one root widget is allowed".to_string()),
                    });
                }
                root_widget = Some(parse_node(child, source)?);
            }
        }
    }

    // Ensure we have a root widget, or provide a default if themes are present
    let root_widget = if let Some(w) = root_widget {
        w
    } else if !themes.is_empty() || !style_classes.is_empty() {
        // Create an empty default container if this is a theme/style-only file
        WidgetNode::default()
    } else {
        return Err(ParseError {
            kind: ParseErrorKind::XmlSyntax,
            message: "No root widget found in <dampen>".to_string(),
            span: get_span(root, source),
            suggestion: Some("Add a widget like <column> or <row> inside <dampen>".to_string()),
        });
    };

    // T098: Enforce strict version validation
    // Widgets requiring a newer schema version than declared must be rejected
    validate_widget_versions_strict(&root_widget, &version)?;

    // Enforce nesting constraints (e.g. DataColumn must be inside DataTable)
    validate_nesting_constraints(&root_widget, None)?;

    Ok(DampenDocument {
        version,
        root: root_widget,
        themes,
        style_classes,
        global_theme,
        follow_system,
    })
}

/// Recursively validate widget nesting constraints
pub(super) fn validate_nesting_constraints(
    node: &WidgetNode,
    parent_kind: Option<&WidgetKind>,
) -> Result<(), ParseError> {
    // Rule: DataColumn must be inside DataTable
    if node.kind == WidgetKind::DataColumn && parent_kind != Some(&WidgetKind::DataTable) {
        return Err(ParseError {
            kind: ParseErrorKind::InvalidChild,
            message: "DataColumn must be a direct child of DataTable".to_string(),
            span: node.span,
            suggestion: Some("Wrap this column in a <data_table>".to_string()),
        });
    }

    // Rule: Tab must be inside TabBar
    if node.kind == WidgetKind::Tab && parent_kind != Some(&WidgetKind::TabBar) {
        return Err(ParseError {
            kind: ParseErrorKind::InvalidChild,
            message: "Tab must be inside TabBar".to_string(),
            span: node.span,
            suggestion: Some("Wrap this tab in a <tab_bar>".to_string()),
        });
    }

    // Rule: TabBar must contain only Tab children
    if node.kind == WidgetKind::TabBar {
        for child in &node.children {
            if child.kind != WidgetKind::Tab {
                return Err(ParseError {
                    kind: ParseErrorKind::InvalidChild,
                    message: "TabBar can only contain Tab widgets".to_string(),
                    span: child.span,
                    suggestion: Some("Use <tab> elements inside <tab_bar>".to_string()),
                });
            }
        }
    }

    // Recurse
    for child in &node.children {
        validate_nesting_constraints(child, Some(&node.kind))?;
    }

    Ok(())
}
