//! Routers: where handlers of unrelated types are stored side by side.
//!
//! The erasure happens in two steps, as in axum. `get(handler)` forgets the tag
//! `T` (and the handler's type) but keeps the state type `S`; `with_state`
//! then forgets `S` by binding the state.

use crate::handler::{Handler, HandlerService};
use crate::http::{Request, Response, StatusCode};
use crate::rt::block_on;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// A boxed, sendable future.
pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;

// ANCHOR: route
/// A handler whose tag and state are gone: a cloneable function from a request
/// to a future response.
#[derive(Clone)]
pub struct Route(Arc<dyn Fn(Request) -> BoxFuture<Response> + Send + Sync>);

impl Route {
    pub fn new<H, T, S>(service: HandlerService<H, T, S>) -> Route
    where
        H: Handler<T, S>,
        T: 'static,
        S: Clone + Send + Sync + 'static,
    {
        Route(Arc::new(move |req| Box::pin(service.call(req))))
    }

    pub fn call(&self, req: Request) -> BoxFuture<Response> {
        (self.0)(req)
    }
}
// ANCHOR_END: route

// ANCHOR: erased
/// A handler whose tag is gone but which still needs a state `S`.
pub struct BoxedIntoRoute<S>(Box<dyn ErasedIntoRoute<S>>);

/// The object-safe interface of a handler waiting for its state.
trait ErasedIntoRoute<S>: Send + Sync {
    fn clone_box(&self) -> Box<dyn ErasedIntoRoute<S>>;
    fn into_route(self: Box<Self>, state: S) -> Route;
}

/// The handler, and a function pointer that knows how to finish the job. The
/// pointer is created in `from_handler`, where `H: Handler<T, S>` is known; it
/// is the only place where `T` is still needed, and after that no type in the
/// router mentions `T`.
struct MakeErasedHandler<H, S> {
    handler: H,
    into_route: fn(H, S) -> Route,
}

impl<S> BoxedIntoRoute<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn from_handler<H, T>(handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        BoxedIntoRoute(Box::new(MakeErasedHandler {
            handler,
            into_route: |handler, state| {
                Route::new(Handler::with_state(handler, state))
            },
        }))
    }

    pub fn into_route(self, state: S) -> Route {
        self.0.into_route(state)
    }
}

impl<H, S> ErasedIntoRoute<S> for MakeErasedHandler<H, S>
where
    H: Clone + Send + Sync + 'static,
    S: 'static,
{
    fn clone_box(&self) -> Box<dyn ErasedIntoRoute<S>> {
        Box::new(MakeErasedHandler {
            handler: self.handler.clone(),
            into_route: self.into_route,
        })
    }

    fn into_route(self: Box<Self>, state: S) -> Route {
        (self.into_route)(self.handler, state)
    }
}
// ANCHOR_END: erased

impl<S> Clone for BoxedIntoRoute<S> {
    fn clone(&self) -> Self {
        BoxedIntoRoute(self.0.clone_box())
    }
}

// ANCHOR: method_router
/// The handlers of one path, by method.
pub struct MethodRouter<S = ()> {
    endpoints: Vec<(String, Endpoint<S>)>,
}

enum Endpoint<S> {
    /// Waiting for the state.
    Handler(BoxedIntoRoute<S>),
    /// Ready to run.
    Route(Route),
}

impl<S> Clone for Endpoint<S> {
    fn clone(&self) -> Self {
        match self {
            Endpoint::Handler(h) => Endpoint::Handler(h.clone()),
            Endpoint::Route(r) => Endpoint::Route(r.clone()),
        }
    }
}

impl<S> MethodRouter<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn new() -> Self {
        MethodRouter {
            endpoints: Vec::new(),
        }
    }

    /// Route requests with method `method` to `handler`.
    pub fn on<H, T>(mut self, method: &str, handler: H) -> Self
    where
        H: Handler<T, S>,
        T: 'static,
    {
        let endpoint = Endpoint::Handler(BoxedIntoRoute::from_handler(handler));
        self.endpoints.push((method.to_string(), endpoint));
        self
    }

    pub fn get<H: Handler<T, S>, T: 'static>(self, handler: H) -> Self {
        self.on("GET", handler)
    }

    pub fn post<H: Handler<T, S>, T: 'static>(self, handler: H) -> Self {
        self.on("POST", handler)
    }

    pub fn put<H: Handler<T, S>, T: 'static>(self, handler: H) -> Self {
        self.on("PUT", handler)
    }

    pub fn delete<H: Handler<T, S>, T: 'static>(self, handler: H) -> Self {
        self.on("DELETE", handler)
    }

    /// Bind the state of every handler, for any new state type `S2`.
    fn with_state<S2>(self, state: S) -> MethodRouter<S2> {
        let endpoints = self
            .endpoints
            .into_iter()
            .map(|(method, endpoint)| {
                let route = match endpoint {
                    Endpoint::Handler(h) => h.into_route(state.clone()),
                    Endpoint::Route(r) => r,
                };
                (method, Endpoint::Route(route))
            })
            .collect();
        MethodRouter { endpoints }
    }
}

impl<S: Clone + Send + Sync + 'static> Default for MethodRouter<S> {
    fn default() -> Self {
        MethodRouter::new()
    }
}

/// `get(handler)`: a method router with one handler for `GET`.
pub fn get<H, T, S>(handler: H) -> MethodRouter<S>
where
    H: Handler<T, S>,
    T: 'static,
    S: Clone + Send + Sync + 'static,
{
    MethodRouter::new().on("GET", handler)
}
// ANCHOR_END: method_router

/// `post(handler)`: a method router with one handler for `POST`.
pub fn post<H, T, S>(handler: H) -> MethodRouter<S>
where
    H: Handler<T, S>,
    T: 'static,
    S: Clone + Send + Sync + 'static,
{
    MethodRouter::new().on("POST", handler)
}

/// `put(handler)`: a method router with one handler for `PUT`.
pub fn put<H, T, S>(handler: H) -> MethodRouter<S>
where
    H: Handler<T, S>,
    T: 'static,
    S: Clone + Send + Sync + 'static,
{
    MethodRouter::new().on("PUT", handler)
}

/// `delete(handler)`: a method router with one handler for `DELETE`.
pub fn delete<H, T, S>(handler: H) -> MethodRouter<S>
where
    H: Handler<T, S>,
    T: 'static,
    S: Clone + Send + Sync + 'static,
{
    MethodRouter::new().on("DELETE", handler)
}

// ANCHOR: router
/// Paths and their method routers. `S` is the state the handlers still need;
/// `Router<()>` needs none and can serve requests.
pub struct Router<S = ()> {
    routes: Vec<(String, MethodRouter<S>)>,
}

impl<S> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn new() -> Self {
        Router { routes: Vec::new() }
    }

    /// Add a route. A pattern is a path whose segments may be `{name}`
    /// placeholders: `/users/{id}`.
    pub fn route(mut self, pattern: &str, methods: MethodRouter<S>) -> Self {
        self.routes.push((pattern.to_string(), methods));
        self
    }

    /// Provide the state. The result can have any state type `S2`; it is
    /// usually inferred as `()`, the router that serves requests.
    pub fn with_state<S2>(self, state: S) -> Router<S2> {
        let routes = self
            .routes
            .into_iter()
            .map(|(pattern, methods)| (pattern, methods.with_state(state.clone())))
            .collect();
        Router { routes }
    }
}
// ANCHOR_END: router

impl<S: Clone + Send + Sync + 'static> Default for Router<S> {
    fn default() -> Self {
        Router::new()
    }
}

// ANCHOR: dispatch
impl Router<()> {
    /// Find the route for a request and run its handler.
    pub async fn oneshot(&self, mut req: Request) -> Response {
        // The first route whose pattern matches decides, whatever the method.
        let matched = self.routes.iter().find_map(|(pattern, methods)| {
            Some((methods, match_path(pattern, &req.parts.path)?))
        });
        let Some((methods, params)) = matched else {
            return Response::new(StatusCode::NOT_FOUND, "not found");
        };
        req.parts.path_params = params;
        let endpoint = methods
            .endpoints
            .iter()
            .find(|(m, _)| *m == req.parts.method);
        let Some((_, endpoint)) = endpoint else {
            return Response::new(StatusCode::METHOD_NOT_ALLOWED, "method not allowed");
        };
        let route = match endpoint {
            Endpoint::Route(r) => r.clone(),
            Endpoint::Handler(h) => h.clone().into_route(()),
        };
        route.call(req).await
    }

    /// `oneshot`, run to completion on the current thread.
    pub fn handle(&self, req: Request) -> Response {
        block_on(self.oneshot(req))
    }
}
// ANCHOR_END: dispatch

/// Match `/users/{id}` against `/users/7`: `Some([("id", "7")])`.
fn match_path(pattern: &str, path: &str) -> Option<Vec<(String, String)>> {
    let pattern: Vec<&str> = pattern.split('/').filter(|s| !s.is_empty()).collect();
    let path: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if pattern.len() != path.len() {
        return None;
    }
    let mut params = Vec::new();
    for (p, s) in pattern.iter().zip(&path) {
        match p.strip_prefix('{').and_then(|p| p.strip_suffix('}')) {
            Some(name) => params.push((name.to_string(), s.to_string())),
            None if p == s => {}
            None => return None,
        }
    }
    Some(params)
}
