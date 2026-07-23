//! `#[derive(Snapshot)]`: human-readable, diffable text snapshots for structs/enums.
//!
//! Supports field attributes:
//! - `#[snapshot(skip)]` — exclude field from snapshot output
//! - `#[snapshot(redact)]` — replace field value with `[REDACTED]`
//!
//! # Examples
//!
//! ```ignore
//! use tpt_snapshot_derive::Snapshot;
//!
//! #[derive(Snapshot)]
//! struct User {
//!     id: u64,
//!     name: String,
//!     #[snapshot(redact)]
//!     email: String,
//!     #[snapshot(skip)]
//!     created_at: String,
//! }
//!
//! let user = User {
//!     id: 42,
//!     name: "Alice".into(),
//!     email: "alice@example.com".into(),
//!     created_at: "2025-01-01".into(),
//! };
//!
//! let snapshot = user.to_snapshot_string();
//! // Contains: id: 42, name: "Alice", email: [REDACTED]
//! // Does NOT contain: created_at
//! ```

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

/// Derive macro that generates `to_snapshot_string()` for creating human-readable
/// text snapshots of structs and enums.
///
/// # Field Attributes
///
/// - `#[snapshot(skip)]` — the field is excluded from the snapshot
/// - `#[snapshot(redact)]` — the field value is replaced with `[REDACTED]`
#[proc_macro_derive(Snapshot, attributes(snapshot))]
pub fn derive_snapshot(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let name_str = name.to_string();
    let generics = &input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let impl_body = match &input.data {
        Data::Struct(data_struct) => match &data_struct.fields {
            Fields::Named(fields) => {
                let field_entries: Vec<_> = fields
                    .named
                    .iter()
                    .filter_map(|f| {
                        let field_name = f.ident.as_ref()?;
                        let field_name_str = field_name.to_string();

                        if has_skip(f) {
                            return None;
                        }

                        let value_expr = if has_redact(f) {
                            quote! { "[REDACTED]".to_string() }
                        } else {
                            quote! { format!("{:?}", self.#field_name) }
                        };

                        Some(quote! {
                            lines.push(format!("  {}: {}", #field_name_str, #value_expr));
                        })
                    })
                    .collect();

                quote! {
                    let mut lines = vec![format!("{} {{", #name_str)];
                    #(#field_entries)*
                    lines.push("}".to_string());
                    lines.join("\n")
                }
            }
            Fields::Unnamed(fields) => {
                let field_count = fields.unnamed.len();
                let indices: Vec<proc_macro2::Literal> = (0..field_count)
                    .map(proc_macro2::Literal::usize_unsuffixed)
                    .collect();
                quote! {
                    let mut lines = vec![format!("{} (", #name_str)];
                    #(lines.push(format!("  {}: {:?}", #indices, self.#indices));)*
                    lines.push(")".to_string());
                    lines.join("\n")
                }
            }
            Fields::Unit => quote! {
                #name_str.to_string()
            },
        },
        Data::Enum(data_enum) => {
            let variants: Vec<_> = data_enum
                .variants
                .iter()
                .map(|v| {
                    let variant_name = &v.ident;
                    let variant_name_str = variant_name.to_string();

                    match &v.fields {
                        Fields::Named(fields) => {
                            let field_names: Vec<_> = fields
                                .named
                                .iter()
                                .filter_map(|f| f.ident.as_ref())
                                .collect();

                            let entries: Vec<_> = field_names
                                .iter()
                                .filter_map(|f| {
                                    let f_name_str = f.to_string();
                                    if has_named_skip(&v.fields, f) {
                                        return None;
                                    }
                                    let val = if has_named_redact(&v.fields, f) {
                                        quote! { "[REDACTED]".to_string() }
                                    } else {
                                        quote! { format!("{:?}", #f) }
                                    };
                                    Some(quote! {
                                        lines.push(format!("    {}: {}", #f_name_str, #val));
                                    })
                                })
                                .collect();

                            quote! {
                                Self::#variant_name { #(#field_names),* } => {
                                    lines.push(format!("  {} {{", #variant_name_str));
                                    #(#entries)*
                                    lines.push("  }".to_string());
                                }
                            }
                        }
                        Fields::Unnamed(fields) => {
                            let field_count = fields.unnamed.len();
                            let bindings: Vec<_> = (0..field_count)
                                .map(|i| quote::format_ident!("v{}", i))
                                .collect();
                            let field_strs: Vec<_> =
                                (0..field_count).map(|i| i.to_string()).collect();

                            quote! {
                                Self::#variant_name(#(#bindings),*) => {
                                    lines.push(format!("  {} (", #variant_name_str));
                                    #(
                                        lines.push(format!("    {}: {:?}", #field_strs, #bindings));
                                    )*
                                    lines.push("  )".to_string());
                                }
                            }
                        }
                        Fields::Unit => quote! {
                            Self::#variant_name => {
                                lines.push(format!("  {}", #variant_name_str));
                            }
                        },
                    }
                })
                .collect();

            quote! {
                let mut lines = vec![format!("{} {{", #name_str)];
                match self {
                    #(#variants)*
                }
                lines.push("}".to_string());
                lines.join("\n")
            }
        }
        Data::Union(_) => {
            return syn::Error::new_spanned(name, "Snapshot cannot be derived for unions")
                .to_compile_error()
                .into();
        }
    };

    let expanded = quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            /// Generate a human-readable text snapshot of this value.
            pub fn to_snapshot_string(&self) -> String {
                #impl_body
            }
        }
    };

    TokenStream::from(expanded)
}

fn has_skip(field: &syn::Field) -> bool {
    field.attrs.iter().any(|attr| {
        attr.path().is_ident("snapshot")
            && attr
                .parse_nested_meta(|meta| {
                    if meta.path.is_ident("skip") {
                        Ok(())
                    } else {
                        Err(meta.error("expected `skip` or `redact`"))
                    }
                })
                .is_ok()
    })
}

fn has_redact(field: &syn::Field) -> bool {
    field.attrs.iter().any(|attr| {
        attr.path().is_ident("snapshot")
            && attr
                .parse_nested_meta(|meta| {
                    if meta.path.is_ident("redact") {
                        Ok(())
                    } else {
                        Err(meta.error("expected `skip` or `redact`"))
                    }
                })
                .is_ok()
    })
}

fn has_named_skip(fields: &Fields, target: &syn::Ident) -> bool {
    match fields {
        Fields::Named(f) => f
            .named
            .iter()
            .find(|f| f.ident.as_ref() == Some(target))
            .map(has_skip)
            .unwrap_or(false),
        _ => false,
    }
}

fn has_named_redact(fields: &Fields, target: &syn::Ident) -> bool {
    match fields {
        Fields::Named(f) => f
            .named
            .iter()
            .find(|f| f.ident.as_ref() == Some(target))
            .map(has_redact)
            .unwrap_or(false),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    // Note: proc-macro crate tests can only test the proc-macro expansion,
    // not the generated code. Integration tests go in tests/.
}
