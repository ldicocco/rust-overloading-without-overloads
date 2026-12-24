// harness: compile-fail E0308 cfg=compact
//! A feature that changes a type instead of adding something. The program compiles
//! without the feature and is rejected with it.

// ANCHOR: library
/// Stands for a library with a feature `compact`.
pub mod library {
    #[cfg(not(compact))]
    pub type Id = u64;
    #[cfg(compact)]
    pub type Id = u16;

    pub fn first() -> Id {
        1
    }
}

/// Stands for a crate that was written and tested without the feature.
pub fn caller() -> u64 {
    library::first()
}
// ANCHOR_END: library
