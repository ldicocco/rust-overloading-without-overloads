// harness: run
//! Chapter 20, Exercise 2: a constant computed over a tuple.
//!
//! Run from `code/ecosystem` with: `cargo run --example ch20_ex2_total_size`

use impl_trait_for_tuples::impl_for_tuples;

// ANCHOR: solution
trait Encoded {
    const BYTES: usize;
    fn encode(&self, out: &mut Vec<u8>);
}

impl Encoded for u8 {
    const BYTES: usize = 1;
    fn encode(&self, out: &mut Vec<u8>) {
        out.push(*self);
    }
}
impl Encoded for u32 {
    const BYTES: usize = 4;
    fn encode(&self, out: &mut Vec<u8>) {
        out.extend(self.to_be_bytes());
    }
}

#[impl_for_tuples(1, 12)]
impl Encoded for Tuple {
    for_tuples!( const BYTES: usize = #( Tuple::BYTES )+*; );
    fn encode(&self, out: &mut Vec<u8>) {
        for_tuples!( #( Tuple.encode(out); )* );
    }
}
// ANCHOR_END: solution

fn main() {
    let packet = (1_u8, 258_u32, (2_u8, 3_u8));
    let mut out = Vec::new();
    packet.encode(&mut out);
    println!("{} bytes: {out:?}", <(u8, u32, (u8, u8))>::BYTES);
}
