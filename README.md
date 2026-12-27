# spectral-graph-v2

**The refined spectral graph engine.**

A zero-dependency Rust library for measuring structural coherence in graphs using spectral analysis. Compute the conservation ratio, find critical nodes, grow teams along Fibonacci lines, and learn from failure.

## The Conservation Ratio

The central idea: **CR = λ₂ / λ_max**.

Given the Laplacian matrix of a graph, λ₂ (the algebraic connectivity / Fiedler value) and λ_max (the largest eigenvalue) form a ratio that captures how *coherent* the structure is.

| CR | Meaning |
|----|---------|
| ≈ 0 | Graph is nearly disconnected — fragile, bottlenecked |
| ≈ 1 | Graph is dense and uniform — resilient but expensive |
| 0.3–0.7 | Sweet spot: structured but not rigid |

CR does not change when every weight is scaled by the same factor. It does depend on size: a long path has a far smaller CR than a short one, so compare graphs of different sizes with care.

## What's New in v2

v1 computed CR and called it a day. v2 does something with it.

### Fibonacci Module

Build a team of Fibonacci size as two tight sub-teams joined by one link, grow a team by tying each newcomer to both sides of its Fiedler split, and measure how far its CR is from **1/φ ≈ 0.618**. The target is a yardstick: nothing here steers a team to it, and a two-clique team is well below it.

```rust
use spectral_graph_v2::{fibonacci_team, grow_team, team_health};

let team = fibonacci_team(6).unwrap(); // 13 agents
let grown = grow_team(&team, 3).unwrap();
println!("{:.3} -> {:.3}", team_health(&team), team_health(&grown));
```

### Adaptive Module

Static thresholds are brittle. `AdaptiveThreshold` compares each CR reading with a moving baseline and the spread of the last ten readings.

```rust
use spectral_graph_v2::{AdaptiveThreshold, Signal};

let mut monitor = AdaptiveThreshold::new(0.5);
for _ in 0..20 {
    assert_eq!(monitor.update(0.5), Signal::Green);
}
assert_eq!(monitor.update(0.9), Signal::Red);
```

### NegativeSpace

Records what was tried and failed, so that you can check before trying it again on a similar graph (same size, more than 80% of edges shared).

```rust
use spectral_graph_v2::{Failure, Graph, NegativeSpace};

let g = Graph::cycle(5).unwrap();
let mut ns = NegativeSpace::new();
ns.record(Failure {
    graph: g.clone(),
    attempted_action: "remove edge 1-2".into(),
    why_failed: "CR fell".into(),
    cr_before: 0.38,
    cr_after: 0.11,
});

assert!(ns.avoid(&g, "remove edge 1-2"));
```

### Perturbation

Try every missing edge and pick the one that raises CR the most, or take a gradient step on the weights.

```rust
use spectral_graph_v2::{optimal_edge_to_add, Graph};

let path = Graph::path(4).unwrap();
let (u, v, cr) = optimal_edge_to_add(&path).unwrap();
assert_eq!((u, v), (0, 3)); // closing the path into a ring
assert!((cr - 0.5).abs() < 1e-9);
```

### node_criticality

Which nodes are load-bearing? Remove a node, recompute CR, compare.

```rust
use spectral_graph_v2::{node_criticality, Graph};

let g = Graph::path(5).unwrap();
let middle = node_criticality(&g, 2).unwrap();
let end = node_criticality(&g, 0).unwrap();
assert!(middle > end);
```

## Full Example: Build a Graph, Compute CR

```rust
use spectral_graph_v2::{conservation_ratio, Graph};

let mut g = Graph::cycle(4).unwrap();
g.add_edge(0, 2, 1.0).unwrap();

let ratio = conservation_ratio(&g);
println!("CR = {ratio:.6}");
assert!((ratio - 0.5).abs() < 1e-9); // eigenvalues 0, 2, 4, 4
```

## The Math

The Laplacian L = D - A (degree matrix minus adjacency) has eigenvalues 0 = λ₁ ≤ λ₂ ≤ ... ≤ λₙ.

- **λ₂** (Fiedler value) measures connectivity. Zero iff the graph is disconnected.
- **λ_max** grows with the largest degrees.
- **CR = λ₂ / λ_max** sets connectivity against that scale.

Properties:
- CR is 0 for a disconnected graph and lies between 0 and 1.
- With equal weights, CR = 1 only for the complete graph.
- Adding an edge can raise or lower CR.
- With fewer than two nodes CR is not known (NaN).

### When CR Doesn't Work

- **Ising-type models:** CR says nothing about phase transitions. It depends on the graph, not on the temperature.
- **Cospectral graphs:** Different graphs can have identical spectra. CR can't distinguish them. If you need uniqueness, use additional structural features.
- **Directed graphs:** Not supported; graphs here are undirected.

## Performance

- **Zero dependencies.** No `nalgebra`, no `ndarray`. All eigenvalue computation is hand-rolled.
- **Cyclic Jacobi** eigenvalue rotations on a dense matrix, up to 500 nodes.
- **O(n³)** per eigenvalue computation. The edge searches and sensitivities solve one per node pair, so keep those to a few dozen nodes.
- Deterministic on a given machine.

## Install

```bash
cargo add spectral-graph-v2
```

## Version history

See [CHANGELOG.md](CHANGELOG.md); for published versions see crates.io.

## Repository

[github.com/SuperInstance/spectral-graph-v2](https://github.com/SuperInstance/spectral-graph-v2)

## Installation

```toml
[dependencies]
spectral-graph-v2 = "0.2"
```

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## Links

- API docs: https://docs.rs/spectral-graph-v2
- crates.io: https://crates.io/crates/spectral-graph-v2
- Sibling crate: [spectral-prosody](https://crates.io/crates/spectral-prosody)
- Sibling crate: [spectral-est](https://crates.io/crates/spectral-est)
- Sibling crate: [spectral-fleet](https://crates.io/crates/spectral-fleet)
- Sibling crate: [spectral-conservation](https://crates.io/crates/spectral-conservation)

## License

MIT

Part of the [SuperInstance OpenConstruct](https://github.com/SuperInstance/OpenConstruct) ecosystem.
