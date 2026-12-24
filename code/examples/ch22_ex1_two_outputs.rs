// harness: run
//! Exercise 1: one kind of request, two outputs.
//!
//! Run with: `cargo run --example ch22_ex1_two_outputs`

use tupled::{Context, Endpoint, FromContext, bind};

struct Request {
    user: &'static str,
}

// ANCHOR: solution
/// The same request, answered with a text.
struct Page<'a>(&'a Request);
impl Context for Page<'_> {
    type Output = String;
}

/// The same request, answered with a decision.
struct Check<'a>(&'a Request);
impl Context for Check<'_> {
    type Output = bool;
}

/// What the two contexts have in common.
trait HasRequest {
    fn request(&self) -> &Request;
}
impl HasRequest for Page<'_> {
    fn request(&self) -> &Request {
        self.0
    }
}
impl HasRequest for Check<'_> {
    fn request(&self) -> &Request {
        self.0
    }
}

struct User(String);

/// One extractor for every context that has a request.
impl<C: Context + HasRequest> FromContext<C> for User {
    fn from_context(ctx: &mut C) -> Result<Self, C::Output> {
        Ok(User(ctx.request().user.to_string()))
    }
}

fn main() {
    let request = Request { user: "ada" };
    let page = bind(|User(user): User| format!("hello, {user}"));
    let check = bind(|User(user): User| user == "ada");
    println!("{}", page.call(&mut Page(&request)));
    println!("{}", check.call(&mut Check(&request)));
}
// ANCHOR_END: solution
