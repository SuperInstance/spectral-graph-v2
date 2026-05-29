use crate::core::Graph;
use crate::spectral::conservation_ratio;

/// Find the non-edge that most increases CR when added.
/// Returns (i, j, cr_after_addition).
pub fn optimal_edge_to_add(g: &Graph) -> (usize, usize, f64) {
    let cr_base = conservation_ratio(g);
    let mut best = (0, 1, cr_base);
    let mut best_gain = 0.0_f64;

    for i in 0..g.n() {
        for j in (i + 1)..g.n() {
            if !g.has_edge(i, j) {
                let g2 = g.with_edge(i, j, 1.0);
                let cr = conservation_ratio(&g2);
                let gain = cr - cr_base;
                if gain > best_gain {
                    best_gain = gain;
                    best = (i, j, cr);
                }
            }
        }
    }
    best
}

/// Find the edge whose removal most increases CR (pruning).
/// Returns (i, j, cr_after_removal).
pub fn optimal_edge_to_remove(g: &Graph) -> (usize, usize, f64) {
    let cr_base = conservation_ratio(g);
    let mut best = (0, 0, cr_base);
    let mut best_gain = 0.0_f64;

    for (i, j, _w) in g.edges() {
        let mut g2 = g.clone();
        g2.remove_edge(i, j);
        if g2.is_connected() {
            let cr = conservation_ratio(&g2);
            let gain = cr - cr_base;
            if gain > best_gain {
                best_gain = gain;
                best = (i, j, cr);
            }
        }
    }
    best
}

/// Full sensitivity matrix: how much CR changes per edge perturbation.
/// Returns n×n matrix where entry (i,j) is ∂CR/∂weight(i,j) approximated.
pub fn edge_sensitivity(g: &Graph) -> Vec<Vec<f64>> {
    let n = g.n();
    let cr_base = conservation_ratio(g);
    let eps = 1e-6;
    let mut sens = vec![vec![0.0; n]; n];

    for i in 0..n {
        for j in (i + 1)..n {
            let mut g2 = g.clone();
            let w = g.weight(i, j);
            g2.add_edge(i, j, w + eps);
            let cr_plus = conservation_ratio(&g2);
            let deriv = (cr_plus - cr_base) / eps;
            sens[i][j] = deriv;
            sens[j][i] = deriv;
        }
    }
    sens
}

/// Take one gradient step toward higher CR.
/// Increases weights on edges with positive sensitivity, decreases others.
pub fn gradient_step(g: &Graph, learning_rate: f64) -> Graph {
    let sens = edge_sensitivity(g);
    let mut g2 = g.clone();
    for i in 0..g.n() {
        for j in (i + 1)..g.n() {
            let w = g.weight(i, j);
            let delta = learning_rate * sens[i][j];
            let new_w = (w + delta).max(0.0);
            if new_w > 1e-12 {
                g2.add_edge(i, j, new_w);
            } else {
                g2.remove_edge(i, j);
            }
        }
    }
    g2
}
