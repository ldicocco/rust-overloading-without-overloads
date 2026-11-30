// harness: run
//! Exercise 17.2: independent extractions can report every error at once;
//! sequential ones stop at the first.
//!
//! Run with: `cargo run --example ch17_ex2_all_errors`

struct Req {
    headers: Vec<(&'static str, &'static str)>,
}

impl Req {
    fn header(&self, name: &str) -> Result<&'static str, String> {
        self.headers
            .iter()
            .find_map(|&(k, v)| (k == name).then_some(v))
            .ok_or_else(|| format!("missing {name}"))
    }
}

/// Extractors that only read the request: they cannot depend on each other.
trait FromReq: Sized {
    fn from_req(req: &Req) -> Result<Self, String>;
}

struct User(&'static str);
struct Lang(&'static str);

impl FromReq for User {
    fn from_req(req: &Req) -> Result<Self, String> {
        req.header("user").map(User)
    }
}

impl FromReq for Lang {
    fn from_req(req: &Req) -> Result<Self, String> {
        req.header("lang").map(Lang)
    }
}

// ANCHOR: solution
/// Sequential: the first error ends the extraction (`?`).
fn sequential<A: FromReq, B: FromReq>(req: &Req) -> Result<(A, B), Vec<String>> {
    let a = A::from_req(req).map_err(|e| vec![e])?;
    let b = B::from_req(req).map_err(|e| vec![e])?;
    Ok((a, b))
}

/// Independent: run both, then combine; keep every error.
fn all_errors<A: FromReq, B: FromReq>(req: &Req) -> Result<(A, B), Vec<String>> {
    match (A::from_req(req), B::from_req(req)) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        (a, b) => Err(a.err().into_iter().chain(b.err()).collect()),
    }
}
// ANCHOR_END: solution

fn show(result: Result<(User, Lang), Vec<String>>) -> String {
    match result {
        Ok((User(u), Lang(l))) => format!("ok: {u} speaks {l}"),
        Err(errors) => format!("errors: {}", errors.join(", ")),
    }
}

fn main() {
    let empty = Req { headers: vec![] };
    let full = Req {
        headers: vec![("user", "ada"), ("lang", "en")],
    };
    println!("sequential, empty: {}", show(sequential(&empty)));
    println!("all errors, empty: {}", show(all_errors(&empty)));
    println!("all errors, full:  {}", show(all_errors(&full)));
}
