//! Multi-view application code generation.
//!
//! Generates a complete static application from several `.dampen` views:
//! one module per view (model + per-view `Message` enum + `update_model` /
//! `view_model` taking the shared context), a root `CurrentView` enum,
//! `App` struct with `init`/`update`/`view`/`theme`/`subscription`, shared
//! state wiring and built-in `goto_<view>` / `switch_to_<view>` navigation.
//!
//! Build scripts call [`generate_multi_view_application`] when the project
//! has more than one view or a `src/shared.rs`.

use crate::codegen::inventory::MultiViewHandler;
use crate::codegen::{CodegenError, CodegenOutput};
use crate::ir::DampenDocument;
use crate::ir::node::WidgetNode;
use crate::ir::theme::ThemeDocument;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::HashMap;

/// One view passed to the multi-view generator.
pub struct MultiViewView<'a> {
    /// View name (file stem, snake_case), e.g. `window`.
    pub name: &'a str,
    /// Parsed `.dampen` document for this view.
    pub document: &'a DampenDocument,
    /// Handlers declared in this view's module (`inventory_handlers!`).
    pub handlers: &'a [MultiViewHandler],
}

fn to_upper_camel_case(s: &str) -> String {
    let mut result = String::new();
    let mut capitalize_next = true;
    for c in s.chars() {
        if c == '_' || c == '-' {
            capitalize_next = true;
        } else if capitalize_next {
            result.push(c.to_ascii_uppercase());
            capitalize_next = false;
        } else {
            result.push(c);
        }
    }
    result
}

fn collect_event_handler_names(node: &WidgetNode, out: &mut Vec<String>) {
    for event in &node.events {
        if !out.contains(&event.handler) {
            out.push(event.handler.clone());
        }
    }
    for child in &node.children {
        collect_event_handler_names(child, out);
    }
}

/// Returns the target view name when `handler_name` is a built-in
/// navigation handler (`goto_<view>` / `switch_to_<view>`).
fn nav_target<'a>(handler_name: &str, view_names: &[&'a str]) -> Option<&'a str> {
    for prefix in ["goto_", "switch_to_"] {
        if let Some(suffix) = handler_name.strip_prefix(prefix)
            && let Some(target) = view_names.iter().find(|v| **v == suffix)
        {
            return Some(target);
        }
    }
    None
}

fn shared_param(shared_type: Option<&str>) -> TokenStream {
    match shared_type {
        Some(ty) => {
            let ty_ident = format_ident!("{}", ty);
            quote! { shared: &::dampen::SharedContext<crate::shared::#ty_ident> }
        }
        None => quote! {},
    }
}

struct ViewCode {
    module_ident: syn::Ident,
    root_variant: syn::Ident,
    field_ident: syn::Ident,
    module_code: TokenStream,
    nav_arms: Vec<TokenStream>,
    has_set_theme: bool,
}

fn generate_view_code(
    view: &MultiViewView<'_>,
    view_names: &[&str],
    shared_type: Option<&str>,
    style_fn_idents: &[syn::Ident],
) -> Result<ViewCode, CodegenError> {
    let view_name = view.name;
    let module_ident = format_ident!("{}", view_name);
    let root_variant = syn::Ident::new(
        &to_upper_camel_case(view_name),
        proc_macro2::Span::call_site(),
    );
    let field_ident = format_ident!("{}", view_name);

    // --- Per-view Message enum variants -------------------------------
    let mut variants: Vec<(syn::Ident, Option<syn::Type>)> = Vec::new();
    let mut seen: Vec<String> = Vec::new();

    let mut add_variant = |ident: syn::Ident, ty: Option<syn::Type>| {
        let key = ident.to_string();
        if !seen.contains(&key) {
            seen.push(key);
            variants.push((ident, ty));
        }
    };

    for handler in view.handlers {
        if handler.name == "set_theme" {
            // Built-in theme action, intercepted at the app level.
            continue;
        }
        let variant_ident = syn::Ident::new(
            &to_upper_camel_case(&handler.name),
            proc_macro2::Span::call_site(),
        );
        let ty = match &handler.value_type {
            Some(type_str) => {
                let parsed: syn::Type = syn::parse_str(type_str).map_err(|e| {
                    CodegenError::InvalidWidget(format!(
                        "handler '{}' in view '{}': unsupported value type '{}': {}",
                        handler.name, view_name, type_str, e
                    ))
                })?;
                Some(parsed)
            }
            None => None,
        };
        add_variant(variant_ident, ty);
    }

    let mut event_names: Vec<String> = Vec::new();
    collect_event_handler_names(&view.document.root, &mut event_names);

    let mut nav_entries: Vec<(syn::Ident, String)> = Vec::new();
    let mut has_set_theme = false;

    for event_name in &event_names {
        if event_name == "set_theme" {
            has_set_theme = true;
            add_variant(
                syn::Ident::new("SetTheme", proc_macro2::Span::call_site()),
                Some(syn::parse_str::<syn::Type>("String").map_err(|e| {
                    CodegenError::InvalidWidget(format!("cannot parse String type: {e}"))
                })?),
            );
            continue;
        }
        if let Some(target) = nav_target(event_name, view_names) {
            let variant_ident = syn::Ident::new(
                &to_upper_camel_case(event_name),
                proc_macro2::Span::call_site(),
            );
            add_variant(variant_ident.clone(), None);
            if !nav_entries.iter().any(|(id, _)| *id == variant_ident) {
                nav_entries.push((variant_ident, target.to_string()));
            }
            continue;
        }
        if view.handlers.iter().any(|h| &h.name == event_name) {
            continue;
        }
        return Err(CodegenError::InvalidWidget(format!(
            "Unknown handler '{}' referenced in view '{}'\n\
             help: register it with #[ui_handler] and list it in inventory_handlers! in src/ui/{}.rs \
             (navigation goto_<view>/switch_to_<view> is built in for known views)",
            event_name, view_name, view_name
        )));
    }

    let variant_tokens: Vec<TokenStream> = variants
        .iter()
        .map(|(ident, ty)| match ty {
            Some(ty) => quote! { #ident(#ty) },
            None => quote! { #ident },
        })
        .collect();

    // --- Per-view update arms ------------------------------------------
    let mut update_arms: Vec<TokenStream> = Vec::new();
    for handler in view.handlers {
        if handler.name == "set_theme" {
            continue;
        }
        if handler.has_shared && shared_type.is_none() {
            return Err(CodegenError::InvalidWidget(format!(
                "handler '{}' in view '{}' takes SharedContext but src/shared.rs was not found",
                handler.name, view_name
            )));
        }
        let variant_ident = syn::Ident::new(
            &to_upper_camel_case(&handler.name),
            proc_macro2::Span::call_site(),
        );
        let handler_ident = format_ident!("{}", handler.name);

        let (pattern, call_args) = match &handler.value_type {
            Some(_) => {
                let value_arg = if handler.value_takes_ref {
                    quote!(value.as_str())
                } else {
                    quote!(value)
                };
                let mut args = vec![quote!(model), value_arg];
                if handler.has_shared {
                    args.push(quote!(shared));
                }
                (quote! { Message::#variant_ident(value) }, Some(args))
            }
            None => {
                let mut args = vec![quote!(model)];
                if handler.has_shared {
                    args.push(quote!(shared));
                }
                (quote! { Message::#variant_ident }, Some(args))
            }
        };
        let args = call_args.unwrap_or_default();
        let call = quote! { #handler_ident(#(#args),*) };
        let arm = if handler.returns_task {
            quote! {
                #pattern => #call,
            }
        } else {
            quote! {
                #pattern => {
                    #call;
                    iced::Task::none()
                }
            }
        };
        update_arms.push(arm);
    }

    // --- Per-view view function ----------------------------------------
    let view_fn = crate::codegen::view::generate_view(view.document, "Model", "Message")?;
    let sp = shared_param(shared_type);
    let shared_prologue = if shared_type.is_some() {
        quote! { let shared = shared.read(); }
    } else {
        quote! {}
    };
    let style_imports: Vec<TokenStream> = style_fn_idents
        .iter()
        .map(|style_fn| quote! { use crate::#style_fn; })
        .collect();

    let module_code = if shared_type.is_some() {
        quote! {
            pub mod #module_ident {
                #![allow(unused_imports, dead_code, unused_variables)]

                use iced::{Element, Task};
                pub use crate::ui::#module_ident::*;
                #(#style_imports)*

                #[derive(Debug, Clone)]
                pub enum Message {
                    #(#variant_tokens),*
                }

                pub fn update_model(model: &mut Model, message: Message, #sp) -> Task<Message> {
                    match message {
                        #(#update_arms)*
                        _ => iced::Task::none(),
                    }
                }

                pub fn view_model<'a>(model: &'a Model, #sp) -> Element<'a, Message> {
                    #shared_prologue
                    #view_fn
                }
            }
        }
    } else {
        quote! {
            pub mod #module_ident {
                #![allow(unused_imports, dead_code, unused_variables)]

                use iced::{Element, Task};
                pub use crate::ui::#module_ident::*;
                #(#style_imports)*

                #[derive(Debug, Clone)]
                pub enum Message {
                    #(#variant_tokens),*
                }

                pub fn update_model(model: &mut Model, message: Message) -> Task<Message> {
                    match message {
                        #(#update_arms)*
                        _ => iced::Task::none(),
                    }
                }

                pub fn view_model<'a>(model: &'a Model) -> Element<'a, Message> {
                    #view_fn
                }
            }
        }
    };

    // --- Root navigation / set_theme arms for this view ----------------
    let nav_arms: Vec<TokenStream> = nav_entries
        .iter()
        .map(|(variant_ident, target)| {
            let target_variant =
                syn::Ident::new(&to_upper_camel_case(target), proc_macro2::Span::call_site());
            quote! {
                #module_ident::Message::#variant_ident => {
                    self.current_view = CurrentView::#target_variant;
                    iced::Task::none()
                }
            }
        })
        .collect();

    Ok(ViewCode {
        module_ident,
        root_variant,
        field_ident,
        module_code,
        nav_arms,
        has_set_theme,
    })
}

/// Generate a complete multi-view application (static code for `main.rs`).
///
/// * `views` - discovered views (name, parsed document, handler inventory)
/// * `shared_type` - struct name deriving `UiModel` in `src/shared.rs`, if any
/// * `theme_document` - optional global theme document
/// * `default_view` - startup view name (defaults to the first view)
pub fn generate_multi_view_application(
    views: &[MultiViewView<'_>],
    shared_type: Option<&str>,
    theme_document: Option<&ThemeDocument>,
    default_view: Option<&str>,
) -> Result<CodegenOutput, CodegenError> {
    if views.is_empty() {
        return Err(CodegenError::InvalidWidget(
            "multi-view code generation requires at least one view".to_string(),
        ));
    }

    let view_names: Vec<&str> = views.iter().map(|v| v.name).collect();
    let generate_theme = theme_document.is_some();

    // Merge style classes from every view: style functions (`style_<name>`)
    // are generated alongside the theme code at the root.
    let mut style_classes = HashMap::new();
    for view in views {
        for (class_name, class) in &view.document.style_classes {
            style_classes.insert(class_name.clone(), class.clone());
        }
    }

    // Theme code is generated once at the root.
    let theme_code: TokenStream = if let Some(theme_doc) = theme_document {
        match crate::codegen::theme::generate_theme_code(theme_doc, &style_classes, "app") {
            Ok(generated) => syn::parse_str::<TokenStream>(&generated.code).unwrap_or_default(),
            Err(e) => return Err(CodegenError::ThemeError(e)),
        }
    } else {
        TokenStream::new()
    };

    let sub_config = crate::codegen::subscription::SubscriptionConfig::from_theme_document(
        theme_document,
        "Message",
    );

    let mut style_class_names: Vec<&String> = style_classes.keys().collect();
    style_class_names.sort();
    let style_fn_idents: Vec<syn::Ident> = style_class_names
        .iter()
        .map(|class_name| format_ident!("style_{}", class_name.replace(['-', ':'], "_")))
        .collect();

    let mut view_codes = Vec::new();
    for view in views {
        view_codes.push(generate_view_code(
            view,
            &view_names,
            shared_type,
            &style_fn_idents,
        )?);
    }

    let default_view_name = default_view
        .filter(|name| view_names.contains(name))
        .unwrap_or(view_names[0]);
    let default_variant = syn::Ident::new(
        &to_upper_camel_case(default_view_name),
        proc_macro2::Span::call_site(),
    );

    // CurrentView enum
    let current_view_variants: Vec<TokenStream> = view_codes
        .iter()
        .map(|v| {
            let variant = &v.root_variant;
            quote! { #variant }
        })
        .collect();

    // Root Message enum
    let mut root_variants: Vec<TokenStream> = view_codes
        .iter()
        .map(|v| {
            let variant = &v.root_variant;
            let module = &v.module_ident;
            quote! { #variant(#module::Message) }
        })
        .collect();
    if sub_config.system_theme {
        let ident = syn::Ident::new(
            sub_config
                .system_theme_variant
                .as_deref()
                .unwrap_or("SystemThemeChanged"),
            proc_macro2::Span::call_site(),
        );
        root_variants.push(quote! { #ident(String) });
    }

    // App struct fields
    let mut app_fields: Vec<TokenStream> = view_codes
        .iter()
        .map(|v| {
            let field = &v.field_ident;
            let module = &v.module_ident;
            quote! { pub #field: #module::Model }
        })
        .collect();
    let shared_ty_ident = shared_type.map(|t| format_ident!("{}", t));
    if let Some(ty_ident) = &shared_ty_ident {
        app_fields.push(quote! {
            pub shared: ::dampen::SharedContext<crate::shared::#ty_ident>
        });
    }
    app_fields.push(quote! { pub current_view: CurrentView });

    // App::init
    let mut init_fields: Vec<TokenStream> = view_codes
        .iter()
        .map(|v| {
            let field = &v.field_ident;
            let module = &v.module_ident;
            quote! { #field: #module::Model::default() }
        })
        .collect();
    if let Some(ty_ident) = &shared_ty_ident {
        init_fields.push(quote! {
            shared: ::dampen::SharedContext::new(crate::shared::#ty_ident::default())
        });
    }
    init_fields.push(quote! { current_view: CurrentView::#default_variant });

    let shared_arg = if shared_type.is_some() {
        quote!(, &self.shared)
    } else {
        quote!()
    };

    // App::update arms
    let mut update_arms: Vec<TokenStream> = Vec::new();
    for vc in &view_codes {
        let root_variant = &vc.root_variant;
        let module = &vc.module_ident;
        let field = &vc.field_ident;
        let nav_arms = &vc.nav_arms;
        let set_theme_arm: TokenStream = if vc.has_set_theme {
            if generate_theme {
                quote! {
                    #module::Message::SetTheme(name) => {
                        app_set_current_theme(&name);
                        iced::Task::none()
                    }
                }
            } else {
                quote! {
                    #module::Message::SetTheme(_name) => iced::Task::none(),
                }
            }
        } else {
            quote! {}
        };
        update_arms.push(quote! {
            Message::#root_variant(message) => match message {
                #(#nav_arms)*
                #set_theme_arm
                other => #module::update_model(&mut self.#field, other #shared_arg).map(Message::#root_variant),
            },
        });
    }
    if sub_config.system_theme {
        let ident = syn::Ident::new(
            sub_config
                .system_theme_variant
                .as_deref()
                .unwrap_or("SystemThemeChanged"),
            proc_macro2::Span::call_site(),
        );
        if generate_theme {
            update_arms.push(quote! {
                Message::#ident(theme_name) => {
                    app_set_current_theme(&theme_name);
                    iced::Task::none()
                }
            });
        } else {
            update_arms.push(quote! {
                Message::#ident(_theme_name) => iced::Task::none()
            });
        }
    }

    // App::view arms
    let view_arms: Vec<TokenStream> = view_codes
        .iter()
        .map(|vc| {
            let variant = &vc.root_variant;
            let module = &vc.module_ident;
            let field = &vc.field_ident;
            quote! {
                CurrentView::#variant => #module::view_model(&self.#field #shared_arg)
                    .map(Message::#variant)
            }
        })
        .collect();

    // App::theme + subscription
    let theme_method = if generate_theme {
        quote! {
            pub fn theme(&self) -> iced::Theme {
                app_theme()
            }
        }
    } else {
        quote! {
            pub fn theme(&self) -> iced::Theme {
                iced::Theme::Dark
            }
        }
    };

    let subscription_method = if sub_config.system_theme && generate_theme {
        let ident = syn::Ident::new(
            sub_config
                .system_theme_variant
                .as_deref()
                .unwrap_or("SystemThemeChanged"),
            proc_macro2::Span::call_site(),
        );
        quote! {
            pub fn subscription(&self) -> iced::Subscription<Message> {
                if app_follows_system() {
                    ::dampen::watch_system_theme().map(Message::#ident)
                } else {
                    iced::Subscription::none()
                }
            }
        }
    } else {
        quote! {
            pub fn subscription(&self) -> iced::Subscription<Message> {
                iced::Subscription::none()
            }
        }
    };

    let module_codes: Vec<TokenStream> =
        view_codes.iter().map(|vc| vc.module_code.clone()).collect();

    let theme_imports = if generate_theme {
        quote! {
            use iced::Theme;
            use std::collections::HashMap;
        }
    } else {
        quote! {}
    };

    let combined = quote! {
        use iced::{Element, Task};
        #theme_imports

        #theme_code

        #(#module_codes)*

        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum CurrentView {
            #(#current_view_variants),*
        }

        #[derive(Debug, Clone)]
        pub enum Message {
            #(#root_variants),*
        }

        pub struct App {
            #(#app_fields),*
        }

        impl App {
            pub fn init() -> (Self, Task<Message>) {
                (
                    Self {
                        #(#init_fields),*
                    },
                    Task::none(),
                )
            }

            pub fn update(&mut self, message: Message) -> Task<Message> {
                match message {
                    #(#update_arms)*
                }
            }

            pub fn view(&self) -> Element<'_, Message> {
                match self.current_view {
                    #(#view_arms),*
                }
            }

            #theme_method

            #subscription_method
        }
    };

    Ok(CodegenOutput {
        code: combined.to_string(),
        warnings: Vec::new(),
    })
}
