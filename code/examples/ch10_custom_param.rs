// harness: run
//! A system parameter written by hand: `Reader<T>` reads the messages that
//! arrived since the system last ran. Its state is a cursor; its access is the
//! access of the resource it reads.
//!
//! Run with: `cargo run --example ch10_custom_param`

use mini_bevy::{Access, Local, Res, ResMut, Schedule, SystemParam, World};

// ANCHOR: messages
/// A resource: every message ever sent, in order.
struct Messages<T>(Vec<T>);

/// A system parameter: the messages this system has not seen yet.
struct Reader<'w, 's, T: 'static> {
    messages: Res<'w, Messages<T>>,
    cursor: &'s mut usize,
}

impl<T: 'static> Reader<'_, '_, T> {
    fn read(&mut self) -> &[T] {
        let unread = &self.messages.0[*self.cursor..];
        *self.cursor = self.messages.0.len();
        unread
    }
}
// ANCHOR_END: messages

// ANCHOR: impl
impl<T: 'static> SystemParam for Reader<'_, '_, T> {
    // One cursor per system, kept between runs (like `Local<usize>`).
    type State = usize;
    type Item<'w, 's> = Reader<'w, 's, T>;

    fn init_state(_: &mut World) -> usize {
        0
    }

    // Reading the messages is reading the resource: delegate.
    fn init_access(_: &usize, access: &mut Access, world: &World) {
        <Res<Messages<T>> as SystemParam>::init_access(&(), access, world);
    }

    fn get_param<'w, 's>(cursor: &'s mut usize, world: &'w World) -> Reader<'w, 's, T> {
        let messages = <Res<Messages<T>> as SystemParam>::get_param(&mut (), world);
        Reader { messages, cursor }
    }
}
// ANCHOR_END: impl

// ANCHOR: systems
fn send(mut messages: ResMut<Messages<String>>, mut n: Local<u32>) {
    *n += 1;
    messages.0.push(format!("ping {}", *n));
    if n.is_multiple_of(2) {
        messages.0.push(format!("pong {}", *n));
    }
}

fn print_new(mut reader: Reader<String>) {
    println!("print_new sees {:?}", reader.read());
}

fn print_every_other(mut reader: Reader<String>, mut skip: Local<bool>) {
    *skip = !*skip;
    if !*skip {
        println!("print_every_other sees {:?}", reader.read());
    }
}
// ANCHOR_END: systems

fn main() {
    let mut world = World::new();
    world.insert_resource(Messages::<String>(Vec::new()));
    let mut schedule = Schedule::new();
    schedule.add_systems((send, print_new, print_every_other));
    for frame in 1..=3 {
        println!("-- frame {frame}");
        schedule.run(&mut world);
    }
}
