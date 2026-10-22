// harness: run
//! Exercise 18.2: `debug_handler!` for handlers without a return type.
//!
//! Run with: `cargo run --example ch18_ex2_unit_return`

use mini_axum::{
    FromRequest, FromRequestParts, IntoResponse, Path, Request, Router, State, delete,
    get,
};
use std::future::Future;
use std::sync::{Arc, Mutex};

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
    // ANCHOR: solution
    // No return type: the handler returns `()`.
    (
        state = $S:ty;
        async fn $name:ident($($args:tt)*) $body:block
    ) => {
        debug_handler! {
            state = $S;
            async fn $name($($args)*) -> () $body
        }
    };
    // ANCHOR_END: solution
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
pub struct AppState {
    deleted: Arc<Mutex<Vec<u32>>>,
}

debug_handler! {
    state = AppState;
    async fn delete_note(Path(id): Path<u32>, State(state): State<AppState>) {
        state.deleted.lock().unwrap().push(id);
    }
}

// A handler with a return type still goes to the original arm.
debug_handler! {
    state = AppState;
    async fn count_deleted(State(state): State<AppState>) -> String {
        state.deleted.lock().unwrap().len().to_string()
    }
}

fn main() {
    let state = AppState {
        deleted: Arc::new(Mutex::new(Vec::new())),
    };
    let app = Router::new()
        .route("/notes/{id}", delete(delete_note))
        .route("/deleted", get(count_deleted))
        .with_state(state.clone());
    let response = app.handle(Request::new("DELETE", "/notes/4", ""));
    println!("status {}", response.status);
    println!("deleted: {:?}", state.deleted.lock().unwrap());
    println!("{}", app.handle(Request::get("/deleted")));
}
