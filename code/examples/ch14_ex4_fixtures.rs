// harness: run
//! Exercise 4: test fixtures. A test function asks for what it needs; each
//! fixture is built fresh for every test, and can depend on another fixture.
//!
//! Run with: `cargo run --example ch14_ex4_fixtures`

use overload_lab::extractor_framework;

// ANCHOR: solution
/// The context: a log of the fixtures built for the current test.
#[derive(Default)]
pub struct TestCtx {
    built: Vec<&'static str>,
}

/// The output: pass or fail.
pub type Verdict = Result<(), String>;

extractor_framework! {
    context   = TestCtx;
    output    = Verdict;
    extractor = Fixture;
    handler   = TestFn;
}

pub struct TempDir(String);

impl Fixture for TempDir {
    fn extract(ctx: &mut TestCtx) -> Result<Self, Verdict> {
        ctx.built.push("TempDir");
        Ok(TempDir("/tmp/test-1".to_string()))
    }
}

/// A fixture built from another fixture.
pub struct Database(String);

impl Fixture for Database {
    fn extract(ctx: &mut TestCtx) -> Result<Self, Verdict> {
        let TempDir(dir) = TempDir::extract(ctx)?;
        ctx.built.push("Database");
        Ok(Database(format!("{dir}/db.sqlite")))
    }
}

fn run_test<T, H: TestFn<T>>(name: &str, test: H) {
    let mut ctx = TestCtx::default();
    let verdict = test.call(&mut ctx);
    println!("{name}: {verdict:?} (built: {})", ctx.built.join(", "));
}
// ANCHOR_END: solution

fn main() {
    run_test("no fixtures", || Ok(()));
    run_test("uses a dir", |TempDir(d): TempDir| {
        if d.starts_with("/tmp") {
            Ok(())
        } else {
            Err(d)
        }
    });
    run_test("uses a database", |Database(path): Database| {
        Err::<(), _>(format!("cannot open {path}"))
    });
}
