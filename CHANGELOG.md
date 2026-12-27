# Changelog

## 0.2.0

### Fixed
- `fibonacci_team` returned two unconnected cliques.
- `AdaptiveThreshold` counted a reading in the range it was judged against, so a single spike read as `Green`.
- `grow_team` panicked on a one-node graph.
- `barbell` added an edge from a node to itself for paths of two or more edges.
- `eigenvector_centrality` depended on the eigenvector basis when the top eigenvalue repeats.
- `alignment_coefficient` paired the wrong eigenvalues for graphs of different sizes.
- The edge searches returned a made-up edge when nothing improved.
- README examples now use the real API and are compiled by the tests.

### Changed
- Graph constructors and edge changes return `Result`; graphs have at most 500 nodes; weights must be finite and non-negative.
- `optimal_edge_to_add` / `optimal_edge_to_remove` return `Option`.
- `grow_team`, `fibonacci_team`, `gradient_step` and the criticality functions return `Result`.
- CR, spectral gap and the Cheeger indicator are NaN below two nodes.
- `cheeger_estimate` uses total edge weight.
- Eigenvalues are computed by cyclic Jacobi rotation.
