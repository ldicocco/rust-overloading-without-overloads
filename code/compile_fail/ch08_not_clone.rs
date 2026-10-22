// harness: compile-fail E0277 extern=mini_axum
//! A handler must be `Clone`, and a closure is `Clone` only if what it captures
//! is.
use mini_axum::{Router, get};

// ANCHOR: bad
pub struct Template(String);

impl Template {
    fn render(&self) -> String {
        self.0.replace("{name}", "world")
    }
}

pub fn app() -> Router {
    let template = Template("hello, {name}".to_string());
    Router::new().route("/", get(move || async move { template.render() }))
}
// ANCHOR_END: bad
