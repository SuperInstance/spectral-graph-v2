use crate::core::{eigen, eigenvalues, Graph, GraphError};

/// Conservation ratio: λ₂ / λ_max (algebraic connectivity / spectral radius).
/// 0.0 for a disconnected graph; NaN (not known) below two nodes.
pub fn conservation_ratio(g: &Graph) -> f64 {
    if g.n() < 2 {
        return f64::NAN;
    }
    if !g.is_connected() {
        return 0.0;
    }
    let eigen = eigenvalues(&g.laplacian());
    (eigen[1] / eigen[eigen.len() - 1]).clamp(0.0, 1.0)
}

/// The Fiedler vector: eigenvector corresponding to the second-smallest eigenvalue.
pub fn fiedler_vector(g: &Graph) -> Vec<f64> {
    if g.n() < 2 {
        return vec![];
    }
    let (_, evecs) = eigen(&g.laplacian());
    evecs[1].clone()
}

/// Spectral gap: λ₂ of the Laplacian (algebraic connectivity). 0.0 for a
/// disconnected graph; NaN below two nodes.
pub fn spectral_gap(g: &Graph) -> f64 {
    if g.n() < 2 {
        return f64::NAN;
    }
    if !g.is_connected() {
        return 0.0;
    }
    // max() would turn an unknown (NaN) value into 0.
    let lambda2 = eigenvalues(&g.laplacian())[1];
    if lambda2 < 0.0 {
        0.0
    } else {
        lambda2
    }
}

/// λ₂ over the mean weighted degree, n·λ₂ / (2·total weight). A rough
/// indicator of bottlenecks; it is not a bound on the Cheeger constant.
pub fn cheeger_estimate(g: &Graph) -> f64 {
    if g.n() < 2 {
        return f64::NAN;
    }
    let total: f64 = g.edges().iter().map(|(_, _, w)| w).sum();
    if total == 0.0 {
        return 0.0;
    }
    g.n() as f64 * spectral_gap(g) / (2.0 * total)
}

/// Alignment coefficient between two graphs: cosine similarity of their sorted
/// Laplacian eigenvalues. The smaller graph is padded with zeros at the low end,
/// as if it had isolated nodes. 0.0 if either graph has no edges.
pub fn alignment_coefficient(g1: &Graph, g2: &Graph) -> f64 {
    let maxn = g1.n().max(g2.n());
    // Eigenvalues are divided by their largest so that squares cannot overflow.
    let spectrum = |g: &Graph| {
        let values = eigenvalues(&g.laplacian());
        let top = values.last().copied().unwrap_or(0.0);
        let mut padded = vec![0.0; maxn - values.len()];
        padded.extend(
            values
                .iter()
                .map(|x| if top == 0.0 { 0.0 } else { x / top }),
        );
        padded
    };
    let (v1, v2) = (spectrum(g1), spectrum(g2));
    let dot: f64 = v1.iter().zip(&v2).map(|(a, b)| a * b).sum();
    let norm1: f64 = v1.iter().map(|x| x * x).sum::<f64>().sqrt();
    let norm2: f64 = v2.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm1 == 0.0 || norm2 == 0.0 {
        return 0.0;
    }
    dot / (norm1 * norm2)
}

/// Eigenvector centrality from the adjacency matrix, scaled to length 1.
///
/// Where several eigenvectors share the largest eigenvalue (equal separate
/// parts, say), the result is the all-ones vector projected onto them, so that
/// alike nodes score alike. All zeros if the graph has no edges.
pub fn eigenvector_centrality(g: &Graph) -> Vec<f64> {
    let n = g.n();
    if g.edges().is_empty() {
        return vec![0.0; n];
    }
    let (evals, evecs) = eigen(g.adjacency_matrix());
    let top = evals[n - 1];
    let mut cent = vec![0.0; n];
    for (value, vector) in evals.iter().zip(&evecs) {
        if top - value <= 1e-9 * top.abs() {
            let along: f64 = vector.iter().sum();
            for (c, x) in cent.iter_mut().zip(vector) {
                *c += along * x;
            }
        }
    }
    let norm: f64 = cent.iter().map(|x| x * x).sum::<f64>().sqrt();
    for x in &mut cent {
        *x = x.abs() / norm;
    }
    cent
}

/// Node criticality: how much does CR drop when this node is removed. NaN if
/// either ratio is not known.
pub fn node_criticality(g: &Graph, node: usize) -> Result<f64, GraphError> {
    let smaller = g.without_node(node)?;
    Ok(conservation_ratio(g) - conservation_ratio(&smaller))
}

/// Edge criticality: how much does CR drop when edge (i,j) is removed.
pub fn edge_criticality(g: &Graph, i: usize, j: usize) -> Result<f64, GraphError> {
    let mut g2 = g.clone();
    g2.remove_edge(i, j)?;
    Ok(conservation_ratio(g) - conservation_ratio(&g2))
}
