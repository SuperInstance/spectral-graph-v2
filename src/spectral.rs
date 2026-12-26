use crate::core::{eigen, eigenvalues, Graph};

/// Conservation ratio: λ₂ / λ_max (algebraic connectivity / spectral radius).
/// For disconnected graphs, returns 0.0.
pub fn conservation_ratio(g: &Graph) -> f64 {
    if g.n() < 2 {
        return 0.0;
    }
    let eigen = eigenvalues(&g.laplacian());
    let lambda2 = eigen[1];
    let lambda_max = eigen[eigen.len() - 1];
    if lambda_max.abs() < 1e-15 {
        return 0.0;
    }
    lambda2 / lambda_max
}

/// The Fiedler vector: eigenvector corresponding to the second-smallest eigenvalue.
pub fn fiedler_vector(g: &Graph) -> Vec<f64> {
    if g.n() < 2 {
        return vec![];
    }
    let (_, evecs) = eigen(&g.laplacian());
    evecs[1].clone()
}

/// Spectral gap: λ₂ of the Laplacian (algebraic connectivity).
pub fn spectral_gap(g: &Graph) -> f64 {
    if g.n() < 2 {
        return 0.0;
    }
    let eigen = eigenvalues(&g.laplacian());
    eigen[1]
}

/// Cheeger constant estimate: h(G) ≈ n * λ₂ / (2 * |E|).
pub fn cheeger_estimate(g: &Graph) -> f64 {
    if g.n() < 2 {
        return 0.0;
    }
    let edges = g.edges();
    let m = edges.len() as f64;
    if m < 1e-15 {
        return 0.0;
    }
    let sg = spectral_gap(g);
    let n = g.n() as f64;
    n * sg / (2.0 * m)
}

/// Alignment coefficient between two graphs (cosine similarity of sorted Laplacian eigenvalues).
pub fn alignment_coefficient(g1: &Graph, g2: &Graph) -> f64 {
    let e1 = eigenvalues(&g1.laplacian());
    let e2 = eigenvalues(&g2.laplacian());
    let maxn = g1.n().max(g2.n());
    let _minn = g1.n().min(g2.n());

    // Pad shorter eigenvalue vector with zeros
    let mut v1 = e1.clone();
    let mut v2 = e2.clone();
    while v1.len() < maxn {
        v1.push(0.0);
    }
    while v2.len() < maxn {
        v2.push(0.0);
    }

    let dot: f64 = v1.iter().zip(&v2).map(|(a, b)| a * b).sum();
    let norm1: f64 = v1.iter().map(|x| x * x).sum::<f64>().sqrt();
    let norm2: f64 = v2.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm1 < 1e-15 || norm2 < 1e-15 {
        return 0.0;
    }
    dot / (norm1 * norm2)
}

/// Eigenvector centrality: Perron-Frobenius eigenvector of adjacency matrix.
pub fn eigenvector_centrality(g: &Graph) -> Vec<f64> {
    if g.n() == 0 {
        return vec![];
    }
    let adj = g.adjacency_matrix();
    let (evals, evecs) = eigen(adj);
    // Largest eigenvalue is last
    let idx = evals.len() - 1;
    let mut cent = evecs[idx].clone();
    // Take absolute values
    for x in &mut cent {
        *x = x.abs();
    }
    // Normalize
    let norm: f64 = cent.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm > 1e-15 {
        for x in &mut cent {
            *x /= norm;
        }
    }
    cent
}

/// Node criticality: how much does CR drop when this node is removed.
pub fn node_criticality(g: &Graph, node: usize) -> f64 {
    let cr_before = conservation_ratio(g);
    let g_minus = g.without_node(node);
    let cr_after = conservation_ratio(&g_minus);
    cr_before - cr_after
}

/// Edge criticality: how much does CR drop when edge (i,j) is removed.
pub fn edge_criticality(g: &Graph, i: usize, j: usize) -> f64 {
    let cr_before = conservation_ratio(g);
    let mut g2 = g.clone();
    g2.remove_edge(i, j);
    let cr_after = conservation_ratio(&g2);
    cr_before - cr_after
}
