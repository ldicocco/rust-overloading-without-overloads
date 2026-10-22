// harness: run
//! Exercise 1.3: an inherent method and two trait methods with the same name.
//!
//! Run with: `cargo run --example ch01_ex3_inherent_first`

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

// ANCHOR: solution
impl Report {
    fn render(&self) -> String {
        format!("[inherent] {}", self.title)
    }
}

fn main() {
    let report = Report {
        title: "Q3".to_string(),
    };
    println!("{}", report.render()); // no ambiguity: the inherent method wins
    println!("{}", Html::render(&report)); // the traits' methods are still reachable
    println!("{}", Summary::render(&report));
}
// ANCHOR_END: solution
