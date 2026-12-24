// harness: run
//! One callback, two generators: `all_tuples!` of the book and of
//! variadics_please 2.0.0 take the same input and produce the same impls.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_all_tuples`

use std::fmt::Debug;

// ANCHOR: callback
macro_rules! impl_list_items {
    ($($T:ident),*) => {
        impl<$($T: Debug),*> ListItems for ($($T,)*) {
            #[allow(non_snake_case)]
            fn list_items(&self) -> Vec<String> {
                let ($($T,)*) = self;
                vec![$(format!("{:?}", $T)),*]
            }
        }
    };
}
// ANCHOR_END: callback

// ANCHOR: generators
mod book {
    use super::Debug;
    pub trait ListItems {
        fn list_items(&self) -> Vec<String>;
    }
    overload_lab::all_tuples!(impl_list_items, 1, 15, T);
}

mod ecosystem {
    use super::Debug;
    pub trait ListItems {
        fn list_items(&self) -> Vec<String>;
    }
    variadics_please::all_tuples!(impl_list_items, 1, 15, T);
}
// ANCHOR_END: generators

fn main() {
    // ANCHOR: calls
    let tuple = (1, "two", 3.0, '4');
    println!("{:?}", book::ListItems::list_items(&tuple));
    println!("{:?}", ecosystem::ListItems::list_items(&tuple));
    // ANCHOR_END: calls
}
