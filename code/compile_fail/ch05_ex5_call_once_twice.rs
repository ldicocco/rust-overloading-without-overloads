// harness: compile-fail E0382
//! Exercise 5: a closure that moves a capture out can run only once.
// ANCHOR: caller
pub fn caller() -> usize {
    let greeting = String::from("hello");
    let consume = move || greeting;
    let first = consume();
    let second = consume();
    first.len() + second.len()
}
// ANCHOR_END: caller
