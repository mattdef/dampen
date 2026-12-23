//! Style application and per-widget style-struct generation.
//! Extracted from `view.rs`; see `docs/FEATURE_MATRIX.md`.

use super::*;

/// Apply inline styles or CSS classes to a widget
///
/// Priority order:
/// 1. Inline styles (node.style) - highest priority
/// 2. CSS classes (node.classes) - medium priority
/// 3. Default Iced styles - lowest priority (fallback)
pub(super) fn apply_widget_style(
    widget: TokenStream,
    node: &crate::WidgetNode,
    widget_type: &str,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    // Check if widget has any styling
    let has_inline_style = node.style.is_some();
    let has_classes = !node.classes.is_empty();

    // Check for dynamic class binding (e.g., class="{if filter == 'All' then 'btn_primary' else 'btn_filter'}")
    let class_binding = node.attributes.get("class").and_then(|attr| match attr {
        AttributeValue::Binding(expr) => Some(expr),
        _ => None,
    });
    let has_class_binding = class_binding.is_some();

    if !has_inline_style && !has_classes && !has_class_binding {
        // No styling needed, return widget as-is
        return Ok(widget);
    }

    // Get style class if widget has classes
    let style_class = if let Some(class_name) = node.classes.first() {
        style_classes.get(class_name)
    } else {
        None
    };

    // Generate style closure based on priority
    if let Some(ref style_props) = node.style {
        // Priority 1: Inline styles
        let style_closure =
            generate_inline_style_closure(style_props, widget_type, &node.kind, style_class)?;
        Ok(quote! {
            #widget.style(#style_closure)
        })
    } else if let Some(class_name) = node.classes.first() {
        // Priority 2: CSS class (use first class for now)
        // Generate a wrapper closure that matches the widget's expected signature
        let style_fn_ident = format_ident!("style_{}", class_name.replace('-', "_"));

        match widget_type {
            "text_input" => {
                // text_input.style() expects fn(theme, status) -> text_input::Style
                // Style class functions return container::Style, so we need to convert
                Ok(quote! {
                    #widget.style(|theme: &iced::Theme, _status: iced::widget::text_input::Status| {
                        let container_style = #style_fn_ident(theme);
                        iced::widget::text_input::Style {
                            background: container_style.background.unwrap_or(iced::Background::Color(theme.extended_palette().background.base.color)),
                            border: container_style.border,
                            icon: theme.extended_palette().background.base.text,
                            placeholder: theme.extended_palette().background.weak.text,
                            value: container_style.text_color.unwrap_or(theme.extended_palette().background.base.text),
                            selection: theme.extended_palette().primary.weak.color,
                        }
                    })
                })
            }
            "checkbox" => {
                // checkbox.style() expects fn(theme, status) -> checkbox::Style
                // Check if the style class has state variants (needs 2-arg call with button::Status)
                let has_state_variants = style_class
                    .map(|sc| !sc.state_variants.is_empty())
                    .unwrap_or(false);

                if has_state_variants {
                    // Style function expects (theme, button::Status), map checkbox status to button status
                    Ok(quote! {
                        #widget.style(|theme: &iced::Theme, status: iced::widget::checkbox::Status| {
                            // Map checkbox status to button status for the style function
                            let button_status = match status {
                                iced::widget::checkbox::Status::Active { .. } => iced::widget::button::Status::Active,
                                iced::widget::checkbox::Status::Hovered { .. } => iced::widget::button::Status::Hovered,
                                iced::widget::checkbox::Status::Disabled { .. } => iced::widget::button::Status::Disabled,
                            };
                            let button_style = #style_fn_ident(theme, button_status);
                            iced::widget::checkbox::Style {
                                background: button_style.background.unwrap_or(iced::Background::Color(iced::Color::WHITE)),
                                icon_color: button_style.text_color,
                                border: button_style.border,
                                text_color: None,
                            }
                        })
                    })
                } else {
                    // Style function expects only theme (container style)
                    Ok(quote! {
                        #widget.style(|theme: &iced::Theme, _status: iced::widget::checkbox::Status| {
                            let container_style = #style_fn_ident(theme);
                            iced::widget::checkbox::Style {
                                background: container_style.background.unwrap_or(iced::Background::Color(iced::Color::WHITE)),
                                icon_color: container_style.text_color,
                                border: container_style.border,
                                text_color: None,
                            }
                        })
                    })
                }
            }
            "button" => {
                // button.style() expects fn(theme, status) -> button::Style
                // Style class functions for buttons already have the correct signature
                Ok(quote! {
                    #widget.style(#style_fn_ident)
                })
            }
            _ => {
                // Default: container-style widgets (container, row, column, etc.)
                Ok(quote! {
                    #widget.style(#style_fn_ident)
                })
            }
        }
    } else if let Some(binding_expr) = class_binding {
        // Priority 3: Dynamic class binding
        generate_dynamic_class_style(widget, binding_expr, widget_type, style_classes)
    } else {
        Ok(widget)
    }
}

/// Generate style application for dynamic class bindings
///
/// Generates code that evaluates the binding at runtime and dispatches
/// to the appropriate style function based on the class name.
pub(super) fn generate_dynamic_class_style(
    widget: TokenStream,
    binding_expr: &crate::expr::BindingExpr,
    widget_type: &str,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    // Generate code to evaluate the binding
    let class_expr = crate::codegen::bindings::generate_expr(&binding_expr.expr);

    match widget_type {
        "button" => {
            // Generate match arms only for button-compatible style classes
            // (those with state variants, which generate fn(theme, status) -> button::Style)
            let mut match_arms = Vec::new();
            let mut class_names: Vec<&String> = style_classes.keys().collect();
            class_names.sort();
            for class_name in class_names {
                let Some(style_class) = style_classes.get(class_name) else {
                    continue;
                };
                // Only include classes that have state variants (button styles)
                if !style_class.state_variants.is_empty() {
                    let style_fn = format_ident!("style_{}", class_name.replace('-', "_"));
                    let class_lit = proc_macro2::Literal::string(class_name);
                    match_arms.push(quote! {
                        #class_lit => #style_fn(_theme, status),
                    });
                }
            }

            Ok(quote! {
                #widget.style({
                    let __class_name = #class_expr;
                    move |_theme: &iced::Theme, status: iced::widget::button::Status| {
                        match __class_name.as_str() {
                            #(#match_arms)*
                            _ => iced::widget::button::Style::default(),
                        }
                    }
                })
            })
        }
        "checkbox" => {
            // For checkboxes, map checkbox status to button status
            // Only use style classes with state variants
            let mut checkbox_match_arms = Vec::new();
            let mut class_names: Vec<&String> = style_classes.keys().collect();
            class_names.sort();
            for class_name in class_names {
                let Some(style_class) = style_classes.get(class_name) else {
                    continue;
                };
                if !style_class.state_variants.is_empty() {
                    let style_fn = format_ident!("style_{}", class_name.replace('-', "_"));
                    let class_lit = proc_macro2::Literal::string(class_name);
                    checkbox_match_arms.push(quote! {
                        #class_lit => {
                            let button_style = #style_fn(_theme, button_status);
                            iced::widget::checkbox::Style {
                                background: button_style.background.unwrap_or(iced::Background::Color(iced::Color::WHITE)),
                                icon_color: button_style.text_color,
                                border: button_style.border,
                                text_color: None,
                            }
                        }
                    });
                }
            }
            Ok(quote! {
                #widget.style({
                    let __class_name = #class_expr;
                    move |_theme: &iced::Theme, status: iced::widget::checkbox::Status| {
                        let button_status = match status {
                            iced::widget::checkbox::Status::Active { .. } => iced::widget::button::Status::Active,
                            iced::widget::checkbox::Status::Hovered { .. } => iced::widget::button::Status::Hovered,
                            iced::widget::checkbox::Status::Disabled { .. } => iced::widget::button::Status::Disabled,
                        };
                        match __class_name.as_str() {
                            #(#checkbox_match_arms)*
                            _ => iced::widget::checkbox::Style::default(),
                        }
                    }
                })
            })
        }
        _ => {
            // For other widgets (container, etc.), use container style functions
            // Only include classes without state variants (container styles)
            let mut container_match_arms = Vec::new();
            let mut class_names: Vec<&String> = style_classes.keys().collect();
            class_names.sort();
            for class_name in class_names {
                let Some(style_class) = style_classes.get(class_name) else {
                    continue;
                };
                if style_class.state_variants.is_empty() {
                    let style_fn = format_ident!("style_{}", class_name.replace('-', "_"));
                    let class_lit = proc_macro2::Literal::string(class_name);
                    container_match_arms.push(quote! {
                        #class_lit => #style_fn(_theme),
                    });
                }
            }
            Ok(quote! {
                #widget.style({
                    let __class_name = #class_expr;
                    move |_theme: &iced::Theme| {
                        match __class_name.as_str() {
                            #(#container_match_arms)*
                            _ => iced::widget::container::Style::default(),
                        }
                    }
                })
            })
        }
    }
}

/// Generate state-specific style application code
///
/// Creates a match expression that applies different styles based on widget state.
/// Merges base style with state-specific overrides.
///
/// # Arguments
/// * `base_style` - The base style struct (used when state is None)
/// * `style_class` - The style class containing state variants
/// * `widget_state_ident` - Identifier for the widget_state variable
/// * `style_struct_fn` - Function to generate style struct from StyleProperties
pub(super) fn generate_state_style_match(
    base_style: TokenStream,
    style_class: &StyleClass,
    widget_state_ident: &syn::Ident,
    style_struct_fn: fn(&StyleProperties) -> Result<TokenStream, crate::codegen::CodegenError>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    use crate::ir::theme::WidgetState;

    // Collect all state variants in a deterministic order
    let mut state_arms = Vec::new();

    for state in [
        WidgetState::Hover,
        WidgetState::Focus,
        WidgetState::Active,
        WidgetState::Disabled,
    ] {
        let Some(state_props) = style_class.state_variants.get(&state) else {
            continue;
        };
        let state_variant = match state {
            WidgetState::Hover => quote! { ::dampen::ir::WidgetState::Hover },
            WidgetState::Focus => quote! { ::dampen::ir::WidgetState::Focus },
            WidgetState::Active => quote! { ::dampen::ir::WidgetState::Active },
            WidgetState::Disabled => quote! { ::dampen::ir::WidgetState::Disabled },
        };

        // Generate style struct for this state
        let state_style = style_struct_fn(state_props)?;

        state_arms.push(quote! {
            Some(#state_variant) => #state_style
        });
    }

    // Generate match expression
    Ok(quote! {
        match #widget_state_ident {
            #(#state_arms,)*
            None => #base_style
        }
    })
}

/// Generate inline style closure for a widget
///
/// Creates a closure like: |_theme: &iced::Theme, status| { ... }
///
/// # State-Aware Styling
///
/// When a widget has state variants (hover, focus, etc.), this generates
/// code that maps the status parameter to WidgetState and applies the
/// appropriate style.
///
/// # Arguments
/// * `style_props` - Base style properties for the widget
/// * `widget_type` - Type of widget ("button", "text_input", etc.)
/// * `widget_kind` - The WidgetKind enum (needed for status mapping)
/// * `style_class` - Optional style class with state variants
pub(super) fn generate_inline_style_closure(
    style_props: &StyleProperties,
    widget_type: &str,
    widget_kind: &WidgetKind,
    style_class: Option<&StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    // Check if we have state-specific styling
    let has_state_variants = style_class
        .map(|sc| !sc.state_variants.is_empty())
        .unwrap_or(false);

    match widget_type {
        "button" => {
            let base_style = generate_button_style_struct(style_props)?;

            if has_state_variants {
                // Generate state-aware closure
                let status_ident = format_ident!("status");
                if let Some(status_mapping) =
                    crate::codegen::status_mapping::generate_status_mapping(
                        widget_kind,
                        &status_ident,
                    )
                {
                    let widget_state_ident = format_ident!("widget_state");
                    // Safe: has_state_variants guarantees style_class.is_some()
                    let class = style_class.ok_or_else(|| {
                        crate::codegen::CodegenError::InvalidWidget(
                            "Expected style class with state variants".to_string(),
                        )
                    })?;
                    let style_match = generate_state_style_match(
                        base_style,
                        class,
                        &widget_state_ident,
                        generate_button_style_struct,
                    )?;

                    Ok(quote! {
                        |_theme: &iced::Theme, #status_ident: iced::widget::button::Status| {
                            // Map Iced status to WidgetState
                            let #widget_state_ident = #status_mapping;

                            // Apply state-specific styling
                            #style_match
                        }
                    })
                } else {
                    // Widget kind doesn't support status mapping, fall back to simple closure
                    Ok(quote! {
                        |_theme: &iced::Theme, _status: iced::widget::button::Status| {
                            #base_style
                        }
                    })
                }
            } else {
                // No state variants, use simple closure
                Ok(quote! {
                    |_theme: &iced::Theme, _status: iced::widget::button::Status| {
                        #base_style
                    }
                })
            }
        }
        "container" => {
            let style_struct = generate_container_style_struct(style_props)?;
            Ok(quote! {
                |_theme: &iced::Theme| {
                    #style_struct
                }
            })
        }
        "text_input" => {
            let base_style = generate_text_input_style_struct(style_props)?;

            if has_state_variants {
                // Generate state-aware closure
                let status_ident = format_ident!("status");
                if let Some(status_mapping) =
                    crate::codegen::status_mapping::generate_status_mapping(
                        widget_kind,
                        &status_ident,
                    )
                {
                    let widget_state_ident = format_ident!("widget_state");
                    let class = style_class.ok_or_else(|| {
                        crate::codegen::CodegenError::InvalidWidget(
                            "Expected style class with state variants".to_string(),
                        )
                    })?;
                    let style_match = generate_state_style_match(
                        base_style,
                        class,
                        &widget_state_ident,
                        generate_text_input_style_struct,
                    )?;

                    Ok(quote! {
                        |_theme: &iced::Theme, #status_ident: iced::widget::text_input::Status| {
                            // Map Iced status to WidgetState
                            let #widget_state_ident = #status_mapping;

                            // Apply state-specific styling
                            #style_match
                        }
                    })
                } else {
                    // Widget kind doesn't support status mapping, fall back to simple closure
                    Ok(quote! {
                        |_theme: &iced::Theme, _status: iced::widget::text_input::Status| {
                            #base_style
                        }
                    })
                }
            } else {
                // No state variants, use simple closure
                Ok(quote! {
                    |_theme: &iced::Theme, _status: iced::widget::text_input::Status| {
                        #base_style
                    }
                })
            }
        }
        "checkbox" => {
            let base_style = generate_checkbox_style_struct(style_props)?;

            if has_state_variants {
                let status_ident = format_ident!("status");
                if let Some(status_mapping) =
                    crate::codegen::status_mapping::generate_status_mapping(
                        widget_kind,
                        &status_ident,
                    )
                {
                    let widget_state_ident = format_ident!("widget_state");
                    let class = style_class.ok_or_else(|| {
                        crate::codegen::CodegenError::InvalidWidget(
                            "Expected style class with state variants".to_string(),
                        )
                    })?;
                    let style_match = generate_state_style_match(
                        base_style,
                        class,
                        &widget_state_ident,
                        generate_checkbox_style_struct,
                    )?;

                    Ok(quote! {
                        |_theme: &iced::Theme, #status_ident: iced::widget::checkbox::Status| {
                            let #widget_state_ident = #status_mapping;
                            #style_match
                        }
                    })
                } else {
                    Ok(quote! {
                        |_theme: &iced::Theme, _status: iced::widget::checkbox::Status| {
                            #base_style
                        }
                    })
                }
            } else {
                Ok(quote! {
                    |_theme: &iced::Theme, _status: iced::widget::checkbox::Status| {
                        #base_style
                    }
                })
            }
        }
        "toggler" => {
            let base_style = generate_toggler_style_struct(style_props)?;

            if has_state_variants {
                let status_ident = format_ident!("status");
                if let Some(status_mapping) =
                    crate::codegen::status_mapping::generate_status_mapping(
                        widget_kind,
                        &status_ident,
                    )
                {
                    let widget_state_ident = format_ident!("widget_state");
                    let class = style_class.ok_or_else(|| {
                        crate::codegen::CodegenError::InvalidWidget(
                            "Expected style class with state variants".to_string(),
                        )
                    })?;
                    let style_match = generate_state_style_match(
                        base_style,
                        class,
                        &widget_state_ident,
                        generate_toggler_style_struct,
                    )?;

                    Ok(quote! {
                        |_theme: &iced::Theme, #status_ident: iced::widget::toggler::Status| {
                            let #widget_state_ident = #status_mapping;
                            #style_match
                        }
                    })
                } else {
                    Ok(quote! {
                        |_theme: &iced::Theme, _status: iced::widget::toggler::Status| {
                            #base_style
                        }
                    })
                }
            } else {
                Ok(quote! {
                    |_theme: &iced::Theme, _status: iced::widget::toggler::Status| {
                        #base_style
                    }
                })
            }
        }
        "slider" => {
            let base_style = generate_slider_style_struct(style_props)?;

            if has_state_variants {
                let status_ident = format_ident!("status");
                if let Some(status_mapping) =
                    crate::codegen::status_mapping::generate_status_mapping(
                        widget_kind,
                        &status_ident,
                    )
                {
                    let widget_state_ident = format_ident!("widget_state");
                    let class = style_class.ok_or_else(|| {
                        crate::codegen::CodegenError::InvalidWidget(
                            "Expected style class with state variants".to_string(),
                        )
                    })?;
                    let style_match = generate_state_style_match(
                        base_style,
                        class,
                        &widget_state_ident,
                        generate_slider_style_struct,
                    )?;

                    Ok(quote! {
                        |_theme: &iced::Theme, #status_ident: iced::widget::slider::Status| {
                            let #widget_state_ident = #status_mapping;
                            #style_match
                        }
                    })
                } else {
                    Ok(quote! {
                        |_theme: &iced::Theme, _status: iced::widget::slider::Status| {
                            #base_style
                        }
                    })
                }
            } else {
                Ok(quote! {
                    |_theme: &iced::Theme, _status: iced::widget::slider::Status| {
                        #base_style
                    }
                })
            }
        }
        _ => {
            // For unsupported widgets, return a no-op closure
            Ok(quote! {
                |_theme: &iced::Theme| iced::widget::container::Style::default()
            })
        }
    }
}

// ============================================================================
// Helper Functions (copied from theme.rs for reuse)
// ============================================================================

/// Generate iced::Color from Color IR
pub(super) fn generate_color_expr(color: &Color) -> TokenStream {
    let r = color.r;
    let g = color.g;
    let b = color.b;
    let a = color.a;
    quote! {
        iced::Color::from_rgba(#r, #g, #b, #a)
    }
}

/// Generate iced::Background from Background IR
pub(super) fn generate_background_expr(bg: &Background) -> TokenStream {
    match bg {
        Background::Color(color) => {
            let color_expr = generate_color_expr(color);
            quote! { iced::Background::Color(#color_expr) }
        }
        Background::Gradient(gradient) => generate_gradient_expr(gradient),
        Background::Image { .. } => {
            quote! { iced::Background::Color(iced::Color::TRANSPARENT) }
        }
    }
}

/// Generate iced::Gradient from Gradient IR
pub(super) fn generate_gradient_expr(gradient: &Gradient) -> TokenStream {
    match gradient {
        Gradient::Linear { angle, stops } => {
            let radians = angle * (std::f32::consts::PI / 180.0);
            let color_exprs: Vec<_> = stops
                .iter()
                .map(|s| generate_color_expr(&s.color))
                .collect();
            let offsets: Vec<_> = stops.iter().map(|s| s.offset).collect();

            quote! {
                iced::Background::Gradient(iced::Gradient::Linear(
                    iced::gradient::Linear::new(#radians)
                        #(.add_stop(#offsets, #color_exprs))*
                ))
            }
        }
        Gradient::Radial { stops, .. } => {
            // Fallback to linear for radial (Iced limitation)
            let color_exprs: Vec<_> = stops
                .iter()
                .map(|s| generate_color_expr(&s.color))
                .collect();
            let offsets: Vec<_> = stops.iter().map(|s| s.offset).collect();

            quote! {
                iced::Background::Gradient(iced::Gradient::Linear(
                    iced::gradient::Linear::new(0.0)
                        #(.add_stop(#offsets, #color_exprs))*
                ))
            }
        }
    }
}

/// Generate iced::Border from Border IR
pub(super) fn generate_border_expr(border: &Border) -> TokenStream {
    let width = border.width;
    let color_expr = generate_color_expr(&border.color);
    let radius_expr = generate_border_radius_expr(&border.radius);

    quote! {
        iced::Border {
            width: #width,
            color: #color_expr,
            radius: #radius_expr,
        }
    }
}

/// Generate iced::border::Radius from BorderRadius IR
pub(super) fn generate_border_radius_expr(radius: &BorderRadius) -> TokenStream {
    let tl = radius.top_left;
    let tr = radius.top_right;
    let br = radius.bottom_right;
    let bl = radius.bottom_left;

    quote! {
        iced::border::Radius::from(#tl).top_right(#tr).bottom_right(#br).bottom_left(#bl)
    }
}

/// Generate iced::Shadow from Shadow IR
pub(super) fn generate_shadow_expr(shadow: &Shadow) -> TokenStream {
    let offset_x = shadow.offset_x;
    let offset_y = shadow.offset_y;
    let blur = shadow.blur_radius;
    let color_expr = generate_color_expr(&shadow.color);

    quote! {
        iced::Shadow {
            offset: iced::Vector::new(#offset_x, #offset_y),
            blur_radius: #blur,
            color: #color_expr,
        }
    }
}

/// Generate iced::widget::button::Style struct from StyleProperties
///
/// When no explicit color is set, uses theme text color via _theme parameter
/// that's available in the style closure scope.
pub(super) fn generate_button_style_struct(
    props: &StyleProperties,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let background_expr = props
        .background
        .as_ref()
        .map(|bg| {
            let expr = generate_background_expr(bg);
            quote! { Some(#expr) }
        })
        .unwrap_or_else(|| quote! { None });

    // Use theme text color as fallback instead of hardcoded BLACK
    let text_color_expr = props
        .color
        .as_ref()
        .map(generate_color_expr)
        .unwrap_or_else(|| quote! { _theme.extended_palette().background.base.text });

    let border_expr = props
        .border
        .as_ref()
        .map(generate_border_expr)
        .unwrap_or_else(|| quote! { iced::Border::default() });

    let shadow_expr = props
        .shadow
        .as_ref()
        .map(generate_shadow_expr)
        .unwrap_or_else(|| quote! { iced::Shadow::default() });

    Ok(quote! {
        iced::widget::button::Style {
            background: #background_expr,
            text_color: #text_color_expr,
            border: #border_expr,
            shadow: #shadow_expr,
            snap: false,
        }
    })
}

/// Generate iced::widget::container::Style struct from StyleProperties
pub(super) fn generate_container_style_struct(
    props: &StyleProperties,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let background_expr = props
        .background
        .as_ref()
        .map(|bg| {
            let expr = generate_background_expr(bg);
            quote! { Some(#expr) }
        })
        .unwrap_or_else(|| quote! { None });

    let text_color_expr = props
        .color
        .as_ref()
        .map(|color| {
            let color_expr = generate_color_expr(color);
            quote! { Some(#color_expr) }
        })
        .unwrap_or_else(|| quote! { None });

    let border_expr = props
        .border
        .as_ref()
        .map(generate_border_expr)
        .unwrap_or_else(|| quote! { iced::Border::default() });

    let shadow_expr = props
        .shadow
        .as_ref()
        .map(generate_shadow_expr)
        .unwrap_or_else(|| quote! { iced::Shadow::default() });

    Ok(quote! {
        iced::widget::container::Style {
            background: #background_expr,
            text_color: #text_color_expr,
            border: #border_expr,
            shadow: #shadow_expr,
            snap: false,
        }
    })
}

/// Generate iced::widget::text_input::Style struct from StyleProperties
///
/// When no explicit colors are set, uses theme text colors via _theme parameter
/// that's available in the style closure scope.
pub(super) fn generate_text_input_style_struct(
    props: &StyleProperties,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let background_expr = props
        .background
        .as_ref()
        .map(|bg| {
            let expr = generate_background_expr(bg);
            quote! { #expr }
        })
        .unwrap_or_else(
            || quote! { iced::Background::Color(_theme.extended_palette().background.base.color) },
        );

    let border_expr = props
        .border
        .as_ref()
        .map(generate_border_expr)
        .unwrap_or_else(|| quote! { iced::Border::default() });

    // Use theme colors as fallback instead of hardcoded colors
    let value_color = props
        .color
        .as_ref()
        .map(generate_color_expr)
        .unwrap_or_else(|| quote! { _theme.extended_palette().background.base.text });

    Ok(quote! {
        iced::widget::text_input::Style {
            background: #background_expr,
            border: #border_expr,
            icon: _theme.extended_palette().background.base.text,
            placeholder: _theme.extended_palette().background.weak.text,
            value: #value_color,
            selection: _theme.extended_palette().primary.weak.color,
        }
    })
}

/// Generate checkbox style struct from StyleProperties
///
/// When no explicit colors are set, uses theme colors via _theme parameter
/// that's available in the style closure scope.
pub(super) fn generate_checkbox_style_struct(
    props: &StyleProperties,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let background_expr = props
        .background
        .as_ref()
        .map(|bg| {
            let expr = generate_background_expr(bg);
            quote! { #expr }
        })
        .unwrap_or_else(
            || quote! { iced::Background::Color(_theme.extended_palette().background.base.color) },
        );

    let border_expr = props
        .border
        .as_ref()
        .map(generate_border_expr)
        .unwrap_or_else(|| quote! { iced::Border::default() });

    // Use theme text color as fallback instead of hardcoded BLACK
    let text_color = props
        .color
        .as_ref()
        .map(generate_color_expr)
        .unwrap_or_else(|| quote! { _theme.extended_palette().primary.base.color });

    Ok(quote! {
        iced::widget::checkbox::Style {
            background: #background_expr,
            icon_color: #text_color,
            border: #border_expr,
            text_color: None,
        }
    })
}

/// Generate toggler style struct from StyleProperties
pub(super) fn generate_toggler_style_struct(
    props: &StyleProperties,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let background_expr = props
        .background
        .as_ref()
        .map(|bg| {
            let expr = generate_background_expr(bg);
            quote! { #expr }
        })
        .unwrap_or_else(
            || quote! { iced::Background::Color(iced::Color::from_rgb(0.5, 0.5, 0.5)) },
        );

    Ok(quote! {
        iced::widget::toggler::Style {
            background: #background_expr,
            background_border_width: 0.0,
            background_border_color: iced::Color::TRANSPARENT,
            foreground: iced::Background::Color(iced::Color::WHITE),
            foreground_border_width: 0.0,
            foreground_border_color: iced::Color::TRANSPARENT,
        }
    })
}

/// Generate slider style struct from StyleProperties
pub(super) fn generate_slider_style_struct(
    props: &StyleProperties,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let border_expr = props
        .border
        .as_ref()
        .map(generate_border_expr)
        .unwrap_or_else(|| quote! { iced::Border::default() });

    Ok(quote! {
        iced::widget::slider::Style {
            rail: iced::widget::slider::Rail {
                colors: (
                    iced::Color::from_rgb(0.6, 0.6, 0.6),
                    iced::Color::from_rgb(0.2, 0.6, 1.0),
                ),
                width: 4.0,
                border: #border_expr,
            },
            handle: iced::widget::slider::Handle {
                shape: iced::widget::slider::HandleShape::Circle { radius: 8.0 },
                color: iced::Color::WHITE,
                border_width: 1.0,
                border_color: iced::Color::from_rgb(0.6, 0.6, 0.6),
            },
        }
    })
}
