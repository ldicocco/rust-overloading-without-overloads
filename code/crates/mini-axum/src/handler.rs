//! The `Handler` trait and its blanket impls: the overloading itself.

use crate::extract::{FromRequest, FromRequestParts};
use crate::http::{Request, Response};
use crate::response::IntoResponse;
use std::future::{Future, Ready, ready};
use std::marker::PhantomData;
use std::pin::Pin;

// ANCHOR: handler_trait
/// An async function (or closure) whose arguments are all extractors.
///
/// `T` is a *tag*: it is inferred from the function's signature and recorded in
/// no value. It exists only to keep the blanket impls below apart.
#[diagnostic::on_unimplemented(
    note = "every argument must be an extractor (`FromRequestParts`, and the last \
            one may be `FromRequest`), the function must be `async` and return a \
            type that implements `IntoResponse`, and it can take at most 16 arguments"
)]
pub trait Handler<T, S>: Clone + Send + Sync + Sized + 'static {
    /// The future returned by `call`.
    type Future: Future<Output = Response> + Send + 'static;

    /// Extract the arguments from the request and run the function.
    fn call(self, req: Request, state: S) -> Self::Future;

    /// Bind the state: the result no longer mentions `S` in its interface.
    fn with_state(self, state: S) -> HandlerService<Self, T, S> {
        HandlerService::new(self, state)
    }
}
// ANCHOR_END: handler_trait

// ANCHOR: arity_zero
/// No arguments. The tag `((),)` is a one-element tuple, so it never unifies
/// with the tags `(M, T1, ...)` of the impls below, which have at least two.
#[diagnostic::do_not_recommend]
impl<F, Fut, Res, S> Handler<((),), S> for F
where
    F: FnOnce() -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Res> + Send,
    Res: IntoResponse,
{
    type Future = Pin<Box<dyn Future<Output = Response> + Send>>;

    fn call(self, _req: Request, _state: S) -> Self::Future {
        Box::pin(async move { self().await.into_response() })
    }
}
// ANCHOR_END: arity_zero

// ANCHOR: impl_handler
/// One impl per arity: the arguments `T1 ... Tn-1` must be parts extractors and
/// the last one, `Tn`, any extractor. `M` records which kind the last one is.
macro_rules! impl_handler {
    ([$($ty:ident),*], $last:ident) => {
        #[diagnostic::do_not_recommend]
        #[allow(non_snake_case, unused_mut)]
        impl<F, Fut, S, Res, M, $($ty,)* $last> Handler<(M, $($ty,)* $last,), S> for F
        where
            F: FnOnce($($ty,)* $last,) -> Fut + Clone + Send + Sync + 'static,
            Fut: Future<Output = Res> + Send,
            S: Send + Sync + 'static,
            Res: IntoResponse,
            $( $ty: FromRequestParts<S> + Send, )*
            $last: FromRequest<S, M> + Send,
        {
            type Future = Pin<Box<dyn Future<Output = Response> + Send>>;

            fn call(self, req: Request, state: S) -> Self::Future {
                let (mut parts, body) = req.into_parts();
                Box::pin(async move {
                    $(
                        let $ty = match $ty::from_request_parts(&mut parts, &state).await {
                            Ok(value) => value,
                            Err(rejection) => return rejection.into_response(),
                        };
                    )*

                    let req = Request::from_parts(parts, body);

                    let $last = match $last::from_request(req, &state).await {
                        Ok(value) => value,
                        Err(rejection) => return rejection.into_response(),
                    };

                    self($($ty,)* $last,).await.into_response()
                })
            }
        }
    };
}

// impl_handler!([], T1); impl_handler!([T1], T2); ... impl_handler!([T1, .., T15], T16);
overload_macros::all_tuples_split!(impl_handler, 1, 16, T);
// ANCHOR_END: impl_handler

// ANCHOR: value_handler
/// Marker for the third family: a plain value that is already a response.
#[derive(Debug, Clone, Copy)]
pub enum IntoResponseHandler {}

/// `get("pong")`: a handler that ignores the request and returns a clone of a
/// value.
#[diagnostic::do_not_recommend]
impl<T, S> Handler<IntoResponseHandler, S> for T
where
    T: IntoResponse + Clone + Send + Sync + 'static,
{
    type Future = Ready<Response>;

    fn call(self, _req: Request, _state: S) -> Self::Future {
        ready(self.into_response())
    }
}
// ANCHOR_END: value_handler

// ANCHOR: handler_service
/// A handler with its state bound. The tag `T` must still be a parameter of the
/// struct (an impl may only use parameters that appear in its type or trait),
/// so it is stored as `PhantomData<fn() -> T>`: the struct owns no `T`, and
/// `fn() -> T` is `Send`, `Sync` and covariant whatever `T` is.
pub struct HandlerService<H, T, S> {
    handler: H,
    state: S,
    _marker: PhantomData<fn() -> T>,
}

impl<H, T, S> HandlerService<H, T, S> {
    pub fn new(handler: H, state: S) -> Self {
        HandlerService {
            handler,
            state,
            _marker: PhantomData,
        }
    }
}

impl<H, T, S> HandlerService<H, T, S>
where
    H: Handler<T, S>,
    S: Clone,
{
    /// Handle one request with a clone of the handler and of the state.
    pub fn call(&self, req: Request) -> H::Future {
        self.handler.clone().call(req, self.state.clone())
    }
}
// ANCHOR_END: handler_service

impl<H: Clone, T, S: Clone> Clone for HandlerService<H, T, S> {
    fn clone(&self) -> Self {
        HandlerService::new(self.handler.clone(), self.state.clone())
    }
}
