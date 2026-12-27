//!
//! # Example
//!
//! ```
//! //! Basic example for `ternary-mud`, from the README quick-start (verified as a doctest where the crate includes it).
//! #![allow(unused_variables, unused_mut)]
//!
//! use ternary_mud::*;
//!
//! fn main() {
//!     // Build a linear 5-room dungeon: 0--1--2--3--4
//!     let dungeon = Dungeon::linear(5).unwrap();
//!
//!     // Set boundary conditions: room 0 = 0.0, room 4 = 4.0
//!     let atmosphere = solve_dirichlet(&dungeon, &[(0, 0.0), (4, 4.0)]).unwrap();
//!     // Interior rooms: [0.0, 1.0, 2.0, 3.0, 4.0]
//!     println!("ternary-mud basic example ok");
//! }
//! ```
//!
pub mod atmosphere;
pub mod dungeon;
pub mod error;
pub mod hodge_navigation;
pub mod lostness;
pub mod room;
pub mod ternary_lattice;

pub use atmosphere::{discrete_laplacian, solve_dirichlet};
pub use dungeon::Dungeon;
pub use error::MudError;
pub use hodge_navigation::{hodge_decompose, traversal_decompose, NavigationDecomposition};
pub use lostness::{LostnessComponent, LostnessReport};
pub use room::Room;
pub use ternary_lattice::Ternary;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
