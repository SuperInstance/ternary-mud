//! Basic example for `ternary-mud`, from the README quick-start (verified as a doctest where the crate includes it).
#![allow(unused_variables, unused_mut)]

use ternary_mud::*;

fn main() {
    // Build a linear 5-room dungeon: 0--1--2--3--4
    let dungeon = Dungeon::linear(5).unwrap();

    // Set boundary conditions: room 0 = 0.0, room 4 = 4.0
    let atmosphere = solve_dirichlet(&dungeon, &[(0, 0.0), (4, 4.0)]).unwrap();
    // Interior rooms: [0.0, 1.0, 2.0, 3.0, 4.0]
    println!("ternary-mud basic example ok");
}
