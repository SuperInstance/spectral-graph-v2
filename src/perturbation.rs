use crate::core::{Graph, GraphError};
use crate::spectral::conservation_ratio;

/// Gains smaller than this are rounding, not improvement.
const MIN_GAIN: f64 = 1e-9;

/// The non-edge that most increases CR when added with weight 1, found by
/// trying each one. Returns (i, j, cr_after_addition), or `None` if no single
/// edge increases it.
pub fn optimal_edge_to_add(g: &Graph) -> Option<(usize, usize, f64)> {
    let mut best = None;
    let mut best_cr = conservation_ratio(g) + MIN_GAIN;
    for i in 0..g.n() {
        for j in (i + 1)..g.n() {
            if g.has_edge(i, j) {
                continue;
            }
            let cr = conservation_ratio(&g.with_edge(i, j, 1.0).ok()?);
            if cr > best_cr {
                best_cr = cr + MIN_GAIN;
                best = Some((i, j, cr));
            }
        }
    }
    best
}

/// The edge whose removal most increases CR (pruning), leaving the graph
/// connected. Returns (i, j, cr_after_removal), or `None` if no single removal
/// increases it.
pub fn optimal_edge_to_remove(g: &Graph) -> Option<(usize, usize, f64)> {
    let mut best = None;
    let mut best_cr = conservation_ratio(g) + MIN_GAIN;
    for (i, j, _w) in g.edges() {
        let mut g2 = g.clone();
        g2.remove_edge(i, j).ok()?;
        if g2.is_connected() {
            let cr = conservation_ratio(&g2);
            if cr > best_cr {
                best_cr = cr + MIN_GAIN;
                best = Some((i, j, cr));
            }
        }
    }
    best
}

/// Full sensitivity matrix: how much CR changes per edge perturbation.
/// Returns n×n matrix where entry (i,j) is ∂CR/∂weight(i,j) approximated by a
/// forward difference. It solves one eigenproblem per node pair, so it is slow
/// beyond a few dozen nodes.
pub fn edge_sensitivity(g: &Graph) -> Vec<Vec<f64>> {
    let n = g.n();
    let cr_base = conservation_ratio(g);
    let eps = 1e-6;
    let mut sens = vec![vec![0.0; n]; n];

    for i in 0..n {
        for j in (i + 1)..n {
            let cr_plus = g
                .with_edge(i, j, g.weight(i, j) + eps)
                .map_or(f64::NAN, |g2| conservation_ratio(&g2));
            let deriv = (cr_plus - cr_base) / eps;
            sens[i][j] = deriv;
            sens[j][i] = deriv;
        }
    }
    sens
}

/// Take one gradient step toward higher CR.
/// Increases weights on edges with positive sensitivity, decreases others.
/// A large learning rate can overshoot and lower CR.
pub fn gradient_step(g: &Graph, learning_rate: f64) -> Result<Graph, GraphError> {
    if !learning_rate.is_finite() {
        return Err(GraphError::BadParameter("learning rate must be finite"));
    }
    let sens = edge_sensitivity(g);
    let mut g2 = g.clone();
    for i in 0..g.n() {
        for j in (i + 1)..g.n() {
            let moved = g.weight(i, j) + learning_rate * sens[i][j];
            let new_w = if moved < 1e-12 { 0.0 } else { moved };
            g2.add_edge(i, j, new_w)?;
        }
    }
    Ok(g2)
}
