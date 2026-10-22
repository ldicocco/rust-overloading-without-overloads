// harness: run
//! The one place where Rust lets one name mean two things: methods of two
//! different traits. A call must say which trait it means.
//!
//! Run with: `cargo run --example ch01_two_traits_same_name`

struct Report {
    title: String,
}

trait Summary {
    fn render(&self) -> String;
}

trait Html {
    fn render(&self) -> String;
}

impl Summary for Report {
    fn render(&self) -> String {
        format!("Report: {}", self.title)
    }
}

impl Html for Report {
    fn render(&self) -> String {
        format!("<h1>{}</h1>", self.title)
    }
}

fn main() {
    let report = Report {
        title: "Q3".to_string(),
    };

    // ANCHOR: qualified
    // Name the trait: the method is a function in the trait's namespace.
    println!("{}", Summary::render(&report));
    // Name the trait and the type: fully qualified syntax.
    println!("{}", <Report as Html>::render(&report));
    // ANCHOR_END: qualified

    // ANCHOR: generic
    // In generic code, the bound decides which `render` the call means.
    fn as_summary<T: Summary>(x: &T) -> String {
        x.render()
    }
    println!("{}", as_summary(&report));
    // ANCHOR_END: generic
}
