# Changelog

## 0.2.0

- A corridor walked once is on the path. It used to score 1.0, `DeadEnd`: now only repeat visits to dead-end rooms count.
- `Dungeon::laplacian` returns degree minus adjacency. It was all zero for ordinary passages.
- Wrong-length or negative visits, unknown rooms and rooms with no fixed value are errors instead of a panic or zeros.
- One-way passages count as connections for components, genus and atmosphere.
- Builders, `connect`, the solver, the decompositions and `analyze` return `Result`.
- The documentation now says what is computed: a per-component mean and deviation, and a repeat-visit count. There is no curl of a flow.

## 0.1.0

First release.
