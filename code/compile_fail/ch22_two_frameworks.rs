// harness: compile-fail E0277 extern=overload_lab
//! Two crates that generate the traits have two unrelated `FromCtx` traits.
use overload_lab::extractor_framework;

pub struct Ctx;

// ANCHOR: two
/// Stands for a crate of ready-made extractors.
pub mod extractors {
    overload_lab::extractor_framework! {
        context = crate::Ctx; output = String; extractor = FromCtx; handler = CtxHandler;
    }
    pub struct Name(pub String);
    impl FromCtx for Name {
        fn extract(_: &mut crate::Ctx) -> Result<Self, String> {
            Ok(Name("ada".to_string()))
        }
    }
}

/// Stands for an application that has handlers.
extractor_framework! {
    context = Ctx; output = String; extractor = FromCtx; handler = CtxHandler;
}

pub fn register<T>(_handler: impl CtxHandler<T>) {}

pub fn caller() {
    register(|extractors::Name(name): extractors::Name| name);
}
// ANCHOR_END: two
