//! A user of `tupled` for a target with neither `std` nor a heap. `check.sh` builds
//! it for a microcontroller.

#![no_std]

use tupled::{Context, Endpoint, FromContext, bind, call, overload};

// ANCHOR: firmware
/// One byte, received from a serial line.
pub struct Received(pub u8);

impl Context for Received {
    type Output = u8;
}

struct Digit(u8);

impl FromContext<Received> for Digit {
    fn from_context(received: &mut Received) -> Result<Self, u8> {
        (received.0 as char)
            .to_digit(10)
            .and_then(|digit| u8::try_from(digit).ok())
            .map(Digit)
            .ok_or(b'?')
    }
}

overload! {
    fn clamp {
        (n: u8) -> u8 { call!(clamp(n, 9)) }
        (n: u8, max: u8) -> u8 { if n > max { max } else { n } }
    }
}

fn double(Digit(d): Digit) -> u8 {
    b'0' + call!(clamp(d * 2))
}
fn ready() -> u8 {
    b'!'
}

static COMMANDS: [&(dyn Endpoint<Received> + Sync); 2] = [&bind(ready), &bind(double)];

/// Answer a byte. Not generic, so that the target's compiler has to generate the
/// code of the handlers, and not only check it.
#[unsafe(no_mangle)]
pub extern "C" fn answer(command: usize, byte: u8) -> u8 {
    COMMANDS
        .get(command)
        .map_or(b'?', |command| command.call(&mut Received(byte)))
}
// ANCHOR_END: firmware
