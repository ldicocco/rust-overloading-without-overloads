// harness: compile-fail E0277 extern=mini_axum
//! The `debug_handler!` macro of `ch18_debug_handler_macro` checks every
//! argument on its own, so the error names the bad one.

use mini_axum::{FromRequest, FromRequestParts, IntoResponse, Method, Path, State};
use std::future::Future;

#[doc(hidden)]
pub fn __assert_parts<T: FromRequestParts<S>, S>() {}
#[doc(hidden)]
pub fn __assert_last<T: FromRequest<S, M>, S, M>() {}
#[doc(hidden)]
pub fn __assert_send<F: Future + Send>(_: F) {}
#[doc(hidden)]
pub fn __assert_into_response<F: Future<Output = R>, R: IntoResponse>(_: F) {}
/// A value of any type, for calling the handler in code that never runs.
#[doc(hidden)]
pub fn __any<T>() -> T {
    unreachable!()
}

/// All arguments but the last must be parts extractors; the last one may be
/// any extractor (`M` is inferred, as in `Handler`).
macro_rules! __check_args {
    ($S:ty;) => {};
    ($S:ty; $last:ty) => {
        __assert_last::<$last, $S, _>();
    };
    ($S:ty; $first:ty, $($rest:ty),+) => {
        __assert_parts::<$first, $S>();
        __check_args!($S; $($rest),+);
    };
}

/// Read `pattern: Type, ...` one token at a time and collect the types. A
/// pattern can contain any tokens, so it cannot be matched as one fragment
/// followed by `:`; this "token muncher" moves tokens into the current pattern
/// until it meets the `:` that introduces the type.
macro_rules! __handler_types {
    // Every argument read: emit the checks.
    ($S:ty; $name:ident; [$($ty:ty),*]; [];) => {
        __check_args!($S; $($ty),*);
        __assert_send($name($(__any::<$ty>()),*));
        __assert_into_response($name($(__any::<$ty>()),*));
    };
    // The `:` after a pattern, then the type and a comma.
    ($S:ty; $name:ident; [$($ty:ty),*]; [$($pat:tt)*]; : $next:ty, $($rest:tt)*) => {
        __handler_types!($S; $name; [$($ty,)* $next]; []; $($rest)*);
    };
    // The `:` after the last pattern, then its type.
    ($S:ty; $name:ident; [$($ty:ty),*]; [$($pat:tt)*]; : $next:ty) => {
        __handler_types!($S; $name; [$($ty,)* $next]; [];);
    };
    // Any other token belongs to the current pattern.
    ($S:ty; $name:ident; [$($ty:ty),*]; [$($pat:tt)*]; $tok:tt $($rest:tt)*) => {
        __handler_types!($S; $name; [$($ty),*]; [$($pat)* $tok]; $($rest)*);
    };
}

macro_rules! debug_handler {
    (
        state = $S:ty;
        async fn $name:ident($($args:tt)*) -> $ret:ty $body:block
    ) => {
        async fn $name($($args)*) -> $ret $body

        const _: () = {
            #[allow(dead_code)]
            fn check() {
                __handler_types!($S; $name; []; []; $($args)*);
            }
        };
    };
}

#[derive(Clone)]
pub struct AppState;

// ANCHOR: handler
debug_handler! {
    state = AppState;
    async fn update_note(
        Method(method): Method,
        Path(id): Path<u32>,
        version: u32,
        State(_): State<AppState>,
    ) -> String {
        format!("{method} note {id} at version {version}")
    }
}
// ANCHOR_END: handler
