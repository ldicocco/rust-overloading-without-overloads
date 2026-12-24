// harness: compile-fail "return" extern=tupled
//! A clause cannot return a borrow of the receiver without naming it.
use tupled::overloads;

// ANCHOR: clauses
pub struct Words(Vec<String>);

#[overloads]
impl Words {
    pub fn get(&self) -> &str {
        &self.0[0]
    }
    pub fn get(&self, index: usize) -> &str {
        &self.0[index]
    }
}
// ANCHOR_END: clauses
