// harness: run
//! The standard library's own tuple overloading: `std::net::ToSocketAddrs`.
//! Every address below is an IP literal, so nothing is looked up on the network.
//!
//! Run with: `cargo run --example ch03_to_socket_addrs`

use std::net::{Ipv4Addr, SocketAddr, ToSocketAddrs};

// ANCHOR: resolve
/// What `TcpStream::connect` does first with its argument.
fn first_address(target: impl ToSocketAddrs) -> SocketAddr {
    target.to_socket_addrs().unwrap().next().unwrap()
}
// ANCHOR_END: resolve

fn main() {
    // ANCHOR: calls
    println!("{}", first_address("127.0.0.1:8080")); // &str
    println!("{}", first_address(("127.0.0.1", 8080))); // (&str, u16)
    println!("{}", first_address((Ipv4Addr::LOCALHOST, 8080))); // (Ipv4Addr, u16)
    println!("{}", first_address(String::from("[::1]:9000"))); // String
    let addr: SocketAddr = "10.0.0.1:443".parse().unwrap();
    println!("{}", first_address(addr)); // SocketAddr
    // ANCHOR_END: calls
}
