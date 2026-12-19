//! Menu and context-menu generators.

use super::*;

/// Generate Menu widget (MenuBar)
pub(super) fn generate_menu(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let items = generate_menu_items(&node.children, model_ident, message_ident, style_classes)?;
    // TODO: Handle layout attributes via container wrapper if needed
    Ok(quote! {
        iced_aw::menu::MenuBar::new(#items).into()
    })
}

/// Generate items for Menu/MenuBar
pub(super) fn generate_menu_items(
    children: &[crate::WidgetNode],
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let mut item_exprs = Vec::new();

    for child in children {
        match child.kind {
            WidgetKind::MenuItem => {
                item_exprs.push(generate_menu_item_struct(
                    child,
                    model_ident,
                    message_ident,
                    style_classes,
                )?);
            }
            WidgetKind::MenuSeparator => {
                item_exprs.push(generate_menu_separator_struct(child)?);
            }
            _ => {}
        }
    }

    Ok(quote! {
        vec![#(#item_exprs),*]
    })
}

/// Generate Item struct for MenuItem
pub(super) fn generate_menu_item_struct(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let label_attr = node.attributes.get("label").ok_or_else(|| {
        crate::codegen::CodegenError::InvalidWidget("MenuItem requires label attribute".to_string())
    })?;

    let label_expr = generate_attribute_value(label_attr, model_ident);

    // Content is a button
    let mut btn = quote! {
        iced::widget::button(iced::widget::text(#label_expr))
            .width(iced::Length::Shrink) // Use Shrink to avoid layout collapse in MenuBar
            .style(iced::widget::button::text)
    };

    if let Some(event) = node
        .events
        .iter()
        .find(|e| e.event == crate::EventKind::Click)
    {
        let variant_name = to_upper_camel_case(&event.handler);
        let variant_ident = syn::Ident::new(&variant_name, proc_macro2::Span::call_site());

        let msg = if let Some(param) = &event.param {
            let param_expr = crate::codegen::bindings::generate_expr(&param.expr);
            quote! { #message_ident::#variant_ident(#param_expr) }
        } else {
            quote! { #message_ident::#variant_ident }
        };

        btn = quote! { #btn.on_press(#msg) };
    }

    let content = quote! { #btn };

    // Check for submenu
    if let Some(submenu) = node.children.iter().find(|c| c.kind == WidgetKind::Menu) {
        let items =
            generate_menu_items(&submenu.children, model_ident, message_ident, style_classes)?;
        Ok(quote! {
            iced_aw::menu::Item::with_menu(#content, iced_aw::menu::Menu::new(#items))
        })
    } else {
        Ok(quote! {
            iced_aw::menu::Item::new(#content)
        })
    }
}

pub(super) fn generate_menu_separator_struct(
    _node: &crate::WidgetNode,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    Ok(quote! {
        iced_aw::menu::Item::new(iced::widget::rule::horizontal(1))
    })
}

pub(super) fn generate_context_menu(
    node: &crate::WidgetNode,
    model_ident: &syn::Ident,
    message_ident: &syn::Ident,
    style_classes: &HashMap<String, StyleClass>,
    local_vars: &std::collections::HashSet<String>,
) -> Result<TokenStream, crate::codegen::CodegenError> {
    let underlay = node
        .children
        .first()
        .ok_or(crate::codegen::CodegenError::InvalidWidget(
            "ContextMenu requires underlay".into(),
        ))?;
    let underlay_expr = generate_widget_with_locals(
        underlay,
        model_ident,
        message_ident,
        style_classes,
        local_vars,
    )?;

    let menu_node = node
        .children
        .get(1)
        .ok_or(crate::codegen::CodegenError::InvalidWidget(
            "ContextMenu requires menu".into(),
        ))?;

    if menu_node.kind != WidgetKind::Menu {
        return Err(crate::codegen::CodegenError::InvalidWidget(
            "Second child of ContextMenu must be <menu>".into(),
        ));
    }

    // Generate menu content (column of buttons)
    let mut buttons = Vec::new();
    for child in &menu_node.children {
        match child.kind {
            WidgetKind::MenuItem => {
                let label = child.attributes.get("label").ok_or(
                    crate::codegen::CodegenError::InvalidWidget("MenuItem requires label".into()),
                )?;
                let label_expr =
                    generate_attribute_value_with_locals(label, model_ident, local_vars);

                let mut btn = quote! {
                    iced::widget::button(iced::widget::text(#label_expr))
                        .width(iced::Length::Fill)
                        .style(iced::widget::button::text)
                };

                if let Some(event) = child
                    .events
                    .iter()
                    .find(|e| e.event == crate::EventKind::Click)
                {
                    let variant_name = to_upper_camel_case(&event.handler);
                    let variant_ident =
                        syn::Ident::new(&variant_name, proc_macro2::Span::call_site());

                    let msg = if let Some(param) = &event.param {
                        let param_expr = crate::codegen::bindings::generate_expr(&param.expr);
                        quote! { #message_ident::#variant_ident(#param_expr) }
                    } else {
                        quote! { #message_ident::#variant_ident }
                    };
                    btn = quote! { #btn.on_press(#msg) };
                }

                buttons.push(quote! { #btn.into() });
            }
            WidgetKind::MenuSeparator => {
                buttons.push(quote! { iced::widget::rule::horizontal(1).into() });
            }
            _ => {}
        }
    }

    let overlay_content = quote! {
        iced::widget::container(
            iced::widget::column(vec![#(#buttons),*])
                .spacing(2)
        )
        .padding(5)
        .style(iced::widget::container::bordered_box)
        .into()
    };

    Ok(quote! {
        iced_aw::ContextMenu::new(
            #underlay_expr,
            move || #overlay_content
        )
        .into()
    })
}
