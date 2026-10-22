// harness: compile-fail E0034
//! Two traits may give a type two methods with the same name, but a call that
//! does not say which one is ambiguous.

pub struct Report {
    pub title: String,
}

// ANCHOR: traits
pub trait Summary {
    fn render(&self) -> String;
}

pub trait Html {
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
// ANCHOR_END: traits

// ANCHOR: caller
pub fn caller(report: &Report) -> String {
    report.render()
}
// ANCHOR_END: caller
