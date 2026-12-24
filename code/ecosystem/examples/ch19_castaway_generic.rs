// harness: run
//! `match_type!` (castaway 0.2.4): a generic function that treats some concrete
//! types specially. It works where autoref specialization does not, and it
//! cannot do what autoref specialization does.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch19_castaway_generic`

use castaway::{cast, match_type};
use std::fmt::Debug;

// ANCHOR: describe
fn describe<T: Debug + 'static>(value: T) -> String {
    match_type!(value, {
        u8 as byte => format!("the byte {byte:#04x}"),
        String as text => format!("the text {text}"),
        other => format!("something else: {other:?}"),
    })
}
// ANCHOR_END: describe

// ANCHOR: fast_path
/// Join anything printable; when the items are already strings, borrow them.
fn total_len<T: ToString + 'static>(items: &[T]) -> (usize, &'static str) {
    match cast!(items, &[String]) {
        Ok(strings) => (strings.iter().map(String::len).sum(), "borrowed"),
        Err(items) => (
            items.iter().map(|item| item.to_string().len()).sum(),
            "converted",
        ),
    }
}
// ANCHOR_END: fast_path

fn main() {
    // ANCHOR: calls
    println!("{}", describe(10_u8));
    println!("{}", describe(String::from("ten")));
    println!("{}", describe(10_u16));
    println!("{:?}", total_len(&["ab".to_string(), "cde".to_string()]));
    println!("{:?}", total_len(&[10, 200]));
    // ANCHOR_END: calls
}
