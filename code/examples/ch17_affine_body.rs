// harness: run
//! The body can be read once. Actix Web enforces it at run time: whoever comes
//! second finds the payload already taken.
//!
//! Run with: `cargo run --example ch17_affine_body`

// ANCHOR: payload
/// The request's body stream, as Actix Web hands it to extractors: through
/// `&mut`, so that the first body extractor can take it.
struct Payload(Option<String>);

impl Payload {
    /// Like `actix_http::Payload::take`: take the payload, leave nothing behind.
    fn take(&mut self) -> Option<String> {
        self.0.take()
    }
}

struct Headers(Vec<(String, String)>);

/// Actix-style extractors: shared access to the headers, `&mut` to the payload.
trait FromRequest: Sized {
    fn from_request(headers: &Headers, payload: &mut Payload) -> Self;
}

struct Body(String);

impl FromRequest for Body {
    fn from_request(_: &Headers, payload: &mut Payload) -> Body {
        Body(payload.take().unwrap_or_default())
    }
}

struct ContentType(String);

impl FromRequest for ContentType {
    fn from_request(headers: &Headers, _: &mut Payload) -> ContentType {
        let value = headers.0.iter().find(|(k, _)| k == "content-type");
        ContentType(value.map(|(_, v)| v.clone()).unwrap_or_default())
    }
}
// ANCHOR_END: payload

// ANCHOR: call
/// Extract two arguments, in order, and call the handler.
fn call2<A: FromRequest, B: FromRequest, R>(
    handler: impl Fn(A, B) -> R,
    body: &str,
) -> R {
    let headers = Headers(vec![("content-type".into(), "text/plain".into())]);
    let mut payload = Payload(Some(body.to_string()));
    let a = A::from_request(&headers, &mut payload);
    let b = B::from_request(&headers, &mut payload);
    handler(a, b)
}
// ANCHOR_END: call

fn main() {
    // ANCHOR: main
    // One body extractor: fine, in either position.
    let typed = call2(|ContentType(t), Body(b)| format!("{t}: {b:?}"), "hello");
    let body_first = call2(|Body(b), ContentType(t)| format!("{t}: {b:?}"), "hello");
    println!("{typed}");
    println!("{body_first}");

    // Two body extractors: the types allow it, and the second one gets nothing.
    let twice = call2(
        |Body(a), Body(b)| format!("first {a:?}, second {b:?}"),
        "hello",
    );
    println!("{twice}");
    // ANCHOR_END: main
}
