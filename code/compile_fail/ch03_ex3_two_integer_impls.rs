// harness: compile-fail E0277
//! Exercise 3.3: with impls for two integer types, an unsuffixed literal no
//! longer has a unique candidate, and it falls back to `i32`.

pub trait IntoEndpoint {
    fn port(self) -> u16;
}

// ANCHOR: impls
impl IntoEndpoint for u16 {
    fn port(self) -> u16 {
        self
    }
}

impl IntoEndpoint for u32 {
    fn port(self) -> u16 {
        u16::try_from(self).unwrap_or(0)
    }
}
// ANCHOR_END: impls

pub fn connect(target: impl IntoEndpoint) -> u16 {
    target.port()
}

// ANCHOR: caller
pub fn caller() -> u16 {
    connect(3000)
}
// ANCHOR_END: caller
