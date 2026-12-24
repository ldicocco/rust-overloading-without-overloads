// harness: compile-fail E0277 extern=tupled
//! Exercise 2: a handler that asks for a `&str`.
use tupled::{Context, FromContext, bind};

pub struct Line(String);
impl Context for Line {
    type Output = usize;
}

// ANCHOR: code
struct Text(String);
impl FromContext<Line> for Text {
    fn from_context(line: &mut Line) -> Result<Self, usize> {
        Ok(Text(line.0.clone()))
    }
}

pub fn caller() {
    bind::<Line, _, _>(|text: &'static str| text.len());
}
// ANCHOR_END: code
