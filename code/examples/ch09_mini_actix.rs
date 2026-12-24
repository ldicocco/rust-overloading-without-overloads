// harness: run
//! A miniature of Actix Web's handler machinery (actix-web 4.24.2): the tag is
//! the tuple of argument types, a tuple of extractors is itself an extractor,
//! and the body is a run-time resource that the first body extractor takes.
//!
//! Run with: `cargo run --example ch09_mini_actix`

use std::any::type_name;
use std::future::{Future, Ready, poll_fn, ready};
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

// ---------------------------------------------------------------- the request

pub struct HttpRequest {
    pub path: String,
}

/// The body. Extracting it takes it: whoever comes second finds it empty.
pub struct Payload(Option<String>);

// ANCHOR: from_request
/// Actix's extractor trait: it borrows the request and the payload, and returns
/// a future of its own type.
pub trait FromRequest: Sized {
    type Future: Future<Output = Result<Self, String>>;
    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future;
}
// ANCHOR_END: from_request

/// The path of the request.
pub struct ReqPath(pub String);

impl FromRequest for ReqPath {
    type Future = Ready<Result<Self, String>>;
    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        ready(Ok(ReqPath(req.path.clone())))
    }
}

// ANCHOR: body
/// The body as text. Nothing in the types stops a handler from asking for it
/// twice; the second time, the payload has already been taken.
pub struct Body(pub String);

impl FromRequest for Body {
    type Future = Ready<Result<Self, String>>;
    fn from_request(_: &HttpRequest, payload: &mut Payload) -> Self::Future {
        ready(Ok(Body(payload.0.take().unwrap_or_default())))
    }
}
// ANCHOR_END: body

/// No arguments.
impl FromRequest for () {
    type Future = Ready<Result<Self, String>>;
    fn from_request(_: &HttpRequest, _: &mut Payload) -> Self::Future {
        ready(Ok(()))
    }
}

// ---------------------------------------------------------------- tuples

/// One element of a joined extraction: still running, or finished.
enum MaybeDone<F: Future> {
    Running(Pin<Box<F>>),
    Done(F::Output),
    Taken,
}

impl<F: Future> MaybeDone<F> {
    /// Poll the element if it is still running; `true` once it has finished.
    fn poll_done(&mut self, cx: &mut Context<'_>) -> bool {
        if let MaybeDone::Running(future) = self {
            match future.as_mut().poll(cx) {
                Poll::Ready(output) => *self = MaybeDone::Done(output),
                Poll::Pending => return false,
            }
        }
        true
    }

    fn take(&mut self) -> F::Output {
        match std::mem::replace(self, MaybeDone::Taken) {
            MaybeDone::Done(output) => output,
            _ => unreachable!("taken before it finished"),
        }
    }
}

// ANCHOR: tuple_from_request
/// A tuple of extractors is an extractor. `from_request` starts every
/// element's extraction right away, in order (so the first body extractor gets
/// the body); the tuple's future then polls all of them until every one has
/// finished (actix-web's `tuple_from_req!`).
macro_rules! tuple_from_request {
    ($($T:ident),+) => {
        impl<$($T),+> FromRequest for ($($T,)+)
        where
            $( $T: FromRequest + 'static, $T::Future: 'static, )+
        {
            type Future = Pin<Box<dyn Future<Output = Result<Self, String>>>>;

            #[allow(non_snake_case)]
            fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
                $(
                    let mut $T = MaybeDone::Running(Box::pin($T::from_request(req, payload)));
                )+
                Box::pin(poll_fn(move |cx| {
                    let mut all_done = true;
                    $( all_done &= $T.poll_done(cx); )+
                    if !all_done {
                        return Poll::Pending;
                    }
                    Poll::Ready(Ok(( $( $T.take()?, )+ )))
                }))
            }
        }
    };
}
tuple_from_request!(A);
tuple_from_request!(A, B);
tuple_from_request!(A, B, C);
// ANCHOR_END: tuple_from_request

// ---------------------------------------------------------------- handlers

// ANCHOR: handler
/// Actix's handler trait. `Args` is the tag: the tuple of the argument types.
pub trait Handler<Args>: Clone + 'static {
    type Output;
    type Future: Future<Output = Self::Output>;

    fn call(&self, args: Args) -> Self::Future;
}

/// actix-web's `factory_tuple!`: the handler only spreads a tuple it is given.
macro_rules! factory_tuple {
    ($($param:ident)*) => {
        impl<Func, Fut, $($param,)*> Handler<($($param,)*)> for Func
        where
            Func: Fn($($param),*) -> Fut + Clone + 'static,
            Fut: Future,
        {
            type Output = Fut::Output;
            type Future = Fut;

            #[allow(non_snake_case)]
            fn call(&self, ($($param,)*): ($($param,)*)) -> Fut {
                (self)($($param,)*)
            }
        }
    };
}
factory_tuple! {}
factory_tuple! { A }
factory_tuple! { A B }
factory_tuple! { A B C }
// ANCHOR_END: handler

// ANCHOR: serve
/// What actix-web's `handler_service` does for each request: extract the whole
/// argument tuple as one extractor, then call the handler with it.
fn serve<F, Args>(handler: &F, path: &str, body: &str) -> String
where
    F: Handler<Args>,
    Args: FromRequest,
    F::Output: Into<String>,
{
    let req = HttpRequest {
        path: path.to_string(),
    };
    let mut payload = Payload(Some(body.to_string()));
    block_on(async {
        match Args::from_request(&req, &mut payload).await {
            Err(err) => format!("400 {err}"),
            Ok(args) => handler.call(args).await.into(),
        }
    })
}
// ANCHOR_END: serve

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
    }
}

/// The tag that inference picks for `handler`.
fn tag_of<F: Handler<Args>, Args>(_: &F) -> &'static str {
    type_name::<Args>()
}

// ANCHOR: handlers
async fn index() -> String {
    "index".to_string()
}

async fn echo(ReqPath(path): ReqPath, Body(body): Body) -> String {
    format!("{path}: {body}")
}

/// The body first: fine for Actix, a type error in axum.
async fn body_first(Body(body): Body, ReqPath(path): ReqPath) -> String {
    format!("{path}: {body}")
}

/// The body twice: it compiles, and the second extractor finds nothing.
async fn body_twice(Body(first): Body, Body(second): Body) -> String {
    format!("first {first:?}, second {second:?}")
}

async fn audit() {}

/// An `Rc` held across an `.await`: the future is not `Send`, and Actix does
/// not ask for `Send`.
async fn not_send(ReqPath(path): ReqPath) -> String {
    let counter = Rc::new(41);
    audit().await;
    format!("{path}: visits {}", *counter + 1)
}
// ANCHOR_END: handlers

fn main() {
    // ANCHOR: main
    println!("{}", serve(&index, "/", ""));
    println!("{}", serve(&echo, "/echo", "hello"));
    println!("{}", serve(&body_first, "/first", "hello"));
    println!("{}", serve(&body_twice, "/twice", "hello"));
    println!("{}", serve(&not_send, "/rc", ""));
    println!("tag of echo:  {}", tag_of(&echo));
    println!("tag of index: {}", tag_of(&index));
    // ANCHOR_END: main
}
