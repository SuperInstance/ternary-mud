# ternary-mud

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Language: Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org/)
[![SuperInstance](https://img.shields.io/badge/part%20of-SuperInstance-purple.svg)](https://github.com/SuperInstance)

Ternary MUD room graph with a Dirichlet atmosphere solver and a repeat-visit lostness score.

## What It Does

`ternary-mud` models a dungeon as a graph whose connections take values in {-1, 0, +1} (Wall, Threshold, Portal). It solves the discrete Dirichlet problem for room atmosphere and produces a `LostnessReport` from visit counts.

Two things it computes are named after Hodge theory, and are simpler than the names suggest. `hodge_decompose` splits one value per room into the mean of its connected group (`harmonic`) and the deviation from that mean (`gradient`). This is the decomposition of a function on the rooms; there is no flow on passages, so no circulation is measured. `curl` in `traversal_decompose` is the number of repeat visits to each dead-end room.

## Architecture

```text
┌─────────────────────────────────────────────┐
│                  lib.rs                      │
│         (re-exports all public types)        │
├──────────┬──────────┬───────────┬───────────┤
│ Ternary  │  Room    │  Dungeon  │ Atmosphere│
│ {-1,0,+1}│ (id,     │ (adjacency│ (Dirichlet│
│ Z₃ group │  exits,  │  matrix,  │  solver,  │
│ compose, │  atmos-  │  Laplacian│  Laplacian│
│ inverse) │  phere)  │  genus)   │  verify)  │
├──────────┴──────────┴───────────┴───────────┤
│          hodge_navigation.rs                 │
│  ┌─────────────┐  ┌──────────────────────┐  │
│  │  Hodge      │  │  Traversal           │  │
│  │  Decompose  │  │  Decompose           │  │
│  │ (gradient + │  │ (+ dead-end/curl     │  │
│  │  harmonic)  │  │  detection)          │  │
│  └─────────────┘  └──────────────────────┘  │
├─────────────────────────────────────────────┤
│            lostness.rs                       │
│  LostnessReport::analyze()                  │
│  → score ∈ [0,1], component, suggested_exit│
└─────────────────────────────────────────────┘
```

## Installation

Add to `Cargo.toml`:

```toml
[dependencies]
ternary-mud = { git = "https://github.com/SuperInstance/ternary-mud" }
```

Or clone and build locally:

```bash
git clone https://github.com/SuperInstance/ternary-mud.git
cd ternary-mud
cargo build
```

## Usage

### Build a dungeon and solve atmosphere

```rust
use ternary_mud::*;

// Build a linear 5-room dungeon: 0--1--2--3--4
let dungeon = Dungeon::linear(5).unwrap();

// Set boundary conditions: room 0 = 0.0, room 4 = 4.0
let atmosphere = solve_dirichlet(&dungeon, &[(0, 0.0), (4, 4.0)]).unwrap();
// Interior rooms: [0.0, 1.0, 2.0, 3.0, 4.0]
```

### Add portals and measure topology

```rust
use ternary_mud::*;

let mut d = Dungeon::linear(5).unwrap();
assert_eq!(d.genus(), 0); // tree, no cycles

// Add a wormhole shortcut: room 0 ↔ room 4
d.connect_bidir(0, 4, Ternary::Portal).unwrap();
assert_eq!(d.genus(), 1); // one independent cycle
assert_eq!(d.portal_count(), 1);
```

### Detect player lostness

```rust
use ternary_mud::*;

let d = Dungeon::linear(5).unwrap();

// Player stuck visiting dead-end rooms 0 and 4 repeatedly
let visits = vec![10.0, 0.0, 0.0, 0.0, 10.0];
let report = LostnessReport::analyze(&d, &visits, /* current */ 4, /* goal */ 0).unwrap();

assert_eq!(report.component, LostnessComponent::DeadEnd);
assert!(report.score > 0.5);
assert_eq!(report.suggested_exit, Some(3)); // go toward goal
```

### Hodge decomposition of traversal flow

```rust
use ternary_mud::*;

let d = Dungeon::ring(4).unwrap();
let visits = vec![1.0, 1.0, 1.0, 1.0]; // uniform visits
let decomp = hodge_decompose(&d, &visits).unwrap();

// Uniform visits → no deviation from the mean
assert!(decomp.gradient_norm() < 1e-10);
assert!(decomp.harmonic_norm() > 0.1);
```

## API Reference

### `Ternary` — Core ternary value `{-1, 0, +1}`

| Method | Signature | Description |
|--------|-----------|-------------|
| `value` | `fn value(self) -> i8` | Numeric: -1, 0, or +1 |
| `compose` | `fn compose(self, other: Self) -> Self` | Z₃ addition (mod 3) |
| `inverse` | `fn inverse(self) -> Self` | Z₃ inverse: Wall ↔ Portal |
| `negate` | `fn negate(self) -> Self` | Sign flip |
| `parallel` | `fn parallel(self, other: Self) -> Self` | Max-like parallel composition |

### `Dungeon` — Graph of rooms with ternary adjacency

| Method | Signature | Description |
|--------|-----------|-------------|
| `add_room` | `fn add_room(&mut self, room: Room) -> usize` | Add room, return index |
| `connect` | `fn connect(&mut self, from: usize, to: usize, conn: Ternary) -> Result<(), MudError>` | Directed connection |
| `connect_bidir` | `fn connect_bidir(&mut self, a: usize, b: usize, conn: Ternary) -> Result<(), MudError>` | Bidirectional |
| `genus` | `fn genus(&self) -> usize` | Cyclomatic number: \|E\| - \|V\| + \|C\| |
| `shortest_path` | `fn shortest_path(&self, start: usize, end: usize) -> Option<Vec<usize>>` | BFS path |
| `laplacian` | `fn laplacian(&self) -> Vec<Vec<f64>>` | Graph Laplacian L = D - A |
| `linear` / `ring` / `tree` | `fn linear(n) -> Result<Self, MudError>` etc. | Builder constructors |

### `LostnessReport` — Lostness from visit counts

```text
pub fn analyze(
    dungeon: &Dungeon,
    visits: &[f64],
    current_room: usize,
    goal_room: usize,
) -> Result<LostnessReport, MudError>
```

The rules, in order:

- Repeat visits (beyond the first) to rooms with at most one neighbour are counted. If there are any, `score` is their share of all visits, and `component` is `DeadEnd` above one half, otherwise `OnPath`.
- Otherwise, if every room was visited equally often and the dungeon has a loop, the result is `Circling` with score 1.0. This includes a single lap.
- Otherwise the result is `OnPath` with score 0.0. Repeat visits to other rooms are not counted.

`suggested_exit` is the next room on a shortest path to the goal.

### `solve_dirichlet` — Atmosphere solver

```text
pub fn solve_dirichlet(dungeon: &Dungeon, boundary: &[(usize, f64)]) -> Result<Vec<f64>, MudError>
```

Solves Δf(v) = 0 at interior rooms with fixed boundary values. Uses Gaussian elimination with partial pivoting — no external dependencies.

## Related Crates (SuperInstance Ecosystem)

- **ternary-cell** — Cellular automata on ternary grids
- **ternary-lattice** — Low-level ternary lattice operations
- **ternary-navigation** — Pathfinding with ternary weights
- **ternary-room** — Room/channel model for fleet coordination
- **ternary-topology** — Topological invariants (Betti numbers, fundamental group)
- **ternary-consensus** — Distributed agreement via ternary voting
- **symplectic-fleet** — Fleet dynamics as symplectic manifold, conservation laws

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## Links

- API docs: https://docs.rs/ternary-mud
- crates.io: https://crates.io/crates/ternary-mud
- Sibling crate: [ternary-bayesian](https://crates.io/crates/ternary-bayesian)
- Sibling crate: [ternary-coordination](https://crates.io/crates/ternary-coordination)
- Sibling crate: [ternary-gauge-theory](https://crates.io/crates/ternary-gauge-theory)
