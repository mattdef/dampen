//! Advanced widget generators (tooltip, grid, float, for/if,
//! date/time/color pickers, custom widgets).

use super::*;

/// Generate tooltip widget
pub(super) fn generate_tooltip(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let child = node.children.first().ok_or_else(|| {
        crate::codegen::CodegenError::InvalidWidget(
            "tooltip must have exactly one child".to_string(),
        )
    })?;
    let child_widget = generate_widget(child, model_ident, message_ident, style_classes)?;

    let message_attr = node.attributes.get("message").ok_or_else(|| {
        crate::codegen::CodegenError::InvalidWidget(
            "tooltip requires message attribute".to_string(),
        )
    })?;
    let message_expr = generate_attribute_value(message_attr, model_ident);

    Ok(quote! {
        iced::widget::tooltip(#child_widget, #message_expr, iced::widget::tooltip::Position::FollowCursor).into()
    })
}

/// Generate grid widget
pub(super) fn generate_grid(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let children: Vec<TokenStream> = node
        .children
        .iter()
        .map(|child| generate_widget(child, model_ident, message_ident, style_classes))
        .collect::<Result<_, _>>()?;

    let columns = node
        .attributes
        .get("columns")
        .and_then(|attr| {
            if let AttributeValue::Static(s) = attr {
                s.parse::<u32>().ok()
            } else {
                None
            }
        })
        .unwrap_or(1);

    let spacing = node.attributes.get("spacing").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            s.parse::<f32>().ok()
        } else {
            None
        }
    });

    let padding = node.attributes.get("padding").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            s.parse::<f32>().ok()
        } else {
            None
        }
    });

    let grid = quote! {
        iced::widget::grid::Grid::new_with_children(vec![#(#children),*], #columns)
    };

    let grid = if let Some(s) = spacing {
        quote! { #grid.spacing(#s) }
    } else {
        grid
    };

    let grid = if let Some(p) = padding {
        quote! { #grid.padding(#p) }
    } else {
        grid
    };

    Ok(quote! { #grid.into() })
}

/// Generate float widget
pub(super) fn generate_float(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let child = node.children.first().ok_or_else(|| {
        crate::codegen::CodegenError::InvalidWidget("float must have exactly one child".to_string())
    })?;
    let child_widget = generate_widget(child, model_ident, message_ident, style_classes)?;

    let position = node
        .attributes
        .get("position")
        .and_then(|attr| {
            if let AttributeValue::Static(s) = attr {
                Some(s.clone())
            } else {
                None
            }
        })
        .unwrap_or_else(|| "TopRight".to_string());

    let offset_x = node.attributes.get("offset_x").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            s.parse::<f32>().ok()
        } else {
            None
        }
    });

    let offset_y = node.attributes.get("offset_y").and_then(|attr| {
        if let AttributeValue::Static(s) = attr {
            s.parse::<f32>().ok()
        } else {
            None
        }
    });

    let float = match position.as_str() {
        "TopLeft" => quote! { iced::widget::float::float_top_left(#child_widget) },
        "TopRight" => quote! { iced::widget::float::float_top_right(#child_widget) },
        "BottomLeft" => quote! { iced::widget::float::float_bottom_left(#child_widget) },
        "BottomRight" => quote! { iced::widget::float::float_bottom_right(#child_widget) },
        _ => quote! { iced::widget::float::float_top_right(#child_widget) },
    };

    let float = if let (Some(ox), Some(oy)) = (offset_x, offset_y) {
        quote! { #float.offset_x(#ox).offset_y(#oy) }
    } else if let Some(ox) = offset_x {
        quote! { #float.offset_x(#ox) }
    } else if let Some(oy) = offset_y {
        quote! { #float.offset_y(#oy) }
    } else {
        float
    };

    Ok(quote! { #float.into() })
}

/// Generate for loop widget (iterates over collection)
///
/// Expects attributes:
/// - `each`: variable name for each item (e.g., "task")
/// - `in`: binding expression for the collection (e.g., "{filtered_tasks}")
pub(super) fn generate_for(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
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
    let collection_expr = generate_attribute_value_raw(in_attr, model_ident);

    // Generate children widgets
    let children: Vec<TokenStream> = node
        .children
        .iter()
        .map(|child| generate_widget(child, model_ident, message_ident, style_classes))
        .collect::<Result<_, _>>()?;

    // Generate the for loop that builds widgets
    Ok(quote! {
        {
            let items: Vec<_> = #collection_expr;
            let widgets: Vec<iced::Element<'_, #message_ident>> = items
                .iter()
                .enumerate()
                .flat_map(|(index, #var_ident)| {
                    let _ = index; // Suppress unused warning if not used
                    vec![#(#children),*]
                })
                .collect();
            iced::widget::column(widgets).into()
        }
    })
}

/// Generate if widget
pub(super) fn generate_if(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let condition_attr = node.attributes.get("condition").ok_or_else(|| {
        crate::codegen::CodegenError::InvalidWidget("if requires condition attribute".to_string())
    })?;

    let children: Vec<TokenStream> = node
        .children
        .iter()
        .map(|child| generate_widget(child, model_ident, message_ident, style_classes))
        .collect::<Result<_, _>>()?;

    let condition_expr = generate_attribute_value(condition_attr, model_ident);

    Ok(quote! {
        if #condition_expr.parse::<bool>().unwrap_or(false) {
            iced::widget::column(vec![#(#children),*]).into()
        } else {
            iced::widget::column(vec![]).into()
        }
    })
}

/// Generate custom widget
/// Generate DatePicker widget
pub(super) fn generate_date_picker(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let show = node
        .attributes
        .get("show")
        .map(|attr| match attr {
            AttributeValue::Binding(b) => crate::codegen::bindings::generate_bool_expr(&b.expr),
            AttributeValue::Static(s) => {
                let v = s == "true";
                quote! { #v }
            }
            _ => quote! { false },
        })
        .unwrap_or(quote! { false });

    let date = if let Some(attr) = node.attributes.get("value") {
        match attr {
            AttributeValue::Binding(b) => {
                let expr = crate::codegen::bindings::generate_bool_expr(&b.expr);
                quote! { iced_aw::date_picker::Date::from(#expr) }
            }
            AttributeValue::Static(s) => {
                let format = node
                    .attributes
                    .get("format")
                    .map(|f| match f {
                        AttributeValue::Static(fs) => fs.as_str(),
                        _ => "%Y-%m-%d",
                    })
                    .unwrap_or("%Y-%m-%d");
                quote! {
                    iced_aw::date_picker::Date::from(
                        chrono::NaiveDate::parse_from_str(#s, #format).unwrap_or_default()
                    )
                }
            }
            _ => quote! { iced_aw::date_picker::Date::today() },
        }
    } else {
        quote! { iced_aw::date_picker::Date::today() }
    };

    let on_cancel = if let Some(h) = node
        .events
        .iter()
        .find(|e| e.event == crate::EventKind::Cancel)
    {
        let msg = format_ident!("{}", h.handler);
        quote! { #message_ident::#msg }
    } else {
        quote! { #message_ident::None }
    };

    let on_submit = if let Some(h) = node
        .events
        .iter()
        .find(|e| e.event == crate::EventKind::Submit)
    {
        let msg = format_ident!("{}", h.handler);
        quote! {
            |date| {
                let s = chrono::NaiveDate::from(date).format("%Y-%m-%d").to_string();
                #message_ident::#msg(s)
            }
        }
    } else {
        quote! { |_| #message_ident::None }
    };

    let underlay = if let Some(child) = node.children.first() {
        generate_widget(child, model_ident, message_ident, style_classes)?
    } else {
        quote! { iced::widget::text("Missing child") }
    };

    Ok(quote! {
        iced_aw::widgets::date_picker::DatePicker::new(
            #show,
            #date,
            #underlay,
            #on_cancel,
            #on_submit
        )
    })
}

/// Generate ColorPicker widget
pub(super) fn generate_color_picker(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let show = node
        .attributes
        .get("show")
        .map(|attr| match attr {
            AttributeValue::Binding(b) => crate::codegen::bindings::generate_bool_expr(&b.expr),
            AttributeValue::Static(s) => {
                let v = s == "true";
                quote! { #v }
            }
            _ => quote! { false },
        })
        .unwrap_or(quote! { false });

    let color = if let Some(attr) = node.attributes.get("value") {
        match attr {
            AttributeValue::Binding(b) => {
                let expr = crate::codegen::bindings::generate_expr(&b.expr);
                quote! { iced::Color::from_hex(&#expr.to_string()).unwrap_or(iced::Color::BLACK) }
            }
            AttributeValue::Static(s) => {
                quote! { iced::Color::from_hex(#s).unwrap_or(iced::Color::BLACK) }
            }
            _ => quote! { iced::Color::BLACK },
        }
    } else {
        quote! { iced::Color::BLACK }
    };

    let on_cancel = if let Some(h) = node
        .events
        .iter()
        .find(|e| e.event == crate::EventKind::Cancel)
    {
        let msg = format_ident!("{}", h.handler);
        quote! { #message_ident::#msg }
    } else {
        quote! { #message_ident::None }
    };

    let on_submit = if let Some(h) = node
        .events
        .iter()
        .find(|e| e.event == crate::EventKind::Submit)
    {
        let msg = format_ident!("{}", h.handler);
        quote! {
            |color| {
                let s = iced::color!(color).to_string();
                #message_ident::#msg(s)
            }
        }
    } else {
        quote! { |_| #message_ident::None }
    };

    let underlay = if let Some(child) = node.children.first() {
        generate_widget(child, model_ident, message_ident, style_classes)?
    } else {
        quote! { iced::widget::text("Missing child") }
    };

    Ok(quote! {
        iced_aw::widgets::color_picker::ColorPicker::new(
            #show,
            #color,
            #underlay,
            #on_cancel,
            #on_submit
        )
    })
}

/// Generate TimePicker widget
pub(super) fn generate_time_picker(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let show = node
        .attributes
        .get("show")
        .map(|attr| match attr {
            AttributeValue::Binding(b) => crate::codegen::bindings::generate_bool_expr(&b.expr),
            AttributeValue::Static(s) => {
                let v = s == "true";
                quote! { #v }
            }
            _ => quote! { false },
        })
        .unwrap_or(quote! { false });

    let time = if let Some(attr) = node.attributes.get("value") {
        match attr {
            AttributeValue::Binding(b) => {
                let expr = crate::codegen::bindings::generate_bool_expr(&b.expr);
                quote! { iced_aw::time_picker::Time::from(#expr) }
            }
            AttributeValue::Static(s) => {
                let format = node
                    .attributes
                    .get("format")
                    .map(|f| match f {
                        AttributeValue::Static(fs) => fs.as_str(),
                        _ => "%H:%M:%S",
                    })
                    .unwrap_or("%H:%M:%S");
                quote! {
                    iced_aw::time_picker::Time::from(
                        chrono::NaiveTime::parse_from_str(#s, #format).unwrap_or_default()
                    )
                }
            }
            _ => {
                quote! { iced_aw::time_picker::Time::from(chrono::Local::now().naive_local().time()) }
            }
        }
    } else {
        quote! { iced_aw::time_picker::Time::from(chrono::Local::now().naive_local().time()) }
    };

    let use_24h = node.attributes.get("use_24h").map(|attr| match attr {
        AttributeValue::Binding(b) => crate::codegen::bindings::generate_bool_expr(&b.expr),
        AttributeValue::Static(s) => {
            let v = s == "true";
            quote! { #v }
        }
        _ => quote! { false },
    });

    let show_seconds = node.attributes.get("show_seconds").map(|attr| match attr {
        AttributeValue::Binding(b) => crate::codegen::bindings::generate_bool_expr(&b.expr),
        AttributeValue::Static(s) => {
            let v = s == "true";
            quote! { #v }
        }
        _ => quote! { false },
    });

    let on_cancel = if let Some(h) = node
        .events
        .iter()
        .find(|e| e.event == crate::EventKind::Cancel)
    {
        let msg = format_ident!("{}", h.handler);
        quote! { #message_ident::#msg }
    } else {
        quote! { #message_ident::None }
    };

    let on_submit = if let Some(h) = node
        .events
        .iter()
        .find(|e| e.event == crate::EventKind::Submit)
    {
        let msg = format_ident!("{}", h.handler);
        quote! {
            |time| {
                let s = chrono::NaiveTime::from(time).format("%H:%M:%S").to_string();
                #message_ident::#msg(s)
            }
        }
    } else {
        quote! { |_| #message_ident::None }
    };

    let underlay = if let Some(child) = node.children.first() {
        generate_widget(child, model_ident, message_ident, style_classes)?
    } else {
        quote! { iced::widget::text("Missing child") }
    };

    let mut picker_setup = quote! {
        let mut picker = iced_aw::widgets::time_picker::TimePicker::new(
            #show,
            #time,
            #underlay,
            #on_cancel,
            #on_submit
        );
    };

    if let Some(use_24h_expr) = use_24h {
        picker_setup.extend(quote! {
            if #use_24h_expr {
                picker = picker.use_24h();
            }
        });
    }

    if let Some(show_seconds_expr) = show_seconds {
        picker_setup.extend(quote! {
            if #show_seconds_expr {
                picker = picker.show_seconds();
            }
        });
    }

    Ok(quote! {
        {
            #picker_setup
            picker
        }
    })
}

pub(super) fn generate_custom_widget(
    node: &crate::WidgetNode,
    name: &str,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let widget_ident = format_ident!("{}", name);
    let children: Vec<TokenStream> = node
        .children
        .iter()
        .map(|child| generate_widget(child, model_ident, message_ident, style_classes))
        .collect::<Result<_, _>>()?;

    Ok(quote! {
        #widget_ident(vec![#(#children),*]).into()
    })
}
