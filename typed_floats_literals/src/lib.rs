//! Compile-time checked typed-float literals.
//!
//! [`tf!`] creates a value of a `typed_floats` constrained type from a floating
//! point literal. The constraint is checked during constant evaluation, so an
//! invalid value is a compile-time error.
//!
//! ```
//! use typed_floats::tf64::StrictlyPositiveFinite;
//! use typed_floats_literals::tf;
//!
//! const VALUE: StrictlyPositiveFinite = tf!(2.0f64 as StrictlyPositiveFinite);
//! assert_eq!(VALUE.get(), 2.0);
//! ```
//!
//! The value must be a floating point literal, optionally preceded by a minus
//! sign. For example:
//!
//! ```
//! use typed_floats::tf64::{PositiveFinite, StrictlyNegativeFinite};
//! use typed_floats_literals::tf;
//!
//! const ZERO: PositiveFinite = tf!(0.0f64 as PositiveFinite);
//! const NEGATIVE: StrictlyNegativeFinite =
//!     tf!(-2.0f64 as StrictlyNegativeFinite);
//!
//! # let _ = (ZERO, NEGATIVE);
//! ```
//!
//! An invalid literal is rejected while compiling:
//!
//! ```compile_fail
//! use typed_floats::tf64::StrictlyPositiveFinite;
//! use typed_floats_literals::tf;
//!
//! const INVALID: StrictlyPositiveFinite =
//!     tf!(0.0f64 as StrictlyPositiveFinite);
//! ```

#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{Error, Expr, ExprCast, ExprLit, ExprUnary, Lit, UnOp};

/// Creates a `typed_floats` value from a floating point literal.
///
/// The syntax is:
///
/// ```text
/// tf!(<float-literal> as <type>)
/// ```
///
/// The constructor of `<type>` is evaluated in a const block. If the value does
/// not satisfy the type's constraint, compilation fails.
///
/// ```
/// use typed_floats::tf64::StrictlyPositiveFinite;
/// use typed_floats_literals::tf;
///
/// const VALUE: StrictlyPositiveFinite = tf!(2.0f64 as StrictlyPositiveFinite);
/// assert_eq!(VALUE.get(), 2.0);
/// ```
#[proc_macro]
pub fn tf(input: TokenStream) -> TokenStream {
    match expand(input.into()) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

fn expand(input: proc_macro2::TokenStream) -> syn::Result<proc_macro2::TokenStream> {
    let ExprCast {
        expr,
        as_token: _,
        ty,
        ..
    } = syn::parse2::<ExprCast>(input)?;
    let value = match *expr {
        Expr::Lit(ExprLit {
            lit: Lit::Float(lit),
            ..
        }) => quote!(#lit),
        Expr::Unary(ExprUnary {
            op: UnOp::Neg(_),
            expr,
            ..
        }) => match *expr {
            Expr::Lit(ExprLit {
                lit: Lit::Float(lit),
                ..
            }) => quote!(-#lit),
            _ => {
                return Err(Error::new(
                    Span::call_site(),
                    "expected a floating point literal after `-`",
                ));
            }
        },
        _ => {
            return Err(Error::new(
                Span::call_site(),
                "expected a floating point literal before `as`",
            ));
        }
    };

    Ok(quote! {
        const {
            match <#ty>::new(#value) {
                Ok(value) => value,
                Err(_) => panic!(concat!(
                    "invalid typed float literal `",
                    stringify!(#value),
                    "` for `",
                    stringify!(#ty),
                    "`",
                )),
            }
        }
    })
}
