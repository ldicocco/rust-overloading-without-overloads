// harness: compile-fail E0525
//! A closure that changes its captures implements `FnMut`, not `Fn`.
fn call_twice<F: Fn() -> u32>(f: F) -> u32 {
    f() + f()
}

// ANCHOR: caller
pub fn caller() -> u32 {
    let mut count = 0;
    let counter = || {
        count += 1;
        count
    };
    call_twice(counter)
}
// ANCHOR_END: caller
