// harness: run
//! Exercise 9.3: in Actix's design, the order of the arguments decides who
//! sees the body. A compact version of `ch09_mini_actix` with a `BodyLen`
//! extractor that looks at the payload without taking it.
//!
//! Run with: `cargo run --example ch09_ex3_payload_order`

pub struct Payload(Option<String>);

/// Extraction here is synchronous: only the order of the calls matters.
pub trait FromRequest: Sized {
    fn from_request(payload: &mut Payload) -> Self;
}

pub struct Body(pub String);

impl FromRequest for Body {
    fn from_request(payload: &mut Payload) -> Self {
        Body(payload.0.take().unwrap_or_default())
    }
}

// ANCHOR: solution
/// The length of the body, if it is still there. It does not take it.
pub struct BodyLen(pub usize);

impl FromRequest for BodyLen {
    fn from_request(payload: &mut Payload) -> Self {
        BodyLen(payload.0.as_ref().map_or(0, String::len))
    }
}
// ANCHOR_END: solution

/// As in actix-web, the elements of a tuple are extracted left to right.
impl<A: FromRequest, B: FromRequest> FromRequest for (A, B) {
    fn from_request(payload: &mut Payload) -> Self {
        let a = A::from_request(payload);
        let b = B::from_request(payload);
        (a, b)
    }
}

fn extract<Args: FromRequest>(body: &str) -> Args {
    Args::from_request(&mut Payload(Some(body.to_string())))
}

fn main() {
    let (BodyLen(n), Body(body)) = extract::<(BodyLen, Body)>("hello");
    println!("(BodyLen, Body): length {n}, body {body:?}");
    let (Body(body), BodyLen(n)) = extract::<(Body, BodyLen)>("hello");
    println!("(Body, BodyLen): length {n}, body {body:?}");
}
