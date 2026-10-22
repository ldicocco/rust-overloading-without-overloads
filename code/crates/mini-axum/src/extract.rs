//! Extractors: the types a handler may take as arguments.
//!
//! As in axum 0.8 there are two traits. `FromRequestParts` builds a value from
//! the request's parts, which it borrows; such an extractor may appear in any
//! position. `FromRequest` builds a value from the whole request, consuming the
//! body; such an extractor may appear only last. A marker type parameter,
//! `ViaParts` or `ViaRequest`, keeps the two families of `FromRequest` impls
//! apart.

use crate::http::{Parts, Request, StatusCode, parse_pairs};
use crate::response::{IntoResponse, Rejection};
use std::convert::Infallible;
use std::future::Future;
use std::str::FromStr;

// ANCHOR: markers
/// Marker: this `FromRequest` impl comes from a `FromRequestParts` impl.
#[derive(Debug, Clone, Copy)]
pub enum ViaParts {}

/// Marker: this `FromRequest` impl is a genuine body extractor.
#[derive(Debug, Clone, Copy)]
pub enum ViaRequest {}
// ANCHOR_END: markers

// ANCHOR: traits
/// An extractor that needs only the parts of the request. It may appear in any
/// position of a handler's arguments.
pub trait FromRequestParts<S>: Sized {
    /// What the handler returns instead of running when extraction fails.
    type Rejection: IntoResponse;

    fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send;
}

/// An extractor that consumes the whole request, body included. It may appear
/// only as the last argument of a handler.
pub trait FromRequest<S, M = ViaRequest>: Sized {
    type Rejection: IntoResponse;

    fn from_request(
        req: Request,
        state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send;
}
// ANCHOR_END: traits

// ANCHOR: via_parts
/// Every parts extractor is also a whole-request extractor, so that it can be
/// used last. The marker `ViaParts` keeps this blanket impl apart from the
/// body extractors, which implement `FromRequest<S, ViaRequest>`.
impl<S, T> FromRequest<S, ViaParts> for T
where
    S: Send + Sync,
    T: FromRequestParts<S>,
{
    type Rejection = <T as FromRequestParts<S>>::Rejection;

    async fn from_request(req: Request, state: &S) -> Result<T, Self::Rejection> {
        let (mut parts, _body) = req.into_parts();
        T::from_request_parts(&mut parts, state).await
    }
}
// ANCHOR_END: via_parts

// ---------------------------------------------------------------------------------
// Parts extractors
// ---------------------------------------------------------------------------------

// ANCHOR: method
/// The request method: `GET`, `POST`, ...
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Method(pub String);

impl<S: Send + Sync> FromRequestParts<S> for Method {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        Ok(Method(parts.method.clone()))
    }
}
// ANCHOR_END: method

/// All the headers of the request, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Headers(pub Vec<(String, String)>);

impl<S: Send + Sync> FromRequestParts<S> for Headers {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        Ok(Headers(parts.headers.clone()))
    }
}

// ANCHOR: path
/// The parameters captured by the route's pattern: `Path<u32>` for
/// `/users/{id}`, `Path<(String, u32)>` for `/users/{name}/posts/{n}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path<T>(pub T);

/// A type that can be parsed from one path segment.
pub trait PathSegment: Sized {
    fn parse_segment(segment: &str) -> Option<Self>;
}

/// A type that can be built from all the captured path parameters: a single
/// segment type, or a tuple of them.
pub trait FromPath: Sized {
    fn from_path(params: &[(String, String)]) -> Result<Self, String>;
}

macro_rules! path_segment_via_from_str {
    ($($t:ty),*) => {$(
        impl PathSegment for $t {
            fn parse_segment(segment: &str) -> Option<Self> {
                <$t as FromStr>::from_str(segment).ok()
            }
        }
    )*};
}
path_segment_via_from_str!(String, bool, char, u8, u16, u32, u64, usize, i32, i64);

/// One parameter.
impl<T: PathSegment> FromPath for T {
    fn from_path(params: &[(String, String)]) -> Result<Self, String> {
        match params {
            [(name, value)] => T::parse_segment(value)
                .ok_or(format!("cannot parse path parameter `{name}`")),
            _ => Err(format!("expected 1 path parameter, found {}", params.len())),
        }
    }
}

/// Several parameters, in the order of the pattern. The impls for tuples do not
/// overlap the impl above because no tuple implements `PathSegment`, and
/// because `PathSegment` is local to this crate, no other crate can add an
/// impl that would make them overlap.
macro_rules! from_path_for_tuple {
    ($($T:ident),*) => {
        impl<$($T: PathSegment),*> FromPath for ($($T,)*) {
            #[allow(non_snake_case, unused_assignments)]
            fn from_path(params: &[(String, String)]) -> Result<Self, String> {
                const N: usize = <[&str]>::len(&[$(stringify!($T)),*]);
                if params.len() != N {
                    return Err(format!(
                        "expected {} path parameters, found {}", N, params.len()
                    ));
                }
                let mut i = 0;
                $(
                    let (name, value) = &params[i];
                    let $T = $T::parse_segment(value)
                        .ok_or(format!("cannot parse path parameter `{name}`"))?;
                    i += 1;
                )*
                Ok(($($T,)*))
            }
        }
    };
}
from_path_for_tuple!(A, B);
from_path_for_tuple!(A, B, C);
from_path_for_tuple!(A, B, C, D);

impl<S, T> FromRequestParts<S> for Path<T>
where
    S: Send + Sync,
    T: FromPath + Send,
{
    type Rejection = Rejection;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Rejection> {
        T::from_path(&parts.path_params)
            .map(Path)
            .map_err(|e| Rejection::new(StatusCode::BAD_REQUEST, e))
    }
}
// ANCHOR_END: path

// ANCHOR: query
/// The query string, parsed into a `T`: `Query<Paging>` for `?page=2&per=10`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query<T>(pub T);

/// A type that can be built from `key=value` pairs (a query string or a form).
pub trait FromPairs: Sized {
    fn from_pairs(pairs: &[(String, String)]) -> Result<Self, String>;
}

/// The raw pairs.
impl FromPairs for Vec<(String, String)> {
    fn from_pairs(pairs: &[(String, String)]) -> Result<Self, String> {
        Ok(pairs.to_vec())
    }
}

impl<S, T> FromRequestParts<S> for Query<T>
where
    S: Send + Sync,
    T: FromPairs + Send,
{
    type Rejection = Rejection;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Rejection> {
        T::from_pairs(&parts.query).map(Query).map_err(|e| {
            Rejection::new(StatusCode::BAD_REQUEST, format!("bad query: {e}"))
        })
    }
}
// ANCHOR_END: query

// ANCHOR: state
/// The application state, or a part of it: `State<T>` works in a handler of a
/// router with state `S` whenever `T: FromRef<S>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct State<T>(pub T);

/// Get a `T` from a reference to an `S`. Implement it to let handlers extract
/// one field of the state instead of all of it.
pub trait FromRef<S> {
    fn from_ref(input: &S) -> Self;
}

/// The whole state.
impl<T: Clone> FromRef<T> for T {
    fn from_ref(input: &T) -> T {
        input.clone()
    }
}

impl<S, T> FromRequestParts<S> for State<T>
where
    S: Send + Sync,
    T: FromRef<S>,
{
    type Rejection = Infallible;

    async fn from_request_parts(_: &mut Parts, state: &S) -> Result<Self, Infallible> {
        Ok(State(T::from_ref(state)))
    }
}
// ANCHOR_END: state

// ---------------------------------------------------------------------------------
// Optional and fallible extraction
// ---------------------------------------------------------------------------------

// ANCHOR: optional
/// An extractor that can be used as `Option<Self>`. As in axum 0.8, `Option<T>`
/// is an extractor only for the types that opt in, and `None` means "absent",
/// not "failed": a value that is present but malformed is still rejected.
pub trait OptionalFromRequestParts<S>: Sized {
    type Rejection: IntoResponse;

    fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> impl Future<Output = Result<Option<Self>, Self::Rejection>> + Send;
}

impl<S, T> FromRequestParts<S> for Option<T>
where
    S: Send + Sync,
    T: OptionalFromRequestParts<S>,
{
    type Rejection = T::Rejection;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Option<T>, Self::Rejection> {
        T::from_request_parts(parts, state).await
    }
}

/// A missing query string gives `None`; a malformed one is rejected.
impl<S, T> OptionalFromRequestParts<S> for Query<T>
where
    S: Send + Sync,
    T: FromPairs + Send,
{
    type Rejection = Rejection;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Option<Self>, Rejection> {
        if parts.query.is_empty() {
            return Ok(None);
        }
        <Query<T> as FromRequestParts<S>>::from_request_parts(parts, state)
            .await
            .map(Some)
    }
}
// ANCHOR_END: optional

// ANCHOR: result
/// `Result<T, T::Rejection>`: the handler runs either way and sees the
/// rejection instead of returning it.
impl<S, T> FromRequestParts<S> for Result<T, T::Rejection>
where
    S: Send + Sync,
    T: FromRequestParts<S>,
{
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> Result<Self, Infallible> {
        Ok(T::from_request_parts(parts, state).await)
    }
}
// ANCHOR_END: result

// ---------------------------------------------------------------------------------
// Body extractors
// ---------------------------------------------------------------------------------

// ANCHOR: body
/// The body as text. It consumes the request, so it can only come last.
impl<S: Send + Sync> FromRequest<S> for String {
    type Rejection = Infallible;

    async fn from_request(req: Request, _: &S) -> Result<String, Infallible> {
        Ok(req.body)
    }
}

/// The body, parsed with `FromStr`: `Parsed<i64>` for a body `"42"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed<T>(pub T);

impl<S, T> FromRequest<S> for Parsed<T>
where
    S: Send + Sync,
    T: FromStr + Send,
{
    type Rejection = Rejection;

    async fn from_request(req: Request, _: &S) -> Result<Self, Rejection> {
        let body = req.body;
        body.trim().parse().map(Parsed).map_err(|_| {
            Rejection::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("cannot parse {body:?}"),
            )
        })
    }
}
// ANCHOR_END: body

/// The body as `key=value` pairs, parsed into a `T`: the body counterpart of
/// `Query`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form<T>(pub T);

impl<S, T> FromRequest<S> for Form<T>
where
    S: Send + Sync,
    T: FromPairs + Send,
{
    type Rejection = Rejection;

    async fn from_request(req: Request, _: &S) -> Result<Self, Rejection> {
        T::from_pairs(&parse_pairs(&req.body))
            .map(Form)
            .map_err(|e| {
                Rejection::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    format!("bad form: {e}"),
                )
            })
    }
}
