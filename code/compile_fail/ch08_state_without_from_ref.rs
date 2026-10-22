// harness: compile-fail E0277 extern=mini_axum
//! `State<Config>` in a handler whose state is `AppState` needs
//! `Config: FromRef<AppState>`.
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
    Router::new()
        .route("/motd", get::<_, _, AppState>(motd))
        .with_state(state)
}
// ANCHOR_END: bad
