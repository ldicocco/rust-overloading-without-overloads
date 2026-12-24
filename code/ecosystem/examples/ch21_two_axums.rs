// harness: run
//! The same handlers and the same routes, once with mini-axum and once with
//! axum 0.8.9: the macro body is compiled twice, against two libraries.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch21_two_axums`

use mini_axum::block_on;

// ANCHOR: app
/// The notes service. `Router`, `get`, `State`, ... mean whatever the module
/// that invokes the macro has imported.
macro_rules! notes_service {
    () => {
        #[derive(Clone, Default)]
        struct AppState {
            notes: Arc<Mutex<Vec<String>>>,
        }

        async fn health() -> &'static str {
            "ok"
        }
        async fn list(State(state): State<AppState>) -> String {
            state.notes.lock().unwrap().join(", ")
        }
        async fn show(
            State(state): State<AppState>,
            Path(id): Path<usize>,
        ) -> Result<String, (StatusCode, &'static str)> {
            let note = state.notes.lock().unwrap().get(id).cloned();
            note.ok_or((StatusCode::NOT_FOUND, "no such note"))
        }
        async fn create(
            State(state): State<AppState>,
            body: String,
        ) -> (StatusCode, String) {
            let mut notes = state.notes.lock().unwrap();
            notes.push(body);
            (StatusCode::CREATED, format!("note {}", notes.len() - 1))
        }

        pub fn app() -> Router {
            Router::new()
                .route("/health", get(health))
                .route("/notes", get(list).post(create))
                .route("/notes/{id}", get(show))
                .with_state(AppState::default())
        }
    };
}
// ANCHOR_END: app

// ANCHOR: modules
mod mini {
    use mini_axum::{Path, Router, State, StatusCode, get};
    use std::sync::{Arc, Mutex};
    notes_service!();
}

mod real {
    use axum::extract::{Path, State};
    use axum::{Router, http::StatusCode, routing::get};
    use std::sync::{Arc, Mutex};
    notes_service!();
}
// ANCHOR_END: modules

// ANCHOR: send
fn send_mini(app: &mini_axum::Router, path: &str, body: Option<&str>) -> String {
    use mini_axum::Request;
    let response = app.handle(match body {
        Some(body) => Request::post(path, body),
        None => Request::get(path),
    });
    format!("{} {}", response.status.0, response.body)
}

async fn send_real(app: &axum::Router, path: &str, body: Option<&str>) -> String {
    use axum::{body::Body, http::Request};
    use tower::ServiceExt; // for `oneshot`: a router is a tower service
    let request = match body {
        Some(body) => Request::post(path).body(Body::from(body.to_string())),
        None => Request::get(path).body(Body::empty()),
    };
    let request = request.expect("a valid request");
    let Ok(response) = app.clone().oneshot(request).await;
    let status = response.status().as_u16();
    let bytes = axum::body::to_bytes(response.into_body(), 1024).await;
    let bytes = bytes.expect("a short body");
    format!("{status} {}", String::from_utf8_lossy(&bytes))
}
// ANCHOR_END: send

fn main() {
    // ANCHOR: compare
    let (mini, real) = (mini::app(), real::app());
    let requests = [
        ("/health", None),
        ("/notes", Some("buy milk")),
        ("/notes", Some("call Ada")),
        ("/notes", None),
        ("/notes/1", None),
        ("/notes/7", None),
    ];
    for (path, body) in requests {
        let from_mini = send_mini(&mini, path, body);
        let from_real = block_on(send_real(&real, path, body));
        let verdict = if from_mini == from_real {
            "same"
        } else {
            "DIFFERENT"
        };
        println!("{path:<9} {verdict}: {from_real}");
    }
    // ANCHOR_END: compare
}
