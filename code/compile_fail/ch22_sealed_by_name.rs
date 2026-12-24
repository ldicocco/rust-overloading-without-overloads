// harness: compile-fail E0603 extern=tupled
//! Writing the hidden method needs a type with a private name.
use tupled::Function;

// ANCHOR: implementation
pub struct Mine;

impl Function<()> for Mine {
    type Output = u8;
    fn call_with(&self, _: ()) -> u8 {
        0
    }
    fn __seal(&self) -> tupled::private::Seal {
        loop {}
    }
}
// ANCHOR_END: implementation
