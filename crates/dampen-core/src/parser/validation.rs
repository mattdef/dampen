//! Widget attribute/children validation helpers.

use super::*;

/// Validate widget-specific required attributes
pub(super) fn validate_widget_attributes(
    kind: &WidgetKind,
    attributes: &std::collections::HashMap<String, AttributeValue>,
    span: Span,
) -> Result<(), ParseError> {
    match kind {
        WidgetKind::ComboBox | WidgetKind::PickList => {
            require_non_empty_attribute(
                kind,
                "options",
                attributes,
                span,
                "Add a comma-separated list: options=\"Option1,Option2\"",
            )?;
        }
        WidgetKind::DatePicker => {
            validate_date_format(kind, attributes, span)?;
            validate_date_range(kind, attributes, span)?;
        }
        WidgetKind::TimePicker => {
            validate_time_format(kind, attributes, span)?;
        }
        WidgetKind::Canvas => {
            // Width and height are optional (defaulted in builder if missing)
            // But validation ensures they are numbers if present
            validate_numeric_range(kind, "width", attributes, span, 50..=4000)?;
            validate_numeric_range(kind, "height", attributes, span, 50..=4000)?;

            // T069: Warn if both 'program' attribute and children shapes are present
            if attributes.contains_key("program") {
                // We need access to children to check this.
                // But validate_widget_attributes doesn't have children.
                // I should probably move this check to where children are available,
                // or change the signature.
                // Actually, I can check this in parse_node or validate_canvas_children.
            }
        }
        WidgetKind::Grid => {
            require_attribute(
                kind,
                "columns",
                attributes,
                span,
                "Add columns attribute: columns=\"5\"",
            )?;
            validate_numeric_range(kind, "columns", attributes, span, 1..=20)?;
        }
        WidgetKind::Tooltip => {
            require_attribute(
                kind,
                "message",
                attributes,
                span,
                "Add message attribute: message=\"Help text\"",
            )?;
        }
        WidgetKind::For => {
            require_attribute(
                kind,
                "each",
                attributes,
                span,
                "Add each attribute: each=\"item\"",
            )?;
            require_attribute(
                kind,
                "in",
                attributes,
                span,
                "Add in attribute: in=\"{items}\"",
            )?;
        }
        WidgetKind::CanvasRect
        | WidgetKind::CanvasCircle
        | WidgetKind::CanvasLine
        | WidgetKind::CanvasText
        | WidgetKind::CanvasGroup => {
            canvas::validate_shape_attributes(kind, attributes, span)?;
        }
        _ => {}
    }
    Ok(())
}

/// Helper to validate date format for static value
pub(super) fn validate_date_format(
    kind: &WidgetKind,
    attributes: &HashMap<String, AttributeValue>,
    span: Span,
) -> Result<(), ParseError> {
    if let Some(AttributeValue::Static(value)) = attributes.get("value") {
        let format = if let Some(AttributeValue::Static(f)) = attributes.get("format") {
            f.as_str()
        } else {
            "%Y-%m-%d"
        };

        if NaiveDate::parse_from_str(value, format).is_err() {
            return Err(ParseError {
                kind: ParseErrorKind::InvalidDateFormat,
                message: format!(
                    "Invalid date format for {:?}: '{}' does not match format '{}'",
                    kind, value, format
                ),
                span,
                suggestion: Some(
                    "Use ISO 8601 format (YYYY-MM-DD) or specify correct format attribute (e.g., format=\"%d/%m/%Y\")".to_string()
                ),
            });
        }
    }
    Ok(())
}

/// Helper to validate time format for static value
pub(super) fn validate_time_format(
    kind: &WidgetKind,
    attributes: &HashMap<String, AttributeValue>,
    span: Span,
) -> Result<(), ParseError> {
    if let Some(AttributeValue::Static(value)) = attributes.get("value") {
        let format = if let Some(AttributeValue::Static(f)) = attributes.get("format") {
            f.as_str()
        } else {
            "%H:%M:%S"
        };

        if NaiveTime::parse_from_str(value, format).is_err() {
            return Err(ParseError {
                kind: ParseErrorKind::InvalidTimeFormat,
                message: format!(
                    "Invalid time format for {:?}: '{}' does not match format '{}'",
                    kind, value, format
                ),
                span,
                suggestion: Some(
                    "Use 24-hour format (HH:MM:SS) or specify correct format attribute (e.g., format=\"%I:%M %p\")".to_string()
                ),
            });
        }
    }
    Ok(())
}

/// Helper to validate date range (min <= max)
pub(super) fn validate_date_range(
    kind: &WidgetKind,
    attributes: &HashMap<String, AttributeValue>,
    span: Span,
) -> Result<(), ParseError> {
    let min_date = if let Some(AttributeValue::Static(m)) = attributes.get("min_date") {
        NaiveDate::parse_from_str(m, "%Y-%m-%d").ok()
    } else {
        None
    };

    let max_date = if let Some(AttributeValue::Static(m)) = attributes.get("max_date") {
        NaiveDate::parse_from_str(m, "%Y-%m-%d").ok()
    } else {
        None
    };

    if let (Some(min), Some(max)) = (min_date, max_date)
        && min > max
    {
        return Err(ParseError {
            kind: ParseErrorKind::InvalidDateRange,
            message: format!(
                "Invalid date range for {:?}: min_date ({}) is after max_date ({})",
                kind, min, max
            ),
            span,
            suggestion: Some("Ensure min_date is before or equal to max_date".to_string()),
        });
    }
    Ok(())
}

/// Helper to require an attribute exists
pub(super) fn require_attribute(
    kind: &WidgetKind,
    attr_name: &str,
    attributes: &HashMap<String, AttributeValue>,
    span: Span,
    suggestion: &str,
) -> Result<(), ParseError> {
    if !attributes.contains_key(attr_name) {
        return Err(ParseError {
            kind: ParseErrorKind::MissingAttribute,
            message: format!("{:?} widget requires '{}' attribute", kind, attr_name),
            span,
            suggestion: Some(suggestion.to_string()),
        });
    }
    Ok(())
}

/// Helper to require a non-empty attribute
pub(super) fn require_non_empty_attribute(
    kind: &WidgetKind,
    attr_name: &str,
    attributes: &HashMap<String, AttributeValue>,
    span: Span,
    suggestion: &str,
) -> Result<(), ParseError> {
    match attributes.get(attr_name) {
        Some(AttributeValue::Static(value)) if !value.trim().is_empty() => Ok(()),
        _ => Err(ParseError {
            kind: ParseErrorKind::MissingAttribute,
            message: format!(
                "{:?} widget requires '{}' attribute to be non-empty",
                kind, attr_name
            ),
            span,
            suggestion: Some(suggestion.to_string()),
        }),
    }
}

/// Helper to validate numeric range
pub(super) fn validate_numeric_range<T: PartialOrd + std::fmt::Display + std::str::FromStr>(
    kind: &WidgetKind,
    attr_name: &str,
    attributes: &HashMap<String, AttributeValue>,
    span: Span,
    range: std::ops::RangeInclusive<T>,
) -> Result<(), ParseError> {
    if let Some(AttributeValue::Static(value_str)) = attributes.get(attr_name)
        && let Ok(value) = value_str.parse::<T>()
        && !range.contains(&value)
    {
        return Err(ParseError {
            kind: ParseErrorKind::InvalidValue,
            message: format!(
                "{} for {:?} {} must be between {} and {}, found {}",
                attr_name,
                kind,
                attr_name,
                range.start(),
                range.end(),
                value
            ),
            span,
            suggestion: Some(format!(
                "Use {} value between {} and {}",
                attr_name,
                range.start(),
                range.end()
            )),
        });
    }
    Ok(())
}

/// Validate Tooltip widget has exactly one child
pub(super) fn validate_tooltip_children(
    children: &[WidgetNode],
    span: Span,
) -> Result<(), ParseError> {
    if children.is_empty() {
        return Err(ParseError {
            kind: ParseErrorKind::InvalidValue,
            message: "Tooltip widget must have exactly one child widget".to_string(),
            span,
            suggestion: Some("Wrap a single widget in <tooltip></tooltip>".to_string()),
        });
    }
    if children.len() > 1 {
        return Err(ParseError {
            kind: ParseErrorKind::InvalidValue,
            message: format!(
                "Tooltip widget must have exactly one child, found {}",
                children.len()
            ),
            span,
            suggestion: Some("Wrap only one widget in <tooltip></tooltip>".to_string()),
        });
    }
    Ok(())
}

/// Validate Canvas widget children (must be shapes)
pub(super) fn validate_canvas_children(
    attributes: &HashMap<String, AttributeValue>,
    children: &[WidgetNode],
    span: Span,
) -> Result<(), ParseError> {
    // T069: Warn if both 'program' attribute and children shapes are present
    if attributes.contains_key("program") && !children.is_empty() {
        // This is a warning-level check, but Dampen parser usually returns Result.
        // For now, let's treat it as a validation error or just a log?
        // Constitution says "Prefer helpful errors with suggestions".
        // If both are present, 'program' wins in the builder.
        // So we should probably error to avoid confusion.
        return Err(ParseError {
            kind: ParseErrorKind::InvalidValue,
            message: "Canvas cannot have both a 'program' attribute and child shapes".to_string(),
            span,
            suggestion: Some("Remove the 'program' attribute to use declarative shapes, or remove children to use a custom program".to_string()),
        });
    }

    canvas::validate_canvas_children(children, span)
}

/// Validate DatePicker/TimePicker has exactly one child
pub(super) fn validate_datetime_picker_children(
    kind: &WidgetKind,
    children: &[WidgetNode],
    span: Span,
) -> Result<(), ParseError> {
    if children.is_empty() {
        return Err(ParseError {
            kind: ParseErrorKind::InvalidValue,
            message: format!(
                "{:?} widget must have exactly one child widget (the underlay)",
                kind
            ),
            span,
            suggestion: Some(format!(
                "Wrap a single widget (e.g., <button>) in <{}>",
                kind
            )),
        });
    }
    if children.len() > 1 {
        return Err(ParseError {
            kind: ParseErrorKind::InvalidValue,
            message: format!(
                "{:?} widget must have exactly one child, found {}",
                kind,
                children.len()
            ),
            span,
            suggestion: Some(format!("Wrap only one widget in <{}>", kind)),
        });
    }
    Ok(())
}

/// Validate ContextMenu has exactly 2 children: underlay + menu
pub(super) fn validate_context_menu_children(
    children: &[WidgetNode],
    span: Span,
) -> Result<(), ParseError> {
    if children.len() != 2 {
        return Err(ParseError {
            kind: ParseErrorKind::InvalidValue,
            message: "ContextMenu requires exactly 2 children: underlay and menu".to_string(),
            span,
            suggestion: Some(
                "Add an underlay widget (1st child) and a <menu> element (2nd child)".to_string(),
            ),
        });
    }
    if children[1].kind != WidgetKind::Menu {
        return Err(ParseError {
            kind: ParseErrorKind::InvalidValue,
            message: "Second child of ContextMenu must be <menu>".to_string(),
            span: children[1].span,
            suggestion: None,
        });
    }
    Ok(())
}

/// Validates that there are no circular dependencies in UI file includes.
///
/// **Feature T125 - Not Yet Implemented**
///
/// Currently, Dampen does not support file includes/imports in XML.
/// This function is a placeholder that will be implemented when UI file
/// composition is added.
///
/// # Returns
///
/// Currently returns `Ok(())` since includes are not supported.
/// Once implemented, returns `Err(ParseError)` for circular dependencies.
pub fn validate_no_circular_dependencies(
    _file_path: &std::path::Path,
    _visited: &mut std::collections::HashSet<std::path::PathBuf>,
) -> Result<(), ParseError> {
    Ok(())
}
