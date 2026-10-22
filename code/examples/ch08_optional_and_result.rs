// harness: run
//! `Option<T>` for extractors that opt in, and `Result<T, T::Rejection>` for a
//! handler that wants to see the rejection instead of returning it.
//!
//! Run with: `cargo run --example ch08_optional_and_result`

use mini_axum::{
    FromPairs, FromRequestParts, Parts, Query, Request, Router, StatusCode, get,
};

// ANCHOR: paging
/// `?page=N`
struct Paging {
    page: u32,
}

impl FromPairs for Paging {
    fn from_pairs(pairs: &[(String, String)]) -> Result<Self, String> {
        let (_, page) = pairs.iter().find(|(k, _)| k == "page").ok_or("no page")?;
        let page = page
            .parse()
            .map_err(|_| format!("{page:?} is not a page"))?;
        Ok(Paging { page })
    }
}

async fn items(paging: Option<Query<Paging>>) -> String {
    match paging {
        Some(Query(p)) => format!("items, page {}", p.page),
        None => "items, first page".to_string(),
    }
}
// ANCHOR_END: paging

struct UserAgent(String);

impl<S: Send + Sync> FromRequestParts<S> for UserAgent {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> Result<Self, Self::Rejection> {
        match parts.header("user-agent") {
            Some(agent) => Ok(UserAgent(agent.to_string())),
            None => Err((StatusCode::BAD_REQUEST, "missing user agent")),
        }
    }
}

// ANCHOR: result
async fn agent(agent: Result<UserAgent, (StatusCode, &'static str)>) -> String {
    match agent {
        Ok(UserAgent(name)) => format!("hello, {name}"),
        Err((_, why)) => format!("hello, stranger ({why})"),
    }
}
// ANCHOR_END: result

fn main() {
    let app = Router::new()
        .route("/items", get(items))
        .route("/agent", get(agent))
        .with_state(());
    let requests = [
        Request::get("/items"),
        Request::get("/items?page=2"),
        Request::get("/items?page=two"),
        Request::get("/agent").header("user-agent", "curl"),
        Request::get("/agent"),
    ];
    for req in requests {
        let uri = req.parts.path.clone();
        let query: Vec<String> = req
            .parts
            .query
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        let uri = if query.is_empty() {
            uri
        } else {
            format!("{uri}?{}", query.join("&"))
        };
        println!("GET {uri:<16} -> {}", app.handle(req));
    }
}
