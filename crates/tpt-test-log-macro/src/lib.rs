//! `#[tpt_test]` attribute macro: capture `tracing` output in a buffer and only print it if
//! the wrapped test panics or returns `Err`.
//!
//! # Required dependencies
//!
//! Your crate must have these as dev-dependencies:
//!
//! ```toml
//! [dev-dependencies]
//! tpt-test-log-macro = "0.1.0"
//! tracing = "0.1"
//! tracing-subscriber = { version = "0.3", features = ["registry"] }
//! ```
//!
//! # Examples
//!
//! ```ignore
//! use tpt_test_log_macro::tpt_test;
//!
//! #[tpt_test]
//! fn my_test() {
//!     tracing::info!("this only appears on failure");
//!     assert_eq!(1 + 1, 2);
//! }
//!
//! #[tpt_test]
//! async fn my_async_test() {
//!     tracing::info!("captured async logs");
//!     assert_eq!(2 + 2, 4);
//! }
//! ```

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};

/// Attribute macro that wraps a test function to capture tracing output.
///
/// For sync tests, wraps the body in `catch_unwind` and dumps logs on panic.
/// For async tests, installs the subscriber and runs normally (tokio handles panics).
#[proc_macro_attribute]
pub fn tpt_test(_attrs: TokenStream, item: TokenStream) -> TokenStream {
    let input_fn = parse_macro_input!(item as ItemFn);

    let fn_name = &input_fn.sig.ident;
    let fn_vis = &input_fn.vis;
    let fn_sig = &input_fn.sig;
    let fn_block = &input_fn.block;
    let fn_attrs = &input_fn.attrs;
    let is_async = input_fn.sig.asyncness.is_some();

    let test_attr = if is_async {
        quote! { #[::tokio::test] }
    } else {
        quote! { #[test] }
    };

    let subscriber_setup = quote! {
        use ::tracing_subscriber::layer::SubscriberExt;
        use ::tracing_subscriber::util::SubscriberInitExt;
        use ::std::fmt::Write as _;

        thread_local! {
            static BUFFER: ::std::cell::RefCell<String> = ::std::cell::RefCell::new(String::new());
        }

        struct BufLayer;
        impl<S: ::tracing::Subscriber> ::tracing_subscriber::layer::Layer<S> for BufLayer {
            fn on_event(
                &self,
                event: &::tracing::Event<'_>,
                _ctx: ::tracing_subscriber::layer::Context<'_, S>,
            ) {
                struct MsgVisitor<'a>(&'a mut String);
                impl ::tracing::field::Visit for MsgVisitor<'_> {
                    fn record_debug(&mut self, field: &::tracing::field::Field, val: &dyn ::std::fmt::Debug) {
                        if field.name() == "message" {
                            let _ = ::std::write!(self.0, "{:?}", val);
                        }
                    }
                    fn record_str(&mut self, field: &::tracing::field::Field, val: &str) {
                        if field.name() == "message" {
                            let _ = ::std::write!(self.0, "{}", val);
                        }
                    }
                }
                let mut msg = String::new();
                event.record(&mut MsgVisitor(&mut msg));
                let _ = BUFFER.with(|buf| {
                    let mut b = buf.borrow_mut();
                    let _ = ::std::write!(b, "[{}] {}\n", event.metadata().level(), msg);
                });
            }
        }

        use ::std::sync::Once;
        static INIT: Once = Once::new();
        INIT.call_once(|| {
            let _ = ::tracing_subscriber::registry()
                .with(BufLayer)
                .try_init();
        });
    };

    let expanded = if is_async {
        quote! {
            #(#fn_attrs)*
            #test_attr
            #fn_vis #fn_sig {
                #subscriber_setup

                let handle = ::tokio::task::spawn(async #fn_block);
                let result = handle.await;

                if result.is_err() {
                    BUFFER.with(|buf| {
                        let b = buf.borrow();
                        if !b.is_empty() {
                            eprintln!("--- captured logs for {} ---", stringify!(#fn_name));
                            eprint!("{}", *b);
                            eprintln!("--- end captured logs ---");
                        }
                    });
                    BUFFER.with(|buf| buf.borrow_mut().clear());
                }
                result.expect(stringify!(#fn_name));
            }
        }
    } else {
        quote! {
            #(#fn_attrs)*
            #test_attr
            #fn_vis #fn_sig {
                #subscriber_setup

                let result = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| #fn_block));

                if result.is_err() {
                    BUFFER.with(|buf| {
                        let b = buf.borrow();
                        if !b.is_empty() {
                            eprintln!("--- captured logs for {} ---", stringify!(#fn_name));
                            eprint!("{}", *b);
                            eprintln!("--- end captured logs ---");
                        }
                    });
                    BUFFER.with(|buf| buf.borrow_mut().clear());
                }
                result.expect(stringify!(#fn_name));
            }
        }
    };

    TokenStream::from(expanded)
}
