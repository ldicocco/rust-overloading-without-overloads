// harness: compile-fail E0592
//! The same method name in two impl blocks of the same type: the blocks are
//! merged, so this is still one type with two items of one name.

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
}

impl Rect {
    pub fn scale(&mut self, kw: f64, kh: f64) {
        self.w *= kw;
        self.h *= kh;
    }
}
// ANCHOR_END: scale
