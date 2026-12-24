// harness: compile-fail E0183 E0658
//! Implementing `Fn` by hand is unstable, also when a macro writes the impl.

// ANCHOR: macro_rules
macro_rules! callable {
    ($Set:ident, |$($arg:ident: $ty:ty),*| -> $ret:ty $body:block) => {
        impl FnOnce<($($ty,)*)> for $Set {
            type Output = $ret;
            extern "rust-call" fn call_once(self, ($($arg,)*): ($($ty,)*)) -> $ret $body
        }
    };
}

pub struct Area;
callable!(Area, |side: f64| -> f64 { side * side });
// ANCHOR_END: macro_rules
