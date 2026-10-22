// harness: run
//! Domain 2: a job queue. Guard extractors carry policies (a retry limit, a
//! deadline) as types: they hold no data and exist to stop a handler early.
//!
//! Run with: `cargo run --example ch14_jobs`

use overload_lab::extractor_framework;
use std::collections::{BTreeMap, VecDeque};
use std::fmt::Display;
use std::str::FromStr;

// ANCHOR: context
/// The context: one job as the queue hands it to a worker.
pub struct Job {
    pub kind: String,
    pub payload: String,
    pub attempt: u32,
    pub now: u32,
    pub deadline: u32,
}

/// The output: what the queue does next with the job.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Done(String),
    Retry(String),
    Fatal(String),
}

impl From<String> for Outcome {
    fn from(s: String) -> Outcome {
        Outcome::Done(s)
    }
}

/// `Err` asks for a retry: the failure may be temporary.
impl<T: Into<Outcome>, E: Display> From<Result<T, E>> for Outcome {
    fn from(result: Result<T, E>) -> Outcome {
        match result {
            Ok(t) => t.into(),
            Err(e) => Outcome::Retry(e.to_string()),
        }
    }
}

extractor_framework! {
    context   = Job;
    output    = Outcome;
    extractor = FromJob;
    handler   = JobHandler;
}
// ANCHOR_END: context

// ANCHOR: extractors
/// The payload, parsed. A payload that does not parse never will: fatal.
pub struct Payload<T>(pub T);

impl<T: FromStr> FromJob for Payload<T>
where
    T::Err: Display,
{
    fn extract(job: &mut Job) -> Result<Self, Outcome> {
        job.payload
            .parse()
            .map(Payload)
            .map_err(|e: T::Err| Outcome::Fatal(format!("bad payload: {e}")))
    }
}

pub struct Attempt(pub u32);

impl FromJob for Attempt {
    fn extract(job: &mut Job) -> Result<Self, Outcome> {
        Ok(Attempt(job.attempt))
    }
}

/// Guard: give up after three attempts.
pub struct AtMostThreeAttempts;

impl FromJob for AtMostThreeAttempts {
    fn extract(job: &mut Job) -> Result<Self, Outcome> {
        if job.attempt > 3 {
            return Err(Outcome::Fatal("giving up after 3 attempts".into()));
        }
        Ok(AtMostThreeAttempts)
    }
}

/// Guard: do not start a job whose deadline has passed.
pub struct BeforeDeadline;

impl FromJob for BeforeDeadline {
    fn extract(job: &mut Job) -> Result<Self, Outcome> {
        if job.now > job.deadline {
            return Err(Outcome::Fatal(format!("missed deadline {}", job.deadline)));
        }
        Ok(BeforeDeadline)
    }
}
// ANCHOR_END: extractors

// ANCHOR: handlers
/// Fails on the first two attempts, as a flaky service would.
fn square(
    _: AtMostThreeAttempts,
    Attempt(a): Attempt,
    Payload(n): Payload<u64>,
) -> Result<String, String> {
    if a < 3 {
        return Err(format!("service unavailable (attempt {a})"));
    }
    Ok(format!("{n}² = {}", n * n))
}

/// Never succeeds: shows the retry guard.
fn always_busy(_: AtMostThreeAttempts) -> Result<String, &'static str> {
    Err("busy")
}

fn greet(_: BeforeDeadline, Payload(name): Payload<String>) -> String {
    format!("hello, {name}")
}
// ANCHOR_END: handlers

// ANCHOR: queue
fn main() {
    let mut workers: BTreeMap<&str, Box<dyn Fn(&mut Job) -> Outcome>> = BTreeMap::new();
    workers.insert("square", square.into_boxed());
    workers.insert("busy", always_busy.into_boxed());
    workers.insert("greet", greet.into_boxed());

    let jobs = [
        ("square", "12", 10),
        ("square", "x", 10),
        ("busy", "", 10),
        ("greet", "Ada", 5),
        ("greet", "Bob", 2),
    ];
    let mut queue: VecDeque<Job> = jobs
        .into_iter()
        .map(|(kind, payload, deadline)| Job {
            kind: kind.to_string(),
            payload: payload.to_string(),
            attempt: 1,
            now: 0,
            deadline,
        })
        .collect();

    let mut clock = 0;
    while let Some(mut job) = queue.pop_front() {
        job.now = clock;
        clock += 1;
        let outcome = workers[job.kind.as_str()](&mut job);
        println!("t={} {} #{}: {outcome:?}", job.now, job.kind, job.attempt);
        if let Outcome::Retry(_) = outcome {
            job.attempt += 1;
            queue.push_back(job);
        }
    }
}
// ANCHOR_END: queue
