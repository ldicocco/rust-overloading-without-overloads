// harness: compile-fail E0308
//! A trait object fixes the signature: callbacks with different signatures
//! cannot share one `Vec`.
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

// ANCHOR: caller
pub fn caller() -> usize {
    let callbacks = vec![
        Box::new(shout) as Box<dyn Fn(&str) -> String>,
        Box::new(add) as Box<dyn Fn(i32, i32) -> i32>,
    ];
    callbacks.len()
}
// ANCHOR_END: caller
