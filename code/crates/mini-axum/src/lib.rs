//! A miniature of axum's handler machinery.
//!
//! The types and traits mirror axum 0.8 (`axum` 0.8.9, `axum-core` 0.5.6):
//! `Handler<T, S>` with a tag `T` and one blanket impl per arity,
//! `FromRequestParts` and `FromRequest<S, M>` with the markers `ViaParts` and
//! `ViaRequest`, `IntoResponse`, `State` and `FromRef`, the
//! `MakeErasedHandler` function pointer that erases the tag, and a `Router`
//! whose `with_state` erases the state type. What is missing is everything
//! that is not about types: there is no HTTP, no I/O and no Tower, and the
//! request body is a `String`.
//!
//! ```
//! use mini_axum::{Path, Request, Router, State, get};
//!
//! #[derive(Clone)]
//! struct AppState {
//!     greeting: &'static str,
//! }
//!
//! async fn hello() -> &'static str {
//!     "hello"
//! }
//!
//! async fn greet(State(s): State<AppState>, Path(name): Path<String>) -> String {
//!     format!("{}, {name}!", s.greeting)
//! }
//!
//! let app = Router::new()
//!     .route("/", get(hello))
//!     .route("/greet/{name}", get(greet))
//!     .with_state(AppState { greeting: "Hi" });
//!
//! assert_eq!(app.handle(Request::get("/")).to_string(), "200 hello");
//! assert_eq!(app.handle(Request::get("/greet/Ada")).to_string(), "200 Hi, Ada!");
//! assert_eq!(app.handle(Request::get("/nope")).to_string(), "404 not found");
//! ```

pub mod extract;
pub mod handler;
pub mod http;
pub mod response;
pub mod routing;
pub mod rt;

pub use extract::{
    Form, FromPairs, FromPath, FromRef, FromRequest, FromRequestParts, Headers, Method,
    OptionalFromRequestParts, Parsed, Path, PathSegment, Query, State, ViaParts,
    ViaRequest,
};
pub use handler::{Handler, HandlerService, IntoResponseHandler};
pub use http::{Parts, Request, Response, StatusCode};
pub use response::{IntoResponse, Rejection};
pub use routing::{MethodRouter, Route, Router, delete, get, post, put};
pub use rt::block_on;

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;

    #[derive(Clone)]
    struct AppState {
        name: &'static str,
        hits: u32,
    }

    #[derive(Clone)]
    struct Hits(u32);

    impl FromRef<AppState> for Hits {
        fn from_ref(s: &AppState) -> Hits {
            Hits(s.hits)
        }
    }

    struct Paging {
        page: u32,
    }

    impl FromPairs for Paging {
        fn from_pairs(pairs: &[(String, String)]) -> Result<Self, String> {
            let page = pairs
                .iter()
                .find(|(k, _)| k == "page")
                .ok_or("missing page")?;
            let page = page.1.parse().map_err(|_| "page is not a number")?;
            Ok(Paging { page })
        }
    }

    /// A custom extractor.
    struct UserAgent(String);

    impl<S: Send + Sync> FromRequestParts<S> for UserAgent {
        type Rejection = (StatusCode, &'static str);

        async fn from_request_parts(
            parts: &mut Parts,
            _: &S,
        ) -> Result<Self, Self::Rejection> {
            match parts.header("user-agent") {
                Some(ua) => Ok(UserAgent(ua.to_string())),
                None => Err((StatusCode::BAD_REQUEST, "no user agent")),
            }
        }
    }

    async fn zero() -> &'static str {
        "zero"
    }
    async fn state(State(s): State<AppState>, State(Hits(n)): State<Hits>) -> String {
        format!("{} {n}", s.name)
    }
    async fn path2(Path((a, b)): Path<(String, u32)>) -> String {
        format!("{a}/{b}")
    }
    async fn paging(page: Option<Query<Paging>>) -> String {
        match page {
            Some(Query(p)) => format!("page {}", p.page),
            None => "first page".to_string(),
        }
    }
    async fn echo(Method(m): Method, body: String) -> (StatusCode, String) {
        (StatusCode::CREATED, format!("{m} {body}"))
    }
    async fn add(Parsed(n): Parsed<i64>) -> Result<String, Infallible> {
        Ok((n + 1).to_string())
    }
    async fn agent(ua: Result<UserAgent, (StatusCode, &'static str)>) -> String {
        match ua {
            Ok(UserAgent(ua)) => ua,
            Err((_, msg)) => format!("handled: {msg}"),
        }
    }
    async fn agent_last(Method(_): Method, UserAgent(ua): UserAgent) -> String {
        ua
    }

    fn app() -> Router {
        Router::new()
            .route("/", get(zero))
            .route("/state", get(state))
            .route("/p/{a}/{b}", get(path2))
            .route("/paging", get(paging))
            .route("/echo", post(echo).put(echo))
            .route("/add", post(add))
            .route("/agent", get(agent).post(agent_last))
            .route("/value", get("constant"))
            .route(
                "/c/{n}",
                get(|Path(n): Path<u8>| async move { n.to_string() }),
            )
            .with_state(AppState {
                name: "app",
                hits: 3,
            })
    }

    fn call(req: Request) -> String {
        app().handle(req).to_string()
    }

    #[test]
    fn handlers_of_many_shapes() {
        assert_eq!(call(Request::get("/")), "200 zero");
        assert_eq!(call(Request::get("/state")), "200 app 3");
        assert_eq!(call(Request::get("/p/x/7")), "200 x/7");
        assert_eq!(
            call(Request::get("/p/x/y")),
            "400 cannot parse path parameter `b`"
        );
        assert_eq!(call(Request::get("/paging?page=2")), "200 page 2");
        assert_eq!(call(Request::get("/paging")), "200 first page");
        assert_eq!(
            call(Request::get("/paging?page=x")),
            "400 bad query: page is not a number"
        );
        assert_eq!(call(Request::post("/echo", "hi")), "201 POST hi");
        assert_eq!(call(Request::new("PUT", "/echo", "yo")), "201 PUT yo");
        assert_eq!(call(Request::post("/add", " 41 ")), "200 42");
        assert_eq!(call(Request::post("/add", "x")), "422 cannot parse \"x\"");
        assert_eq!(call(Request::get("/agent")), "200 handled: no user agent");
        assert_eq!(
            call(Request::get("/agent").header("User-Agent", "t")),
            "200 t"
        );
        assert_eq!(call(Request::post("/agent", "")), "400 no user agent");
        assert_eq!(call(Request::get("/value")), "200 constant");
        assert_eq!(call(Request::get("/c/9")), "200 9");
        assert_eq!(
            call(Request::new("DELETE", "/", "")),
            "405 method not allowed"
        );
        assert_eq!(call(Request::get("/missing")), "404 not found");
    }

    #[test]
    fn router_without_state() {
        let app = Router::new().route("/", get(zero));
        assert_eq!(app.handle(Request::get("/")).to_string(), "200 zero");
    }
}
