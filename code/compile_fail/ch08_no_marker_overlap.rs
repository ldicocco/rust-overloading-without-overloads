// harness: compile-fail E0119
//! axum's two extractor traits without the marker parameter: the blanket impl
//! for parts extractors overlaps every body extractor, because another crate
//! could make `String` a parts extractor for its own state type.
pub struct Parts;
pub struct Request {
    pub body: String,
}

pub trait FromRequestParts<S>: Sized {
    fn from_request_parts(parts: &mut Parts, state: &S) -> Option<Self>;
}

// ANCHOR: impls
pub trait FromRequest<S>: Sized {
    fn from_request(req: Request, state: &S) -> Option<Self>;
}

/// Every parts extractor can also come last.
impl<S, T: FromRequestParts<S>> FromRequest<S> for T {
    fn from_request(_req: Request, state: &S) -> Option<T> {
        T::from_request_parts(&mut Parts, state)
    }
}

/// The body as a string.
impl<S> FromRequest<S> for String {
    fn from_request(req: Request, _: &S) -> Option<String> {
        Some(req.body)
    }
}
// ANCHOR_END: impls
