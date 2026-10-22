// harness: compile-fail E0201
//! Two methods with the same name in one trait impl: a trait has one `scale`,
//! and an impl must provide it exactly once.

pub struct Rect {
    pub w: f64,
    pub h: f64,
}

pub trait Scale {
    fn scale(&mut self, k: f64);
}

// ANCHOR: scale
impl Scale for Rect {
    fn scale(&mut self, k: f64) {
        self.w *= k;
        self.h *= k;
    }

    fn scale(&mut self, kw: f64, kh: f64) {
        self.w *= kw;
        self.h *= kh;
    }
}
// ANCHOR_END: scale
