// harness: run
//! The markers the compiler infers when a function becomes a system, printed
//! with `type_name` (paths shortened).
//!
//! Run with: `cargo run --example ch11_inferred_markers`

use mini_bevy::{
    In, IntoScheduleConfigs, IntoSystem, Local, Res, ResMut, World, short_type_name,
};

struct Time(f32);
struct Score(u32);

fn tick(mut time: ResMut<Time>) {
    time.0 += 1.0;
}
fn award(mut score: ResMut<Score>, time: Res<Time>) {
    score.0 += time.0 as u32;
}
fn count(mut calls: Local<u32>) -> u32 {
    *calls += 1;
    *calls
}
fn double(In(x): In<u32>) -> u32 {
    x * 2
}
fn setup(world: &mut World) {
    world.insert_resource(Score(0));
}

// ANCHOR: helpers
/// The marker of the `IntoSystem` impl the compiler picks for `system`.
fn system_marker<In, Out, M, S: IntoSystem<In, Out, M>>(_system: &S) -> String {
    short_type_name::<M>()
}

/// The marker of the `IntoScheduleConfigs` impl the compiler picks.
fn configs_marker<M, S: IntoScheduleConfigs<M>>(_systems: &S) -> String {
    short_type_name::<M>()
}
// ANCHOR_END: helpers

fn main() {
    // ANCHOR: systems
    println!("tick:   {}", system_marker(&tick));
    println!("award:  {}", system_marker(&award));
    println!("count:  {}", system_marker(&count));
    println!("double: {}", system_marker(&double));
    println!("setup:  {}", system_marker(&setup));
    let closure = |time: Res<Time>| time.0 > 1.0;
    println!("closure: {}", system_marker(&closure));
    // ANCHOR_END: systems

    // ANCHOR: configs
    println!(
        "(tick, award):\n{}",
        pretty(&configs_marker(&(tick, award)), 1)
    );
    let nested = configs_marker(&(tick, (award, setup)));
    println!("(tick, (award, setup)):\n{}", pretty(&nested, 1));
    // ANCHOR_END: configs
}

/// Lay out a long tuple type one element per line (for reading, not for Rust).
fn pretty(ty: &str, depth: usize) -> String {
    let pad = "    ".repeat(depth);
    let tuple = ty.strip_prefix('(').and_then(|t| t.strip_suffix(')'));
    let Some(inner) = tuple.filter(|_| ty.len() + pad.len() > 72) else {
        return format!("{pad}{ty}");
    };
    let (mut parts, mut start, mut level) = (Vec::new(), 0, 0);
    for (i, c) in inner.char_indices() {
        match c {
            '(' | '<' => level += 1,
            ')' => level -= 1,
            // The `>` of `->` closes nothing.
            '>' if !inner[..i].ends_with('-') => level -= 1,
            ',' if level == 0 => {
                parts.push(inner[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(inner[start..].trim());
    let lines: Vec<String> = parts.iter().map(|p| pretty(p, depth + 1) + ",").collect();
    format!("{pad}(\n{}\n{pad})", lines.join("\n"))
}
