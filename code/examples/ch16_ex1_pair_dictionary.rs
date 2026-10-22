// harness: run
//! Exercise 16.1: the dictionary for a pair is built from the dictionaries of
//! its two components, the way `impl<A: Shape, B: Shape> Shape for (A, B)` would be.
//!
//! Run with: `cargo run --example ch16_ex1_pair_dictionary`

pub struct Circle(pub f64);
pub struct Square(pub f64);

pub struct ShapeDict<T> {
    area: fn(&T) -> f64,
    name: fn(&T) -> String,
}

fn circle_dict() -> ShapeDict<Circle> {
    ShapeDict {
        area: |c| 3.0 * c.0 * c.0,
        name: |_| "circle".to_string(),
    }
}

fn square_dict() -> ShapeDict<Square> {
    ShapeDict {
        area: |s| s.0 * s.0,
        name: |_| "square".to_string(),
    }
}

// ANCHOR: solution
/// The dictionary for `(A, B)`: it needs both component dictionaries, so it
/// holds them, and its methods call into them.
pub struct PairDict<'d, A, B> {
    first: &'d ShapeDict<A>,
    second: &'d ShapeDict<B>,
}

impl<A, B> PairDict<'_, A, B> {
    fn area(&self, pair: &(A, B)) -> f64 {
        (self.first.area)(&pair.0) + (self.second.area)(&pair.1)
    }
    fn name(&self, pair: &(A, B)) -> String {
        format!(
            "{} and {}",
            (self.first.name)(&pair.0),
            (self.second.name)(&pair.1)
        )
    }
}

/// The dictionary constructor: two dictionaries in, one out.
fn pair_dict<'d, A, B>(
    first: &'d ShapeDict<A>,
    second: &'d ShapeDict<B>,
) -> PairDict<'d, A, B> {
    PairDict { first, second }
}
// ANCHOR_END: solution

fn main() {
    let (circles, squares) = (circle_dict(), square_dict());
    let dict = pair_dict(&circles, &squares);
    let pair = (Circle(1.0), Square(2.0));
    println!("{} of total area {}", dict.name(&pair), dict.area(&pair));
}
