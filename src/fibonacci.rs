use crate::core::Graph;
use crate::spectral::{conservation_ratio, fiedler_vector};

/// Golden ratio target: 1/φ ≈ 0.618
pub fn fibonacci_cr_target() -> f64 {
    1.0 / ((1.0 + 5.0_f64.sqrt()) / 2.0)
}

/// Build a Fibonacci team graph of n generations.
/// Generation 0: single node. Each generation adds nodes following Fibonacci growth,
/// connecting new agents as bridges between the two largest sub-communities.
pub fn fibonacci_team(n_generations: usize) -> Graph {
    if n_generations == 0 {
        return Graph::new(1);
    }

    // Fibonacci node counts: 1, 1, 2, 3, 5, 8, 13, ...
    let mut fib = vec![1usize, 1];
    for _ in 2..=n_generations {
        fib.push(fib[fib.len() - 1] + fib[fib.len() - 2]);
    }
    let n = fib[n_generations];
    let mut g = Graph::new(n);

    // Build by recursively connecting Fibonacci subgraphs
    build_fib_recursive(&mut g, 0, n, &fib, n_generations);

    g
}

fn build_fib_recursive(g: &mut Graph, start: usize, size: usize, fib: &[usize], gen: usize) {
    if gen <= 1 || size <= 1 {
        return;
    }

    // Split into two Fibonacci sub-communities
    let _fib_k_minus_1 = fib[gen - 1];
    let fib_k_minus_2 = fib[gen - 2];

    // Make sure sizes match
    let left_size = fib_k_minus_2.min(size);
    let right_size = size.saturating_sub(left_size);

    if left_size == 0 || right_size == 0 {
        return;
    }

    // Build internal connectivity in each sub-community
    // Left group: complete graph for cohesion
    for i in start..start + left_size {
        for j in (i + 1)..start + left_size {
            g.add_edge(i, j, 1.0);
        }
    }
    // Right group: complete graph for cohesion
    for i in start + left_size..start + size {
        for j in (i + 1)..start + size {
            g.add_edge(i, j, 1.0);
        }
    }

    // Recurse into sub-communities
    build_fib_recursive(g, start, left_size, fib, gen - 2);
    build_fib_recursive(g, start + left_size, right_size, fib, gen - 1);
}

/// Add agents optimally: bridge the largest groups identified by Fiedler partition.
pub fn grow_team(g: &Graph, new_agents: usize) -> Graph {
    let orig_n = g.n();
    let mut g2 = Graph::new(orig_n + new_agents);

    // Copy existing edges
    for i in 0..orig_n {
        for j in (i + 1)..orig_n {
            if g.has_edge(i, j) {
                g2.add_edge(i, j, g.weight(i, j));
            }
        }
    }

    // Find Fiedler partition
    let fv = fiedler_vector(g);
    let mut group_a: Vec<usize> = Vec::new();
    let mut group_b: Vec<usize> = Vec::new();
    for (i, &v) in fv.iter().enumerate() {
        if v >= 0.0 {
            group_a.push(i);
        } else {
            group_b.push(i);
        }
    }

    // Add new agents as bridges between groups
    for k in 0..new_agents {
        let new_id = orig_n + k;
        // Connect to a member of each group for bridging
        if let Some(&a) = group_a.get(k % group_a.len()) {
            g2.add_edge(new_id, a, 1.0);
        }
        if let Some(&b) = group_b.get(k % group_b.len().max(1)) {
            g2.add_edge(new_id, b, 1.0);
        }
        // Also connect to neighbors of previous new agent for cohesion
        if k > 0 {
            g2.add_edge(new_id, orig_n + k - 1, 1.0);
        }
    }

    g2
}

/// Team health: distance from golden ratio target. 0 = perfect.
pub fn team_health(g: &Graph) -> f64 {
    let cr = conservation_ratio(g);
    let target = fibonacci_cr_target();
    (cr - target).abs()
}

/// Fiedler partition: natural team boundaries based on the Fiedler vector.
/// Returns node indices in the "positive" partition.
pub fn team_split_point(g: &Graph) -> Vec<usize> {
    let fv = fiedler_vector(g);
    fv.iter()
        .enumerate()
        .filter(|(_, &v)| v >= 0.0)
        .map(|(i, _)| i)
        .collect()
}
