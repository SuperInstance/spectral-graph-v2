use crate::core::{Graph, GraphError, MAX_NODES};
use crate::spectral::{conservation_ratio, fiedler_vector};

/// Golden ratio target: 1/φ ≈ 0.618
pub fn fibonacci_cr_target() -> f64 {
    1.0 / ((1.0 + 5.0_f64.sqrt()) / 2.0)
}

/// A team of F(n) agents, with F(0), F(1), F(2), … being 1, 1, 2, 3, 5, 8, …:
/// two complete sub-teams of F(n-2) and F(n-1) agents joined by one edge.
/// Generation 13 (377 agents) is the largest that fits.
pub fn fibonacci_team(n_generations: usize) -> Result<Graph, GraphError> {
    let (mut smaller, mut size) = (1usize, 1usize);
    for _ in 1..n_generations {
        (smaller, size) = (size, size.saturating_add(smaller));
        if size > MAX_NODES {
            return Err(GraphError::TooManyNodes(size));
        }
    }
    let mut g = Graph::new(size)?;
    if n_generations < 2 {
        return Ok(g);
    }
    let left = size - smaller;
    for (start, end) in [(0, left), (left, size)] {
        for i in start..end {
            for j in (i + 1)..end {
                g.add_edge(i, j, 1.0)?;
            }
        }
    }
    g.add_edge(left - 1, left, 1.0)?;
    Ok(g)
}

/// The two sides a team splits into: by the sign of the Fiedler vector, or, for
/// a disconnected graph, node 0's part against the rest.
fn sides(g: &Graph) -> (Vec<usize>, Vec<usize>) {
    if g.n() < 2 || g.is_connected() {
        let fv = fiedler_vector(g);
        return (0..g.n()).partition(|&i| fv.get(i).is_none_or(|&v| v >= 0.0));
    }
    let mut reached = vec![false; g.n()];
    let mut stack = vec![0];
    reached[0] = true;
    while let Some(u) = stack.pop() {
        for (v, seen) in reached.iter_mut().enumerate() {
            if !*seen && g.has_edge(u, v) {
                *seen = true;
                stack.push(v);
            }
        }
    }
    (0..g.n()).partition(|&i| reached[i])
}

/// Adds agents, each tied to one member of each side of the team and to the
/// agent added before it.
pub fn grow_team(g: &Graph, new_agents: usize) -> Result<Graph, GraphError> {
    let orig_n = g.n();
    let mut g2 = Graph::new(orig_n.saturating_add(new_agents))?;
    for (i, j, w) in g.edges() {
        g2.add_edge(i, j, w)?;
    }

    let (group_a, group_b) = sides(g);
    for k in 0..new_agents {
        let new_id = orig_n + k;
        for group in [&group_a, &group_b] {
            if !group.is_empty() {
                g2.add_edge(new_id, group[k % group.len()], 1.0)?;
            }
        }
        if k > 0 {
            g2.add_edge(new_id, new_id - 1, 1.0)?;
        }
    }
    Ok(g2)
}

/// Team health: distance from golden ratio target. 0 = on target; NaN if CR is
/// not known.
pub fn team_health(g: &Graph) -> f64 {
    let cr = conservation_ratio(g);
    let target = fibonacci_cr_target();
    (cr - target).abs()
}

/// Fiedler partition: natural team boundaries based on the Fiedler vector.
/// Returns node indices in the "positive" partition (for a disconnected graph,
/// the part holding node 0).
pub fn team_split_point(g: &Graph) -> Vec<usize> {
    sides(g).0
}
