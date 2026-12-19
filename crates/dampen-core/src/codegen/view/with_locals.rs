//! Generators with local-variable context (for-loop bodies)
//! and shared attribute-value generation.

use super::*;

/// Generate attribute value expression with inlined bindings
pub(super) fn generate_attribute_value(
    attr: &AttributeValue,
    _model_ident: &syn::Ident,
) -> TokenStream {
    match attr {
        AttributeValue::Static(s) => {
            let lit = proc_macro2::Literal::string(s);
            quote! { #lit.to_string() }
        }
        AttributeValue::Binding(expr) => generate_expr(&expr.expr),
        AttributeValue::Interpolated(parts) => {
            let parts_str: Vec<String> = parts
                .iter()
                .map(|part| match part {
                    InterpolatedPart::Literal(s) => s.clone(),
                    InterpolatedPart::Binding(_) => "{}".to_string(),
                })
                .collect();
            let binding_exprs: Vec<TokenStream> = parts
                .iter()
                .filter_map(|part| {
                    if let InterpolatedPart::Binding(expr) = part {
                        Some(generate_expr(&expr.expr))
                    } else {
                        None
                    }
                })
                .collect();

            let format_string = parts_str.join("");
            let lit = proc_macro2::Literal::string(&format_string);

            quote! { format!(#lit, #(#binding_exprs),*) }
        }
    }
}

/// Generate attribute value without `.to_string()` conversion
/// Used for collections in for loops where we need the raw value
pub(super) fn generate_attribute_value_raw(
    attr: &AttributeValue,
    _model_ident: &syn::Ident,
) -> TokenStream {
    match attr {
        AttributeValue::Static(s) => {
            let lit = proc_macro2::Literal::string(s);
            quote! { #lit }
        }
        AttributeValue::Binding(expr) => crate::codegen::bindings::generate_bool_expr(&expr.expr),
        AttributeValue::Interpolated(parts) => {
            // For interpolated, we still need to generate a string
            let parts_str: Vec<String> = parts
                .iter()
                .map(|part| match part {
                    InterpolatedPart::Literal(s) => s.clone(),
                    InterpolatedPart::Binding(_) => "{}".to_string(),
                })
                .collect();
            let binding_exprs: Vec<TokenStream> = parts
                .iter()
                .filter_map(|part| {
                    if let InterpolatedPart::Binding(expr) = part {
                        Some(generate_expr(&expr.expr))
                    } else {
                        None
                    }
                })
                .collect();

            let format_string = parts_str.join("");
            let lit = proc_macro2::Literal::string(&format_string);

            quote! { format!(#lit, #(#binding_exprs),*) }
        }
    }
}

// ============================================================================
// Functions with local variable context support (for loops)
// ============================================================================

/// Generate text widget with local variable context
pub(super) fn generate_text_with_locals(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    _style_classes: &HashMap<String, StyleClass>,
    local_vars: &std::collections::HashSet<String>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let value_attr = node.attributes.get("value").ok_or_else(|| {
        crate::codegen::CodegenError::InvalidWidget("text requires value attribute".to_string())
    })?;

    let value_expr = generate_attribute_value_with_locals(value_attr, model_ident, local_vars);

    let mut text_widget = quote! {
        iced::widget::text(#value_expr)
    };

    // Apply size attribute
    if let Some(size) = node.attributes.get("size").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            s.parse::<f32>().ok()
        } else {
            None
        }
    }) {
        text_widget = quote! { #text_widget.size(#size) };
    }

    // Apply weight attribute
    if let Some(weight) = node.attributes.get("weight").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            Some(s.clone())
        } else {
            None
        }
    }) {
        let weight_expr = match weight.to_lowercase().as_str() {
            "bold" => quote! { iced::font::Weight::Bold },
            "semibold" => quote! { iced::font::Weight::Semibold },
            "medium" => quote! { iced::font::Weight::Medium },
            "light" => quote! { iced::font::Weight::Light },
            _ => quote! { iced::font::Weight::Normal },
        };
        text_widget = quote! {
            #text_widget.font(iced::Font { weight: #weight_expr, ..Default::default() })
        };
    }

    // Apply inline style color if present
    if let Some(ref style_props) = node.style
        && let Some(ref color) = style_props.color
    {
        let color_expr = generate_color_expr(color);
        text_widget = quote! { #text_widget.color(#color_expr) };
    }

    Ok(maybe_wrap_in_container(text_widget, node, message_ident))
}

/// Generate button widget with local variable context
pub(super) fn generate_button_with_locals(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
    local_vars: &std::collections::HashSet<String>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let label_attr = node.attributes.get("label").ok_or_else(|| {
        crate::codegen::CodegenError::InvalidWidget("button requires label attribute".to_string())
    })?;

    let label_expr = generate_attribute_value_with_locals(label_attr, model_ident, local_vars);

    let on_click = node
        .events
        .iter()
        .find(|e| e.event == crate::EventKind::Click);

    let mut button = quote! {
        iced::widget::button(iced::widget::text(#label_expr))
    };

    if let Some(event) = on_click {
        let variant_name = to_upper_camel_case(&event.handler);
        let handler_ident = format_ident!("{}", variant_name);

        let param_expr = if let Some(ref param) = event.param {
            let param_tokens =
                crate::codegen::bindings::generate_expr_with_locals(&param.expr, local_vars);
            quote! { (#param_tokens) }
        } else {
            quote! {}
        };

        button = quote! {
            #button.on_press(#message_ident::#handler_ident #param_expr)
        };
    }

    // Apply styles
    button = apply_widget_style(button, node, "button", style_classes)?;

    Ok(quote! { Into::<Element<'_, #message_ident>>::into(#button) })
}

/// Generate container widget with local variable context
pub(super) fn generate_container_with_locals(
    node: &crate::WidgetNode,
    widget_type: &str,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
    local_vars: &std::collections::HashSet<String>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let children: Vec<TokenStream> = node
        .children
        .iter()
        .map(|child| {
            generate_widget_with_locals(
                child,
                model_ident,
                message_ident,
                style_classes,
                local_vars,
            )
        })
        .collect::<Result<_, _>>()?;

    let mut container = match widget_type {
        "column" => {
            quote! { iced::widget::column({ let children: Vec<Element<'_, #message_ident>> = vec![#(#children),*]; children }) }
        }
        "row" => {
            quote! { iced::widget::row({ let children: Vec<Element<'_, #message_ident>> = vec![#(#children),*]; children }) }
        }
        "scrollable" => {
            quote! { iced::widget::scrollable(iced::widget::column({ let children: Vec<Element<'_, #message_ident>> = vec![#(#children),*]; children })) }
        }
        _ => {
            // container wraps a single child
            if children.len() == 1 {
                let child = &children[0];
                // Bind the child to an explicitly typed Element first. Passing
                // `child.into()` directly to `container` (which itself accepts
                // `impl Into<Element<...>>`) leaves the inner conversion target
                // ambiguous and triggers E0283.
                quote! { iced::widget::container({ let content: Element<'_, #message_ident> = #child; content }) }
            } else {
                quote! { iced::widget::container(iced::widget::column({ let children: Vec<Element<'_, #message_ident>> = vec![#(#children),*]; children })) }
            }
        }
    };

    // Get merged layout from node.layout and style classes
    let merged_layout = get_merged_layout(node, style_classes);

    // Get spacing from attributes or merged layout
    let spacing = node
        .attributes
        .get("spacing")
        .and_then(|attr| {
            if let AttributeValue::Static(s) = attr {
                s.parse::<f32>().ok()
            } else {
                None
            }
        })
        .or_else(|| merged_layout.as_ref().and_then(|l| l.spacing()));

    // Apply spacing for column/row
    if let Some(s) = spacing
        && (widget_type == "column" || widget_type == "row")
    {
        container = quote! { #container.spacing(#s) };
    }

    // Get padding from attributes or merged layout
    let padding = node
        .attributes
        .get("padding")
        .and_then(|attr| {
            if let AttributeValue::Static(s) = attr {
                s.parse::<f32>().ok()
            } else {
                None
            }
        })
        .or_else(|| merged_layout.as_ref().and_then(|l| l.padding()));

    // Apply padding
    if let Some(p) = padding {
        container = quote! { #container.padding(#p) };
    }

    // Apply width from attributes or merged layout
    let width_from_attr = node.attributes.get("width").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            Some(s.clone())
        } else {
            None
        }
    });
    let width_from_layout = merged_layout.as_ref().and_then(|l| l.width());

    if let Some(width) = width_from_attr {
        let width_expr = generate_length_expr(&width);
        container = quote! { #container.width(#width_expr) };
    } else if let Some(layout_width) = width_from_layout {
        let width_expr = generate_layout_length_expr(layout_width);
        container = quote! { #container.width(#width_expr) };
    }

    // Apply height from attributes or merged layout
    let height_from_attr = node.attributes.get("height").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            Some(s.clone())
        } else {
            None
        }
    });
    let height_from_layout = merged_layout.as_ref().and_then(|l| l.height());

    if let Some(height) = height_from_attr {
        let height_expr = generate_length_expr(&height);
        container = quote! { #container.height(#height_expr) };
    } else if let Some(layout_height) = height_from_layout {
        let height_expr = generate_layout_length_expr(layout_height);
        container = quote! { #container.height(#height_expr) };
    }

    // Apply alignment for row/column
    if let Some(align_y) = node.attributes.get("align_y").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            Some(s.clone())
        } else {
            None
        }
    }) && widget_type == "row"
    {
        let alignment_expr = match align_y.to_lowercase().as_str() {
            "top" | "start" => quote! { iced::alignment::Vertical::Top },
            "bottom" | "end" => quote! { iced::alignment::Vertical::Bottom },
            _ => quote! { iced::alignment::Vertical::Center },
        };
        container = quote! { #container.align_y(#alignment_expr) };
    }

    // Apply styles
    if widget_type == "container" {
        container = apply_widget_style(container, node, "container", style_classes)?;
    }

    // Use explicit into() conversion to help type inference with nested containers
    Ok(quote! { Into::<Element<'_, #message_ident>>::into(#container) })
}

/// Generate for loop widget with local variable context
pub(super) fn generate_for_with_locals(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
    local_vars: &std::collections::HashSet<String>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    // Get the 'in' attribute (collection to iterate)
    let in_attr = node.attributes.get("in").ok_or_else(|| {
        crate::codegen::CodegenError::InvalidWidget("for requires 'in' attribute".to_string())
    })?;

    // Get the 'each' attribute (loop variable name)
    let var_name = node
        .attributes
        .get("each")
        .and_then(|attr| {
            if let AttributeValue::Static(s) = attr {
                Some(s.clone())
            } else {
                None
            }
        })
        .unwrap_or_else(|| "item".to_string());

    let var_ident = format_ident!("{}", var_name);

    // Generate the collection expression (raw, without .to_string())
    let collection_expr =
        generate_attribute_value_raw_with_locals(in_attr, model_ident, local_vars);

    // Create new local vars set including the loop variable
    let mut new_local_vars = local_vars.clone();
    new_local_vars.insert(var_name.clone());
    new_local_vars.insert("index".to_string());

    // Generate children widgets with the new local context
    let children: Vec<TokenStream> = node
        .children
        .iter()
        .map(|child| {
            generate_widget_with_locals(
                child,
                model_ident,
                message_ident,
                style_classes,
                &new_local_vars,
            )
        })
        .collect::<Result<_, _>>()?;

    // Generate the for loop that builds widgets
    // Use explicit type annotations to help Rust's type inference
    Ok(quote! {
        {
            let mut widgets: Vec<Element<'_, #message_ident>> = Vec::new();
            for (index, #var_ident) in (#collection_expr).iter().enumerate() {
                let _ = index;
                #(
                    let child_widget: Element<'_, #message_ident> = #children;
                    widgets.push(child_widget);
                )*
            }
            Into::<Element<'_, #message_ident>>::into(iced::widget::column(widgets))
        }
    })
}

/// Generate if widget with local variable context
pub(super) fn generate_if_with_locals(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
    local_vars: &std::collections::HashSet<String>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let condition_attr = node.attributes.get("condition").ok_or_else(|| {
        crate::codegen::CodegenError::InvalidWidget("if requires condition attribute".to_string())
    })?;

    let children: Vec<TokenStream> = node
        .children
        .iter()
        .map(|child| {
            generate_widget_with_locals(
                child,
                model_ident,
                message_ident,
                style_classes,
                local_vars,
            )
        })
        .collect::<Result<_, _>>()?;

    let condition_expr =
        generate_attribute_value_with_locals(condition_attr, model_ident, local_vars);

    Ok(quote! {
        if #condition_expr.parse::<bool>().unwrap_or(false) {
            Into::<Element<'_, #message_ident>>::into(iced::widget::column({ let children: Vec<Element<'_, #message_ident>> = vec![#(#children),*]; children }))
        } else {
            Into::<Element<'_, #message_ident>>::into(iced::widget::column({ let children: Vec<Element<'_, #message_ident>> = vec![]; children }))
        }
    })
}

/// Generate checkbox widget with local variable context
pub(super) fn generate_checkbox_with_locals(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
    local_vars: &std::collections::HashSet<String>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    // Get checked attribute
    let checked_attr = node.attributes.get("checked");
    let checked_expr = if let Some(attr) = checked_attr {
        generate_attribute_value_raw_with_locals(attr, model_ident, local_vars)
    } else {
        quote! { false }
    };

    // Get on_change event
    let on_change = node
        .events
        .iter()
        .find(|e| e.event == crate::EventKind::Change);

    let mut checkbox = quote! {
        iced::widget::checkbox(#checked_expr)
    };

    if let Some(event) = on_change {
        let variant_name = to_upper_camel_case(&event.handler);
        let handler_ident = format_ident!("{}", variant_name);

        let param_expr = if let Some(ref param) = event.param {
            let param_tokens =
                crate::codegen::bindings::generate_expr_with_locals(&param.expr, local_vars);
            quote! { (#param_tokens) }
        } else {
            quote! {}
        };

        checkbox = quote! {
            #checkbox.on_toggle(move |_| #message_ident::#handler_ident #param_expr)
        };
    }

    // Apply size
    if let Some(size) = node.attributes.get("size").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            s.parse::<f32>().ok()
        } else {
            None
        }
    }) {
        checkbox = quote! { #checkbox.size(#size) };
    }

    // Apply styles
    checkbox = apply_widget_style(checkbox, node, "checkbox", style_classes)?;

    Ok(quote! { Into::<Element<'_, #message_ident>>::into(#checkbox) })
}

/// Generate text_input widget with local variable context
pub(super) fn generate_text_input_with_locals(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
    local_vars: &std::collections::HashSet<String>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    // Get placeholder
    let placeholder = node
        .attributes
        .get("placeholder")
        .and_then(|attr| {
            if let AttributeValue::Static(s) = attr {
                Some(s.clone())
            } else {
                None
            }
        })
        .unwrap_or_default();
    let placeholder_lit = proc_macro2::Literal::string(&placeholder);

    // Get value attribute
    let value_attr = node.attributes.get("value");
    let value_expr = if let Some(attr) = value_attr {
        generate_attribute_value_with_locals(attr, model_ident, local_vars)
    } else {
        quote! { String::new() }
    };

    let on_input = node
        .events
        .iter()
        .find(|e| e.event == crate::EventKind::Input);

    let on_submit = node
        .events
        .iter()
        .find(|e| e.event == crate::EventKind::Submit);

    let mut text_input = quote! {
        iced::widget::text_input(#placeholder_lit, &#value_expr)
    };

    // Apply on_input
    if let Some(event) = on_input {
        let variant_name = to_upper_camel_case(&event.handler);
        let handler_ident = format_ident!("{}", variant_name);
        text_input = quote! { #text_input.on_input(|v| #message_ident::#handler_ident(v)) };
    }

    // Apply on_submit
    if let Some(event) = on_submit {
        let variant_name = to_upper_camel_case(&event.handler);
        let handler_ident = format_ident!("{}", variant_name);
        text_input = quote! { #text_input.on_submit(#message_ident::#handler_ident) };
    }

    // Apply size
    if let Some(size) = node.attributes.get("size").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            s.parse::<f32>().ok()
        } else {
            None
        }
    }) {
        text_input = quote! { #text_input.size(#size) };
    }

    // Apply padding
    if let Some(padding) = node.attributes.get("padding").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            s.parse::<f32>().ok()
        } else {
            None
        }
    }) {
        text_input = quote! { #text_input.padding(#padding) };
    }

    // Apply width
    if let Some(width) = node.attributes.get("width").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            Some(generate_length_expr(s))
        } else {
            None
        }
    }) {
        text_input = quote! { #text_input.width(#width) };
    }

    // Apply styles
    text_input = apply_widget_style(text_input, node, "text_input", style_classes)?;

    Ok(quote! { Into::<Element<'_, #message_ident>>::into(#text_input) })
}

/// Generate attribute value expression with local variable context
pub(super) fn generate_attribute_value_with_locals(
    attr: &AttributeValue,
    _model_ident: &syn::Ident,
    local_vars: &std::collections::HashSet<String>,
) -> TokenStream {
    match attr {
        AttributeValue::Static(s) => {
            let lit = proc_macro2::Literal::string(s);
            quote! { #lit.to_string() }
        }
        AttributeValue::Binding(expr) => {
            crate::codegen::bindings::generate_expr_with_locals(&expr.expr, local_vars)
        }
        AttributeValue::Interpolated(parts) => {
            let parts_str: Vec<String> = parts
                .iter()
                .map(|part| match part {
                    InterpolatedPart::Literal(s) => s.clone(),
                    InterpolatedPart::Binding(_) => "{}".to_string(),
                })
                .collect();
            let binding_exprs: Vec<TokenStream> = parts
                .iter()
                .filter_map(|part| {
                    if let InterpolatedPart::Binding(expr) = part {
                        Some(crate::codegen::bindings::generate_expr_with_locals(
                            &expr.expr, local_vars,
                        ))
                    } else {
                        None
                    }
                })
                .collect();

            let format_string = parts_str.join("");
            let lit = proc_macro2::Literal::string(&format_string);

            quote! { format!(#lit, #(#binding_exprs),*) }
        }
    }
}

/// Generate attribute value without `.to_string()` conversion with local variable context
pub(super) fn generate_attribute_value_raw_with_locals(
    attr: &AttributeValue,
    _model_ident: &syn::Ident,
    local_vars: &std::collections::HashSet<String>,
) -> TokenStream {
    match attr {
        AttributeValue::Static(s) => {
            let lit = proc_macro2::Literal::string(s);
            quote! { #lit }
        }
        AttributeValue::Binding(expr) => {
            crate::codegen::bindings::generate_bool_expr_with_locals(&expr.expr, local_vars)
        }
        AttributeValue::Interpolated(parts) => {
            let parts_str: Vec<String> = parts
                .iter()
                .map(|part| match part {
                    InterpolatedPart::Literal(s) => s.clone(),
                    InterpolatedPart::Binding(_) => "{}".to_string(),
                })
                .collect();
            let binding_exprs: Vec<TokenStream> = parts
                .iter()
                .filter_map(|part| {
                    if let InterpolatedPart::Binding(expr) = part {
                        Some(crate::codegen::bindings::generate_expr_with_locals(
                            &expr.expr, local_vars,
                        ))
                    } else {
                        None
                    }
                })
                .collect();

            let format_string = parts_str.join("");
            let lit = proc_macro2::Literal::string(&format_string);

            quote! { format!(#lit, #(#binding_exprs),*) }
        }
    }
}
