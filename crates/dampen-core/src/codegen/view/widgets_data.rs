//! Data display generators (data table, tree view, tab bar).

use super::*;

pub(super) fn generate_data_table(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let data_attr = node.attributes.get("data").ok_or_else(|| {
        crate::codegen::CodegenError::InvalidWidget(
            "data_table requires data attribute".to_string(),
        )
    })?;
    let data_expr = generate_attribute_value_raw(data_attr, model_ident);

    let mut column_exprs = Vec::new();
    for child in &node.children {
        if child.kind == WidgetKind::DataColumn {
            let header_attr = child.attributes.get("header").ok_or_else(|| {
                crate::codegen::CodegenError::InvalidWidget(
                    "data_column requires header attribute".to_string(),
                )
            })?;
            let header_expr = generate_attribute_value(header_attr, model_ident);
            let header = quote! { iced::widget::text(#header_expr) };

            let field = child.attributes.get("field");

            let view_closure = if let Some(AttributeValue::Static(field_name)) = field {
                let field_ident = syn::Ident::new(field_name, proc_macro2::Span::call_site());
                // Assuming item is the model type or struct
                quote! {
                    |item| iced::widget::text(item.#field_ident.to_string()).into()
                }
            } else {
                // Template handling
                // Find template content
                let template_content = if let Some(tmpl) = child
                    .children
                    .iter()
                    .find(|c| matches!(c.kind, WidgetKind::Custom(ref s) if s == "template"))
                {
                    &tmpl.children
                } else {
                    &child.children
                };

                if let Some(root) = template_content.first() {
                    let mut locals = std::collections::HashSet::new();
                    locals.insert("index".to_string());
                    locals.insert("item".to_string());

                    let widget_expr = generate_widget_with_locals(
                        root,
                        model_ident,
                        message_ident,
                        style_classes,
                        &locals,
                    )?;

                    quote! {
                        |(index, item)| {
                            let _ = index; // Suppress unused warning
                            #widget_expr.into()
                        }
                    }
                } else {
                    quote! { |(_index, _item)| iced::widget::text("").into() }
                }
            };

            let mut col = quote! {
                iced::widget::table::column(#header, #view_closure)
            };

            if let Some(width) = child.attributes.get("width") {
                let width_expr = match width {
                    AttributeValue::Static(s) => generate_length_expr(s),
                    _ => quote! { iced::Length::Fill },
                };
                col = quote! { #col.width(#width_expr) };
            }

            // Apply align_x if specified
            if let Some(align_x) = child.attributes.get("align_x")
                && let AttributeValue::Static(s) = align_x
            {
                let align_expr = match s.to_lowercase().as_str() {
                    "center" => quote! { iced::alignment::Horizontal::Center },
                    "end" | "right" => quote! { iced::alignment::Horizontal::Right },
                    _ => quote! { iced::alignment::Horizontal::Left },
                };
                col = quote! { #col.align_x(#align_expr) };
            }

            // Apply align_y if specified
            if let Some(align_y) = child.attributes.get("align_y")
                && let AttributeValue::Static(s) = align_y
            {
                let align_expr = match s.to_lowercase().as_str() {
                    "center" => quote! { iced::alignment::Vertical::Center },
                    "end" | "bottom" => quote! { iced::alignment::Vertical::Bottom },
                    _ => quote! { iced::alignment::Vertical::Top },
                };
                col = quote! { #col.align_y(#align_expr) };
            }

            column_exprs.push(col);
        }
    }

    let table = quote! {
        iced::widget::table::Table::new(vec![#(#column_exprs),*], #data_expr)
    };

    // Handle on_row_click
    // TODO: Re-enable when Table API for row clicks is identified
    /*
    if let Some(event) = node.events.iter().find(|e| e.event == crate::ir::EventKind::RowClick) {
        let variant_name = to_upper_camel_case(&event.handler);
        let handler_ident = format_ident!("{}", variant_name);

        // Generate parameter expression
        let param_expr = if let Some(ref binding) = event.param {
            let mut locals = std::collections::HashSet::new();
            locals.insert("index".to_string());
            locals.insert("item".to_string());

            let expr = crate::codegen::bindings::generate_expr_with_locals(
                &binding.expr,
                &locals,
            );
            quote! { (#expr) }
        } else {
            quote! {}
        };

        // We assume data_expr evaluates to something indexable (Vec, slice)
        // We define `item` as reference to element at index
        table = quote! {
            #table.on_row_click(move |index: usize| {
                let item = &(#data_expr)[index];
                #message_ident::#handler_ident #param_expr
            })
        };
    }
    */

    // Apply layout
    Ok(maybe_wrap_in_container(table, node, message_ident))
}

/// Generate TreeView widget code
pub(super) fn generate_tree_view(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
    local_vars: &std::collections::HashSet<String>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    // Get tree configuration from attributes
    let indent_size = node
        .attributes
        .get("indent_size")
        .and_then(|attr| match attr {
            AttributeValue::Static(s) => s.parse::<f32>().ok(),
            _ => None,
        })
        .unwrap_or(20.0);

    let node_height = node
        .attributes
        .get("node_height")
        .and_then(|attr| match attr {
            AttributeValue::Static(s) => s.parse::<f32>().ok(),
            _ => None,
        })
        .unwrap_or(30.0);

    let _icon_size = node
        .attributes
        .get("icon_size")
        .and_then(|attr| match attr {
            AttributeValue::Static(s) => s.parse::<f32>().ok(),
            _ => None,
        })
        .unwrap_or(16.0);

    let expand_icon = node
        .attributes
        .get("expand_icon")
        .and_then(|attr| match attr {
            AttributeValue::Static(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "▶".to_string());

    let collapse_icon = node
        .attributes
        .get("collapse_icon")
        .and_then(|attr| match attr {
            AttributeValue::Static(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "▼".to_string());

    // Check if we have a nodes binding (dynamic tree) or inline children (static tree)
    let has_nodes_binding = node.attributes.contains_key("nodes");

    if has_nodes_binding {
        // Dynamic tree from binding - generate code that builds tree at runtime
        let nodes_binding = node.attributes.get("nodes").ok_or_else(|| {
            crate::codegen::CodegenError::InvalidWidget("nodes attribute is required".into())
        })?;
        let nodes_expr = generate_attribute_value_raw(nodes_binding, model_ident);

        // Get expanded IDs binding
        let expanded_binding = node.attributes.get("expanded");
        let expanded_expr =
            expanded_binding.map(|attr| generate_attribute_value_raw(attr, model_ident));

        // Get selected ID binding
        let selected_binding = node.attributes.get("selected");
        let selected_expr =
            selected_binding.map(|attr| generate_attribute_value_raw(attr, model_ident));

        // Generate the tree view using a recursive helper function
        let tree_view = quote! {
            {
                let tree_nodes = #nodes_expr;
                let expanded_ids: std::collections::HashSet<String> = #expanded_expr
                    .map(|v: Vec<String>| v.into_iter().collect())
                    .unwrap_or_default();
                let selected_id: Option<String> = #selected_expr;

                // Build tree recursively
                fn build_tree_nodes(
                    nodes: &[TreeNode],
                    expanded_ids: &std::collections::HashSet<String>,
                    selected_id: &Option<String>,
                    depth: usize,
                ) -> Vec<iced::Element<'static, #message_ident>> {
                    let mut elements = Vec::new();
                    for node in nodes {
                        let is_expanded = expanded_ids.contains(&node.id);
                        let is_selected = selected_id.as_ref() == Some(&node.id);
                        let has_children = !node.children.is_empty();

                        // Build node row
                        let indent = (depth as f32) * #indent_size;
                        let node_element = build_tree_node_row(
                            node,
                            is_expanded,
                            is_selected,
                            has_children,
                            indent,
                            #node_height,
                            #expand_icon,
                            #collapse_icon,
                        );
                        elements.push(node_element);

                        // Add children if expanded
                        if is_expanded && has_children {
                            let child_elements = build_tree_nodes(
                                &node.children,
                                expanded_ids,
                                selected_id,
                                depth + 1,
                            );
                            elements.extend(child_elements);
                        }
                    }
                    elements
                }

                iced::widget::column(build_tree_nodes(&tree_nodes, &expanded_ids, &selected_id, 0))
                    .spacing(2)
                    .into()
            }
        };

        Ok(tree_view)
    } else {
        // Static tree from inline XML children
        let tree_elements: Vec<TokenStream> = node
            .children
            .iter()
            .filter(|c| c.kind == WidgetKind::TreeNode)
            .map(|child| {
                generate_tree_node(
                    child,
                    model_ident,
                    message_ident,
                    style_classes,
                    local_vars,
                    indent_size,
                    node_height,
                    &expand_icon,
                    &collapse_icon,
                    0,
                    node,
                )
            })
            .collect::<Result<_, _>>()?;

        Ok(quote! {
            iced::widget::column(vec![#(#tree_elements),*])
                .spacing(2)
                .into()
        })
    }
}

/// Generate a single tree node element (recursive for children)
#[allow(clippy::too_many_arguments)]
pub(super) fn generate_tree_node(
    node: &crate::WidgetNode,
    _model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    _style_classes: &HashMap<String, StyleClass>,
    _local_vars: &std::collections::HashSet<String>,
    indent_size: f32,
    node_height: f32,
    expand_icon: &str,
    collapse_icon: &str,
    depth: usize,
    parent_node: &crate::WidgetNode,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    // T068, T069: Prevent infinite recursion during code generation
    if depth > 50 {
        return Ok(quote! {
            iced::widget::text("... max depth reached").size(12).into()
        });
    }

    let id = node.id.clone().unwrap_or_else(|| "unknown".to_string());

    let label = node
        .attributes
        .get("label")
        .and_then(|attr| match attr {
            AttributeValue::Static(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_else(|| id.clone());

    let icon = node.attributes.get("icon").and_then(|attr| match attr {
        AttributeValue::Static(s) => Some(s.clone()),
        _ => None,
    });

    let expanded = node.attributes.get("expanded").and_then(|attr| match attr {
        AttributeValue::Static(s) => s.parse::<bool>().ok(),
        _ => None,
    });

    let selected = node.attributes.get("selected").and_then(|attr| match attr {
        AttributeValue::Static(s) => s.parse::<bool>().ok(),
        _ => None,
    });

    let _disabled = node.attributes.get("disabled").and_then(|attr| match attr {
        AttributeValue::Static(s) => s.parse::<bool>().ok(),
        _ => None,
    });

    let has_children = !node.children.is_empty();
    let is_expanded = expanded.unwrap_or(false);
    let is_selected = selected.unwrap_or(false);

    let indent = (depth as f32) * indent_size;

    // Build label text with optional icon
    let label_text = if let Some(ref icon_str) = icon {
        format!("{} {}", icon_str, label)
    } else {
        label
    };

    // Generate expand/collapse button or spacer
    let toggle_button = if has_children {
        let icon = if is_expanded {
            collapse_icon
        } else {
            expand_icon
        };

        // Check for on_toggle event handler
        if let Some(event) = parent_node
            .events
            .iter()
            .find(|e| matches!(e.event, crate::ir::node::EventKind::Toggle))
        {
            let variant_name = to_upper_camel_case(&event.handler);
            let handler_ident = format_ident!("{}", variant_name);

            quote! {
                iced::widget::button(iced::widget::text(#icon).size(14))
                    .on_press(#message_ident::#handler_ident)
                    .width(iced::Length::Fixed(20.0))
                    .height(iced::Length::Fixed(#node_height))
            }
        } else {
            quote! {
                iced::widget::text(#icon).size(14)
            }
        }
    } else {
        quote! {
            iced::widget::container(iced::widget::text(""))
                .width(iced::Length::Fixed(20.0))
        }
    };

    // Generate label element with selection handling
    let label_element = if let Some(event) = parent_node
        .events
        .iter()
        .find(|e| matches!(e.event, crate::ir::node::EventKind::Select))
    {
        let variant_name = to_upper_camel_case(&event.handler);
        let handler_ident = format_ident!("{}", variant_name);

        quote! {
            iced::widget::button(iced::widget::text(#label_text).size(14))
                .on_press(#message_ident::#handler_ident)
                .style(|_theme: &iced::Theme, _status: iced::widget::button::Status| {
                    if #is_selected {
                        iced::widget::button::Style {
                            background: Some(iced::Background::Color(
                                iced::Color::from_rgb(0.0, 0.48, 0.8),
                            )),
                            text_color: iced::Color::WHITE,
                            ..Default::default()
                        }
                    } else {
                        iced::widget::button::Style::default()
                    }
                })
        }
    } else {
        quote! {
            iced::widget::text(#label_text).size(14)
        }
    };

    // Build node row
    let node_row = quote! {
        iced::widget::row(vec![#toggle_button.into(), #label_element.into()])
            .spacing(4)
            .padding(iced::Padding::from([0.0, 0.0, 0.0, #indent]))
    };

    // If expanded and has children, render them recursively
    if is_expanded && has_children {
        let child_elements: Vec<TokenStream> = node
            .children
            .iter()
            .filter(|c| c.kind == WidgetKind::TreeNode)
            .map(|child| {
                generate_tree_node(
                    child,
                    _model_ident,
                    message_ident,
                    _style_classes,
                    _local_vars,
                    indent_size,
                    node_height,
                    expand_icon,
                    collapse_icon,
                    depth + 1,
                    parent_node,
                )
            })
            .collect::<Result<_, _>>()?;

        Ok(quote! {
            iced::widget::column(vec![
                #node_row.into(),
                iced::widget::column(vec![#(#child_elements),*])
                    .spacing(2)
                    .into(),
            ])
            .spacing(2)
        })
    } else {
        Ok(node_row)
    }
}

/// Generate TabBar widget code with content
pub(super) fn generate_tab_bar_with_locals(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
    local_vars: &std::collections::HashSet<String>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    use proc_macro2::Span;
    use quote::quote;

    // Get selected index attribute
    let selected_attr = node.attributes.get("selected").ok_or_else(|| {
        crate::codegen::CodegenError::InvalidWidget(
            "TabBar requires 'selected' attribute".to_string(),
        )
    })?;

    // Generate selected index expression
    let selected_expr = match selected_attr {
        AttributeValue::Static(s) => {
            let idx: usize = s.parse().map_err(|_| {
                crate::codegen::CodegenError::InvalidWidget(format!(
                    "Invalid selected index: {}",
                    s
                ))
            })?;
            quote! { #idx }
        }
        AttributeValue::Binding(binding) => {
            // Generate binding expression - generate_expr returns a TokenStream that produces a String
            let binding_expr = generate_expr(&binding.expr);
            quote! { (#binding_expr).parse::<usize>().unwrap_or(0) }
        }
        _ => quote! { 0usize },
    };

    // Find on_select event handler
    let on_select_handler = node
        .events
        .iter()
        .find(|e| matches!(e.event, crate::ir::EventKind::Select))
        .map(|e| syn::Ident::new(&e.handler, Span::call_site()));

    // Generate tab labels and content
    let _tab_count = node.children.len();
    let tab_labels: Vec<_> = node
        .children
        .iter()
        .enumerate()
        .map(|(idx, child)| {
            let idx_lit = proc_macro2::Literal::usize_unsuffixed(idx);

            // Get label from tab
            let label_expr = if let Some(label_attr) = child.attributes.get("label") {
                match label_attr {
                    AttributeValue::Static(s) => Some(quote! { #s.to_string() }),
                    _ => None,
                }
            } else {
                None
            };

            // Get icon from tab
            let icon_expr = if let Some(icon_attr) = child.attributes.get("icon") {
                match icon_attr {
                    AttributeValue::Static(s) => {
                        let icon_char = resolve_icon_for_codegen(s);
                        Some(quote! { #icon_char })
                    }
                    _ => None,
                }
            } else {
                None
            };

            // Build TabLabel expression based on what we have
            let tab_label_expr = match (icon_expr, label_expr) {
                (Some(icon), Some(label)) => {
                    quote! { iced_aw::tab_bar::TabLabel::IconText(#icon, #label) }
                }
                (Some(icon), None) => {
                    quote! { iced_aw::tab_bar::TabLabel::Icon(#icon) }
                }
                (None, Some(label)) => {
                    quote! { iced_aw::tab_bar::TabLabel::Text(#label) }
                }
                (None, None) => {
                    quote! { iced_aw::tab_bar::TabLabel::Text("Tab".to_string()) }
                }
            };

            quote! {
                tab_bar = tab_bar.push(#idx_lit, #tab_label_expr);
            }
        })
        .collect();

    // Generate content for each tab
    let tab_content_arms: Vec<_> = node
        .children
        .iter()
        .enumerate()
        .map(|(idx, child)| {
            let idx_lit = proc_macro2::Literal::usize_unsuffixed(idx);

            // Generate content for this tab's children
            let content_widgets: Vec<_> = child
                .children
                .iter()
                .map(|child_node| {
                    generate_widget_with_locals(
                        child_node,
                        model_ident,
                        message_ident,
                        style_classes,
                        local_vars,
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;

            Ok::<_, crate::codegen::CodegenError>(quote! {
                #idx_lit => iced::widget::column(vec![#(#content_widgets),*]).into()
            })
        })
        .collect::<Result<Vec<_>, crate::codegen::CodegenError>>()?;

    // Generate on_select callback if handler exists
    let on_select_expr = if let Some(handler) = on_select_handler {
        quote! {
            .on_select(|idx| #message_ident::#handler(idx))
        }
    } else {
        quote! {}
    };

    // Generate icon_size if specified
    let icon_size_expr = if let Some(icon_size_attr) = node.attributes.get("icon_size") {
        match icon_size_attr {
            AttributeValue::Static(s) => {
                if let Ok(icon_size) = s.parse::<f32>() {
                    Some(quote! { .icon_size(#icon_size) })
                } else {
                    None
                }
            }
            _ => None,
        }
    } else {
        None
    };

    // Generate text_size if specified
    let text_size_expr = if let Some(text_size_attr) = node.attributes.get("text_size") {
        match text_size_attr {
            AttributeValue::Static(s) => {
                if let Ok(text_size) = s.parse::<f32>() {
                    Some(quote! { .text_size(#text_size) })
                } else {
                    None
                }
            }
            _ => None,
        }
    } else {
        None
    };

    // Build the complete TabBar widget with content
    let tab_bar_widget = quote! {
        {
            let mut tab_bar = iced_aw::TabBar::new(#selected_expr)
                #on_select_expr
                #icon_size_expr
                #text_size_expr;

            #(#tab_labels)*

            tab_bar
        }
    };

    // Build content element using match on selected index
    let content_element = if tab_content_arms.is_empty() {
        quote! { iced::widget::column(vec![]).into() }
    } else {
        quote! {
            match #selected_expr {
                #(#tab_content_arms,)*
                _ => iced::widget::column(vec![]).into(),
            }
        }
    };

    // Combine TabBar and content in a column
    let result = quote! {
        iced::widget::column![
            #tab_bar_widget,
            #content_element
        ]
    };

    Ok(result)
}

/// Resolve icon name to Unicode character for codegen
pub(super) fn resolve_icon_for_codegen(name: &str) -> char {
    match name {
        "home" => '\u{F015}',
        "settings" => '\u{F013}',
        "user" => '\u{F007}',
        "search" => '\u{F002}',
        "add" => '\u{F067}',
        "delete" => '\u{F1F8}',
        "edit" => '\u{F044}',
        "save" => '\u{F0C7}',
        "close" => '\u{F00D}',
        "back" => '\u{F060}',
        "forward" => '\u{F061}',
        _ => '\u{F111}', // Circle as fallback
    }
}
