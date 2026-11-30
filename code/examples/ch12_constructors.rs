// harness: run
//! Overloaded constructors: `#[overloads]` on associated functions (no
//! receiver), including a generic clause.
//!
//! Run with: `cargo run --example ch12_constructors`

use overload_lab::{ov, overloads};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
}

// ANCHOR: constructors
#[overloads]
impl Color {
    /// Black.
    fn new() -> Color {
        Color { r: 0, g: 0, b: 0 }
    }

    /// A shade of gray.
    fn new(level: u8) -> Color {
        Color {
            r: level,
            g: level,
            b: level,
        }
    }

    /// Red, green and blue.
    fn new(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b }
    }

    /// `#rrggbb`. Panics on malformed input (this is an example).
    fn new(hex: &str) -> Color {
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap();
        Color {
            r: byte(1),
            g: byte(3),
            b: byte(5),
        }
    }

    /// The average of any number of colors: a generic clause.
    fn new<const N: usize>(colors: [Color; N]) -> Color {
        let avg = |f: fn(&Color) -> u8| {
            let sum: usize = colors.iter().map(|c| usize::from(f(c))).sum();
            u8::try_from(sum / N).expect("an average of bytes fits in a byte")
        };
        Color {
            r: avg(|c| c.r),
            g: avg(|c| c.g),
            b: avg(|c| c.b),
        }
    }
}
// ANCHOR_END: constructors

fn main() {
    // ANCHOR: calls
    let black = Color::new(());
    let gray = ov!(Color::new(128));
    let orange = ov!(Color::new(255, 136, 0));
    let teal = ov!(Color::new("#008080"));
    let mix = ov!(Color::new([orange, teal]));
    for c in [black, gray, orange, teal, mix] {
        println!("{c:?}");
    }
    // ANCHOR_END: calls
}
