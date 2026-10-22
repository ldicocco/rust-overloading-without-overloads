// harness: run
//! What a trait bound is at run time: a dictionary of functions that the caller
//! passes and the compiler normally removes.
//!
//! Run with: `cargo run --example ch16_dictionary_passing`

use std::any::Any;
use std::mem::size_of;

// ANCHOR: trait
pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

pub struct Circle(pub f64);
pub struct Square(pub f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0 // a rough pi keeps the output short
    }
    fn name(&self) -> String {
        "circle".to_string()
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn name(&self) -> String {
        "square".to_string()
    }
}

/// Generic code: works for every `T` that has a `Shape` impl.
fn describe<T: Shape>(shape: &T) -> String {
    format!("{} of area {}", shape.name(), shape.area())
}
// ANCHOR_END: trait

// ANCHOR: dictionary
/// The impl, written out as a value: one function pointer per method.
pub struct ShapeDict<T> {
    area: fn(&T) -> f64,
    name: fn(&T) -> String,
}

/// The dictionaries of the two impls above.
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

/// `describe`, with the bound replaced by an explicit argument.
fn describe_explicit<T>(dict: &ShapeDict<T>, shape: &T) -> String {
    format!("{} of area {}", (dict.name)(shape), (dict.area)(shape))
}
// ANCHOR_END: dictionary

// ANCHOR: constructor
/// `impl<T: Shape> Shape for Vec<T>` would be a *function from dictionaries to
/// dictionaries*: given the dictionary for `T`, build the one for `Vec<T>`.
/// Here the result holds the dictionary for `T` and uses it on every element.
pub struct VecShapeDict<'d, T> {
    item: &'d ShapeDict<T>,
}

impl<T> VecShapeDict<'_, T> {
    fn area(&self, shapes: &[T]) -> f64 {
        shapes.iter().map(|s| (self.item.area)(s)).sum()
    }
}

fn vec_dict<T>(item: &ShapeDict<T>) -> VecShapeDict<'_, T> {
    VecShapeDict { item }
}
// ANCHOR_END: constructor

// ANCHOR: erase
/// Erasure keeps one entry of the dictionary: a function pointer created here,
/// where `T: Shape` is known, that no longer mentions `T` in its type.
type Erased = (Box<dyn Any>, fn(&dyn Any) -> String);

fn erase<T: Shape + 'static>(shape: T) -> Erased {
    let show: fn(&dyn Any) -> String = |any| describe(any.downcast_ref::<T>().unwrap());
    (Box::new(shape), show)
}
// ANCHOR_END: erase

fn main() {
    // ANCHOR: main
    // 1. A bound, and the same thing with the dictionary passed by hand.
    println!("{}", describe(&Circle(1.0)));
    println!("{}", describe_explicit(&circle_dict(), &Circle(1.0)));
    println!("{}", describe_explicit(&square_dict(), &Square(2.0)));

    // 2. A dictionary built from another one.
    let squares = vec![Square(1.0), Square(2.0), Square(3.0)];
    println!("total area {}", vec_dict(&square_dict()).area(&squares));

    // 3. Static dispatch needs no dictionary at run time; `dyn` carries one.
    println!("size of &Circle:    {} bytes", size_of::<&Circle>());
    println!("size of &dyn Shape: {} bytes", size_of::<&dyn Shape>());

    // 4. Erasure: values of different types, each with its own function pointer.
    let erased: Vec<Erased> = vec![erase(Circle(2.0)), erase(Square(5.0))];
    for (value, show) in &erased {
        println!("{}", show(value.as_ref()));
    }
    // ANCHOR_END: main
}
