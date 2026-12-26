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
