//! A command table in a `static`, for a program without a heap. A counting
//! allocator shows that nothing is allocated.
//!
//! Run with: `cargo run --example no_alloc --no-default-features`

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use tupled::{Context, Endpoint, FromContext, bind};

// ANCHOR: device
/// A command as it arrives from a serial line: four bytes, read in order.
struct Frame {
    bytes: [u8; 4],
    next: usize,
}

/// What the device has to do.
#[derive(Clone, Copy)]
enum Action {
    Nothing,
    Led(bool),
    Pwm { channel: u8, duty: u8 },
    Reject(&'static str),
}

impl Context for Frame {
    type Output = Action;
}

struct Byte(u8);

impl FromContext<Frame> for Byte {
    fn from_context(frame: &mut Frame) -> Result<Self, Action> {
        let byte = frame
            .bytes
            .get(frame.next)
            .ok_or(Action::Reject("too short"))?;
        frame.next += 1;
        Ok(Byte(*byte))
    }
}

/// A PWM channel that exists.
struct Channel(u8);

impl FromContext<Frame> for Channel {
    fn from_context(frame: &mut Frame) -> Result<Self, Action> {
        match Byte::from_context(frame)? {
            Byte(channel @ 0..=3) => Ok(Channel(channel)),
            _ => Err(Action::Reject("no such channel")),
        }
    }
}
// ANCHOR_END: device

// ANCHOR: table
fn nothing() -> Action {
    Action::Nothing
}
fn led(Byte(on): Byte) -> Action {
    Action::Led(on != 0)
}
fn pwm(Channel(channel): Channel, Byte(duty): Byte) -> Action {
    Action::Pwm { channel, duty }
}

type Command = &'static (dyn Endpoint<Frame> + Sync);

/// The handlers, by the first byte of a frame.
static COMMANDS: [Command; 3] = [&bind(nothing), &bind(led), &bind(pwm)];

fn execute(bytes: [u8; 4]) -> Action {
    match COMMANDS.get(usize::from(bytes[0])) {
        Some(command) => command.call(&mut Frame { bytes, next: 1 }),
        None => Action::Reject("unknown command"),
    }
}
// ANCHOR_END: table

// ANCHOR: allocator
/// The system allocator, with a counter.
struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is forwarded to the system allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;
// ANCHOR_END: allocator

fn main() {
    // ANCHOR: main
    let frames = [
        [0, 0, 0, 0],
        [1, 1, 0, 0],
        [2, 3, 128, 0],
        [2, 9, 128, 0],
        [7, 0, 0, 0],
    ];

    let before = ALLOCATIONS.load(Ordering::Relaxed);
    let actions = frames.map(execute);
    let after = ALLOCATIONS.load(Ordering::Relaxed);

    for (frame, action) in frames.iter().zip(actions) {
        let action = match action {
            Action::Nothing => "nothing".to_string(),
            Action::Led(on) => format!("led on: {on}"),
            Action::Pwm { channel, duty } => format!("channel {channel} at {duty}/255"),
            Action::Reject(why) => format!("rejected: {why}"),
        };
        println!("{frame:?} -> {action}");
    }
    println!("allocations while executing: {}", after - before);
    // ANCHOR_END: main
}
