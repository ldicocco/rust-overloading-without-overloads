// harness: run
//! `State<T>` for any `T: FromRef<S>`: handlers ask for the part of the state
//! they need.
//!
//! Run with: `cargo run --example ch08_from_ref`

use mini_axum::{FromRef, Request, Router, State, get};

// ANCHOR: state
#[derive(Clone)]
struct AppState {
    db: Db,
    config: Config,
}

#[derive(Clone)]
struct Db {
    users: Vec<&'static str>,
}

#[derive(Clone)]
struct Config {
    motd: &'static str,
}

impl FromRef<AppState> for Db {
    fn from_ref(state: &AppState) -> Db {
        state.db.clone()
    }
}

impl FromRef<AppState> for Config {
    fn from_ref(state: &AppState) -> Config {
        state.config.clone()
    }
}
// ANCHOR_END: state

// ANCHOR: handlers
async fn users(State(db): State<Db>) -> String {
    db.users.join(", ")
}

async fn motd(State(config): State<Config>) -> &'static str {
    config.motd
}

async fn everything(State(state): State<AppState>) -> String {
    format!("{} users; {}", state.db.users.len(), state.config.motd)
}
// ANCHOR_END: handlers

fn main() {
    let state = AppState {
        db: Db {
            users: vec!["ada", "bob"],
        },
        config: Config { motd: "hi!" },
    };
    let app = Router::new()
        .route("/users", get(users))
        .route("/motd", get(motd))
        .route("/", get(everything))
        .with_state(state);
    for path in ["/users", "/motd", "/"] {
        println!("{path:<7} -> {}", app.handle(Request::get(path)));
    }
}
