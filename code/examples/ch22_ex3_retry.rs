// harness: run
//! Exercise 3: an endpoint that wraps another one.
//!
//! Run with: `cargo run --example ch22_ex3_retry`

use tupled::{Context, Endpoint, bind};

struct Job {
    attempt: u32,
}
impl Context for Job {
    type Output = Result<String, String>;
}

// ANCHOR: solution
/// Calls `endpoint` up to `times` times, until it succeeds.
struct Retry<E> {
    endpoint: E,
    times: u32,
}

impl<E: Endpoint<Job>> Endpoint<Job> for Retry<E> {
    fn call(&self, job: &mut Job) -> Result<String, String> {
        let mut last = Err("never tried".to_string());
        for attempt in 1..=self.times {
            job.attempt = attempt;
            last = self.endpoint.call(job);
            if last.is_ok() {
                break;
            }
        }
        last
    }
}
// ANCHOR_END: solution

struct Attempt(u32);
impl tupled::FromContext<Job> for Attempt {
    fn from_context(job: &mut Job) -> Result<Self, Result<String, String>> {
        Ok(Attempt(job.attempt))
    }
}

fn main() {
    // ANCHOR: main
    let flaky = |Attempt(n): Attempt| match n {
        3 => Ok(format!("done at attempt {n}")),
        _ => Err(format!("attempt {n} failed")),
    };
    static NEVER: &(dyn Endpoint<Job> + Sync) = &Retry {
        endpoint: bind(|| Err::<String, _>("no".to_string())),
        times: 2,
    };
    for times in [2, 3] {
        let retry = Retry {
            endpoint: bind(flaky),
            times,
        };
        println!("{:?}", retry.call(&mut Job { attempt: 0 }));
    }
    println!("{:?}", NEVER.call(&mut Job { attempt: 0 }));
    // ANCHOR_END: main
}
