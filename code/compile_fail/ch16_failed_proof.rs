// harness: compile-fail E0277
//! There is no rule for `f64`, so the search for a proof of
//! `Vec<(i32, f64)>: Show` fails at one leaf, and the diagnostic walks the path
//! from the root of the search to that leaf.

pub trait Show {
    fn show(&self) -> String;
}

// ANCHOR: rules
impl Show for i32 {
    fn show(&self) -> String {
        self.to_string()
    }
}

impl<T: Show> Show for Vec<T> {
    fn show(&self) -> String {
        let items: Vec<String> = self.iter().map(Show::show).collect();
        format!("[{}]", items.join(", "))
    }
}

impl<A: Show, B: Show> Show for (A, B) {
    fn show(&self) -> String {
        format!("({}, {})", self.0.show(), self.1.show())
    }
}
// ANCHOR_END: rules

// ANCHOR: caller
fn print<T: Show>(value: &T) -> String {
    value.show()
}

pub fn caller() -> String {
    print(&vec![(1, 2.5)])
}
// ANCHOR_END: caller
