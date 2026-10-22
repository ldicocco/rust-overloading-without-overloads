// harness: compile-fail E0592
//! Two methods with the same name in one inherent impl block.

pub struct Rect {
    pub w: f64,
    pub h: f64,
}

// ANCHOR: scale
impl Rect {
    pub fn scale(&mut self, k: f64) {
        self.w *= k;
        self.h *= k;
    }

    pub fn scale(&mut self, kw: f64, kh: f64) {
        self.w *= kw;
        self.h *= kh;
    }
}
// ANCHOR_END: scale
