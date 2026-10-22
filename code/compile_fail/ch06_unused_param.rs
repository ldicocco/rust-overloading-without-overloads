// harness: compile-fail E0392
//! A struct that remembers a handler's tag must mention the tag in a field.
// ANCHOR: struct
pub struct Registered<H, T> {
    handler: H,
}
// ANCHOR_END: struct
