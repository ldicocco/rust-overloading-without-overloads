// harness: compile-fail E0283
//! Exercise 3.4: with two impls that a bare `None` could satisfy, inference by
//! unique candidate has nothing to go on.

// ANCHOR: impls
pub trait IntoPort {
    fn into_port(self) -> Option<u16>;
}

impl IntoPort for Option<u16> {
    fn into_port(self) -> Option<u16> {
        self
    }
}

/// The extra impl: an `Option` of an `Option`.
impl IntoPort for Option<Option<u16>> {
    fn into_port(self) -> Option<u16> {
        self.flatten()
    }
}
// ANCHOR_END: impls

pub fn connect(port: impl IntoPort) -> String {
    format!("port {:?}", port.into_port())
}

// ANCHOR: caller
pub fn caller() -> String {
    connect(None)
}
// ANCHOR_END: caller
