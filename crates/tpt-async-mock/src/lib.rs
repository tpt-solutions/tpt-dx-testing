//! Type-safe mocking for `async fn` in traits.
//!
//! Use `#[automock]` on a trait to generate a mock struct. Each method gets an
//! `expect_*` method that accepts a closure to return values.
//!
//! # Examples
//!
//! ```ignore
//! use tpt_async_mock::automock;
//!
//! #[automock]
//! trait MyService {
//!     fn get_user(&self, id: u64) -> String;
//!     fn compute(&self, a: i32, b: i32) -> i32;
//! }
//!
//! let mut mock = MockMyService::new();
//! mock.expect_get_user().returning(|id| format!("user_{}", id));
//!
//! assert_eq!(mock.get_user(42), "user_42");
//! ```
//!
//! # Required dependencies
//!
//! ```toml
//! [dev-dependencies]
//! tpt-async-mock = "0.1.0"
//! ```

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, FnArg, ItemTrait, Pat, PatType, ReturnType, TraitItem};

/// Generate a mock struct from a trait definition.
///
/// For each method `foo`, generates:
/// - A `MockTraitName` field `_foo_fn` storing the closure
/// - `expect_foo()` returning an `ExpectFoo` builder
/// - `ExpectFoo::returning(closure)` to set the return function
///
/// The mock struct is named `Mock<TraitName>`.
#[proc_macro_attribute]
pub fn automock(_attrs: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemTrait);
    let trait_name = &input.ident;
    let mock_name = quote::format_ident!("Mock{}", trait_name);

    let mut struct_fields = Vec::new();
    let mut struct_field_inits = Vec::new();
    let mut builder_structs = Vec::new();
    let mut expect_methods = Vec::new();
    let mut trait_method_impls = Vec::new();

    for item in &input.items {
        if let TraitItem::Fn(method) = item {
            let method_name = &method.sig.ident;
            let method_name_str = method_name.to_string();

            // Check receiver — only &self is supported
            let receiver = method
                .sig
                .inputs
                .iter()
                .find(|arg| matches!(arg, FnArg::Receiver(_)));
            match receiver {
                Some(FnArg::Receiver(recv)) => {
                    if recv.reference.is_none() || recv.mutability.is_some() {
                        return syn::Error::new_spanned(
                            &method.sig,
                            format!(
                                "tpt-async-mock: method `{}` uses a receiver other than `&self`; \
                                 only `&self` methods are supported",
                                method_name
                            ),
                        )
                        .to_compile_error()
                        .into();
                    }
                }
                _ => {
                    return syn::Error::new_spanned(
                        &method.sig,
                        format!(
                            "tpt-async-mock: method `{}` has no receiver; \
                             only `&self` methods are supported",
                            method_name
                        ),
                    )
                    .to_compile_error()
                    .into();
                }
            }

            let expect_name = quote::format_ident!("expect_{}", method_name);
            let fn_field = quote::format_ident!("_{}_fn", method_name);
            let builder_camel = to_camel_case(&method_name_str);
            let builder_name = quote::format_ident!("Expect{}", builder_camel);

            // Extract parameters (skip self)
            let params: Vec<_> = method
                .sig
                .inputs
                .iter()
                .filter(|arg| !matches!(arg, FnArg::Receiver(_)))
                .collect();

            let param_names: Vec<_> = params
                .iter()
                .filter_map(|arg| {
                    if let FnArg::Typed(PatType { pat, .. }) = arg {
                        if let Pat::Ident(ident) = pat.as_ref() {
                            return Some(&ident.ident);
                        }
                    }
                    None
                })
                .collect();

            let param_types: Vec<_> = params
                .iter()
                .filter_map(|arg| {
                    if let FnArg::Typed(PatType { ty, .. }) = arg {
                        Some(ty.as_ref())
                    } else {
                        None
                    }
                })
                .collect();

            let is_async = method.sig.asyncness.is_some();
            let return_type = match &method.sig.output {
                ReturnType::Default => quote! { () },
                ReturnType::Type(_, ty) => quote! { #ty },
            };

            // Function pointer type stored in the mock
            let fn_type = if is_async {
                quote! {
                    Box<dyn Fn(#(#param_types),*) -> std::pin::Pin<Box<dyn std::future::Future<Output = #return_type> + Send>> + Send + Sync>
                }
            } else {
                quote! {
                    Box<dyn Fn(#(#param_types),*) -> #return_type + Send + Sync>
                }
            };

            // Struct field
            struct_fields.push(quote! {
                #fn_field: std::sync::Arc<std::sync::Mutex<Option<#fn_type>>>
            });

            struct_field_inits.push(quote! {
                #fn_field: std::sync::Arc::new(std::sync::Mutex::new(None))
            });

            // Builder struct
            let returning_sig = if is_async {
                quote! {
                    pub fn returning<F>(self, f: F) -> Self
                    where
                        F: Fn(#(#param_types),*) -> std::pin::Pin<Box<dyn std::future::Future<Output = #return_type> + Send>> + Send + Sync + 'static,
                    {
                        *self.shared.lock().unwrap() = Some(Box::new(f));
                        self
                    }
                }
            } else {
                quote! {
                    pub fn returning<F>(self, f: F) -> Self
                    where
                        F: Fn(#(#param_types),*) -> #return_type + Send + Sync + 'static,
                    {
                        *self.shared.lock().unwrap() = Some(Box::new(f));
                        self
                    }
                }
            };

            builder_structs.push(quote! {
                pub struct #builder_name {
                    shared: std::sync::Arc<std::sync::Mutex<Option<#fn_type>>>,
                }

                impl #builder_name {
                    #returning_sig
                }
            });

            // expect_* method
            expect_methods.push(quote! {
                pub fn #expect_name(&self) -> #builder_name {
                    #builder_name {
                        shared: std::sync::Arc::clone(&self.#fn_field),
                    }
                }
            });

            // Trait impl method
            if is_async {
                trait_method_impls.push(quote! {
                    fn #method_name(&self, #(#param_names: #param_types),*) -> std::pin::Pin<Box<dyn std::future::Future<Output = #return_type> + Send>> {
                        let guard = self.#fn_field.lock().unwrap();
                        match guard.as_ref() {
                            Some(f) => f(#(#param_names),*),
                            None => panic!("No expectation set for method `{}`", #method_name_str),
                        }
                    }
                });
            } else {
                trait_method_impls.push(quote! {
                    fn #method_name(&self, #(#param_names: #param_types),*) -> #return_type {
                        let guard = self.#fn_field.lock().unwrap();
                        match guard.as_ref() {
                            Some(f) => f(#(#param_names),*),
                            None => panic!("No expectation set for method `{}`", #method_name_str),
                        }
                    }
                });
            }
        }
    }

    let expanded = quote! {
        #input

        #(#builder_structs)*

        /// Generated mock struct.
        pub struct #mock_name {
            #(#struct_fields,)*
        }

        impl #mock_name {
            /// Create a new mock with no expectations set.
            pub fn new() -> Self {
                Self {
                    #(#struct_field_inits,)*
                }
            }

            #(#expect_methods)*
        }

        impl Default for #mock_name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl #trait_name for #mock_name {
            #(#trait_method_impls)*
        }
    };

    TokenStream::from(expanded)
}

fn to_camel_case(s: &str) -> String {
    let mut result = String::new();
    let mut capitalize_next = true;
    for c in s.chars() {
        if c == '_' {
            capitalize_next = true;
        } else if capitalize_next {
            result.extend(c.to_uppercase());
            capitalize_next = false;
        } else {
            result.push(c);
        }
    }
    result
}
