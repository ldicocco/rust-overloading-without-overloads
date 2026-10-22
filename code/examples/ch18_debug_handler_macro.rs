// harness: run
//! A declarative `debug_handler!`: it defines the handler unchanged and adds a
//! never-called function that checks each argument on its own, the future's
//! `Send`, and the output's `IntoResponse` (the checks of axum-macros 0.5.1's
//! `#[debug_handler]`, without a procedural macro).
//!
//! Run with: `cargo run --example ch18_debug_handler_macro`

use mini_axum::{
    FromRequest, FromRequestParts, IntoResponse, Method, Path, Request, Router, State,
    post,
};
use std::future::Future;

// ANCHOR: helpers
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
// ANCHOR_END: helpers

// ANCHOR: check_args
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
// ANCHOR_END: check_args

// ANCHOR: munch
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
// ANCHOR_END: munch

// ANCHOR: debug_handler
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
// ANCHOR_END: debug_handler

#[derive(Clone)]
pub struct AppState {
    name: &'static str,
}

// ANCHOR: usage
debug_handler! {
    state = AppState;
    async fn update_note(
        Method(method): Method,
        Path(id): Path<u32>,
        State(state): State<AppState>,
        body: String,
    ) -> String {
        format!("[{}] {method} note {id}: {body}", state.name)
    }
}
// ANCHOR_END: usage

fn main() {
    let app = Router::new()
        .route("/notes/{id}", post(update_note))
        .with_state(AppState { name: "notes" });
    println!("{}", app.handle(Request::post("/notes/7", "buy milk")));
}
