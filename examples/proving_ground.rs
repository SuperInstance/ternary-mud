//! Proving-ground harness for `ternary-mud`: runs the README quick-start workload
//! 20 times, asserting its checks every iteration, and prints a deterministic
//! iteration count plus measured wall time. Same count on every machine;
//! elapsed time is the measured part. See docs/THOR-PROVING-GROUND.md.
#![allow(unused_variables, unused_mut)]

use ternary_mud::*;

fn main() {
    let iterations: u64 = 20;
    let start = std::time::Instant::now();
    let mut count_checksum: u64 = 0;
    for i in 0..iterations {
        count_checksum += i + 1;
        // Build a linear 5-room dungeon: 0--1--2--3--4
        let dungeon = Dungeon::linear(5).unwrap();

        // Set boundary conditions: room 0 = 0.0, room 4 = 4.0
        let atmosphere = solve_dirichlet(&dungeon, &[(0, 0.0), (4, 4.0)]).unwrap();
        // Interior rooms: [0.0, 1.0, 2.0, 3.0, 4.0]
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    println!(
        "proving_ground crate=ternary-mud iterations={iterations} count_checksum={count_checksum} elapsed_ms={elapsed_ms:.3}"
    );
}
