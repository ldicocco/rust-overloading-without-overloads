// harness: compile-fail E0046 extern=tupled
//! `Function` cannot be implemented outside its crate.
use tupled::Function;

// ANCHOR: implementation
pub struct Mine;

impl Function<()> for Mine {
    type Output = u8;
    fn call_with(&self, _: ()) -> u8 {
        0
    }
}
// ANCHOR_END: implementation
