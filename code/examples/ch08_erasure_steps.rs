// harness: run
//! The types a handler goes through on its way into a router: what each one
//! still remembers of the handler, its tag and the state.
//!
//! Run with: `cargo run --example ch08_erasure_steps`

use mini_axum::{Handler, MethodRouter, Path, Request, Route, Router, State, get};
use std::any::type_name_of_val;

#[derive(Clone)]
struct AppState {
    greeting: &'static str,
}

async fn greet(State(s): State<AppState>, Path(name): Path<String>) -> String {
    format!("{}, {name}", s.greeting)
}

/// `type_name` without module paths.
fn short(name: &str) -> String {
    let in_path = |c: char| c.is_alphanumeric() || c == '_' || c == ':';
    // Pieces such as `mini_axum::extract::Path<` and `u32>`: a path, then at
    // most one other character. Keep the last segment of each path.
    name.split_inclusive(|c| !in_path(c))
        .flat_map(|piece| {
            let path = piece.trim_end_matches(|c| !in_path(c));
            let last = path.rsplit_once("::").map_or(path, |(_, last)| last);
            [last, &piece[path.len()..]]
        })
        .collect()
}

fn show<V>(stage: &str, value: &V) {
    println!("{stage:<26} {}", short(type_name_of_val(value)));
}

fn main() {
    let state = AppState { greeting: "hello" };

    // ANCHOR: by_hand
    // Two steps by hand: bind the state, then erase the handler.
    let service = Handler::with_state(greet, state.clone());
    show("handler", &greet);
    show("Handler::with_state(..)", &service);
    let route: Route = Route::new(service);
    show("Route::new(..)", &route);
    // ANCHOR_END: by_hand

    // ANCHOR: router
    // The same steps, as the router takes them.
    let methods: MethodRouter<AppState> = get(greet);
    show("get(greet)", &methods);
    let router: Router<AppState> = Router::new().route("/greet/{name}", methods);
    show("Router::route(..)", &router);
    let app: Router = router.with_state(state);
    show("Router::with_state(..)", &app);
    println!("{}", app.handle(Request::get("/greet/ada")));
    // ANCHOR_END: router
}
