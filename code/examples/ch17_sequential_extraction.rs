// harness: run
//! In axum, extractors run one after another, each with `&mut Parts`, and the
//! first rejection ends the call. The order of the arguments is the order of
//! the effects.
//!
//! Run with: `cargo run --example ch17_sequential_extraction`

use mini_axum::{FromRequestParts, Parts, Request, Router, StatusCode, get};
use std::sync::{Arc, Mutex};

// ANCHOR: state
/// The state carries a log, so that we can see which extractors ran.
#[derive(Clone, Default)]
struct AppState {
    log: Arc<Mutex<Vec<String>>>,
}

impl AppState {
    fn note(&self, line: &str) {
        self.log.lock().unwrap().push(line.to_string());
    }

    fn take_log(&self) -> String {
        std::mem::take(&mut *self.log.lock().unwrap()).join(", ")
    }
}
// ANCHOR_END: state

// ANCHOR: extractors
/// Takes the `authorization` header out of the request: later extractors no
/// longer see it.
struct TakeToken(String);

impl FromRequestParts<AppState> for TakeToken {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        state.note("TakeToken");
        let index = parts.headers.iter().position(|(k, _)| k == "authorization");
        match index {
            Some(i) => Ok(TakeToken(parts.headers.remove(i).1)),
            None => Err((StatusCode::UNAUTHORIZED, "no token")),
        }
    }
}

/// Only looks: is there an `authorization` header?
struct HasToken(bool);

impl FromRequestParts<AppState> for HasToken {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        state.note("HasToken");
        Ok(HasToken(parts.header("authorization").is_some()))
    }
}
// ANCHOR_END: extractors

// ANCHOR: handlers
async fn take_then_check(TakeToken(t): TakeToken, HasToken(h): HasToken) -> String {
    format!("token {t}, still there: {h}")
}

async fn check_then_take(HasToken(h): HasToken, TakeToken(t): TakeToken) -> String {
    format!("token {t}, still there: {h}")
}
// ANCHOR_END: handlers

fn main() {
    // ANCHOR: main
    let state = AppState::default();
    let app = Router::new()
        .route("/a", get(take_then_check))
        .route("/b", get(check_then_take))
        .with_state(state.clone());

    for (path, token) in [("/a", true), ("/b", true), ("/a", false), ("/b", false)] {
        let mut req = Request::get(path);
        if token {
            req = req.header("authorization", "secret");
        }
        let response = app.handle(req).to_string();
        println!(
            "{path} token={token:<5} -> {response:<36} ran: {}",
            state.take_log()
        );
    }
    // ANCHOR_END: main
}
