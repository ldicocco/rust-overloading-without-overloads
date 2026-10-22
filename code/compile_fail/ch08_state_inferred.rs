// harness: compile-fail E0308 extern=mini_axum
//! `State<Config>` lets the compiler infer that the router's state is `Config`,
//! so passing an `AppState` to `with_state` is a type mismatch.
use mini_axum::{Router, State, get};

// ANCHOR: bad
#[derive(Clone)]
pub struct AppState {
    pub config: Config,
}

#[derive(Clone)]
pub struct Config {
    pub motd: &'static str,
}

async fn motd(State(config): State<Config>) -> &'static str {
    config.motd
}

pub fn app(state: AppState) -> Router {
    Router::new().route("/motd", get(motd)).with_state(state)
}
// ANCHOR_END: bad
