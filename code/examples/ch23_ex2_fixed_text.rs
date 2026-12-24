// harness: run
//! Exercise 2: an output that holds text, without a heap.
//!
//! Run with: `cargo run --example ch23_ex2_fixed_text`

use core::fmt::{self, Write};

use tupled::{Context, Endpoint, FromContext, bind};

// ANCHOR: solution
/// Up to 16 bytes of text. What does not fit is cut off.
#[derive(Default)]
struct Text {
    bytes: [u8; 16],
    len: usize,
}

impl Text {
    fn as_str(&self) -> &str {
        str::from_utf8(&self.bytes[..self.len]).unwrap_or_default()
    }
}

impl Write for Text {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            let end = self.len + c.len_utf8();
            let place = self.bytes.get_mut(self.len..end).ok_or(fmt::Error)?;
            c.encode_utf8(place);
            self.len = end;
        }
        Ok(())
    }
}

/// Everything that can be displayed converts into the output.
impl<T: fmt::Display> From<T> for Text {
    fn from(value: T) -> Self {
        let mut text = Text::default();
        // An error means that the text is full, which is what we want.
        let _ = write!(text, "{value}");
        text
    }
}

struct Reading(i32);
impl Context for Reading {
    type Output = Text;
}
impl FromContext<Reading> for i32 {
    fn from_context(reading: &mut Reading) -> Result<Self, Text> {
        Ok(reading.0)
    }
}

static SCREENS: [&(dyn Endpoint<Reading> + Sync); 3] = [
    &bind(|n: i32| n),
    &bind(|n: i32| if n > 30 { "too warm" } else { "fine" }),
    &bind(|| "a text of more than 16 bytes"),
];
// ANCHOR_END: solution

fn main() {
    for screen in SCREENS {
        println!("{}", screen.call(&mut Reading(31)).as_str());
    }
}
