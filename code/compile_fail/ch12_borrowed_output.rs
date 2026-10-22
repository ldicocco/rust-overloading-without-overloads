// harness: compile-fail "missing lifetime in associated type" extern=overload_lab
//! A clause that returns a borrow of `self`: the generated associated type
//! `Output` cannot name the lifetime of `&self`.

use overload_lab::overloads;

pub struct Doc {
    title: String,
    lines: Vec<String>,
}

// ANCHOR: impl_block
#[overloads]
impl Doc {
    pub fn get(&self) -> &str {
        &self.title
    }

    pub fn get(&self, line: usize) -> &str {
        &self.lines[line]
    }
}
// ANCHOR_END: impl_block
