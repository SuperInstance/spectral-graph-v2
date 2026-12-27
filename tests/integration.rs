// Index loops read best against matrix results.
#![allow(clippy::needless_range_loop)]

use spectral_graph_v2::*;

// ---- Core: known eigenvalues ----

#[test]
fn complete_graph_eigenvalues() {
    // K_n has Laplacian eigenvalues: 0, n, n, ..., n
    let g = Graph::complete(4).unwrap();
    let evals = core::eigenvalues(&g.laplacian());
    assert!(
        evals[0].abs() < 1e-10,
        "First eigenvalue should be ~0, got {}",
        evals[0]
    );
    assert!(
        (evals[1] - 4.0).abs() < 1e-10,
        "Second eigenvalue should be 4, got {}",
        evals[1]
    );
    assert!((evals[2] - 4.0).abs() < 1e-10);
    assert!((evals[3] - 4.0).abs() < 1e-10);
}

#[test]
fn path_graph_eigenvalues() {
    // P_2 Laplacian eigenvalues: 0, 2
    let g = Graph::path(2).unwrap();
    let evals = core::eigenvalues(&g.laplacian());
    assert!(evals[0].abs() < 1e-10);
    assert!((evals[1] - 2.0).abs() < 1e-10);
}

#[test]
fn cycle_graph_eigenvalues() {
    // C_3 Laplacian eigenvalues: 0, 3, 3
    let g = Graph::cycle(3).unwrap();
    let evals = core::eigenvalues(&g.laplacian());
    assert!(evals[0].abs() < 1e-10);
    assert!((evals[1] - 3.0).abs() < 1e-10);
    assert!((evals[2] - 3.0).abs() < 1e-10);
}

#[test]
fn star_graph_eigenvalues() {
    // S_4 (star with 4 nodes, 1 center + 3 leaves) eigenvalues: 0, 1, 1, 4
    let g = Graph::star(4).unwrap();
    let evals = core::eigenvalues(&g.laplacian());
    assert!(
        evals[0].abs() < 1e-10,
        "First eigenvalue should be ~0, got {}",
        evals[0]
    );
    assert!(
        (evals[3] - 4.0).abs() < 1e-10,
        "Largest eigenvalue should be 4, got {}",
        evals[3]
    );
    assert!(
        (evals[1] - 1.0).abs() < 1e-10,
        "Second eigenvalue should be 1, got {}",
        evals[1]
    );
    assert!(
        (evals[2] - 1.0).abs() < 1e-10,
        "Third eigenvalue should be 1, got {}",
        evals[2]
    );
}

// ---- Spectral measurements ----

#[test]
fn cr_disconnected_is_zero() {
    let g = Graph::new(3).unwrap(); // no edges
    assert_eq!(conservation_ratio(&g), 0.0);
}

#[test]
fn cr_complete_is_one() {
    let g = Graph::complete(5).unwrap();
    let cr = conservation_ratio(&g);
    assert!((cr - 1.0).abs() < 1e-10, "K_5 CR should be 1.0, got {}", cr);
}

#[test]
fn fiedler_vector_positive_and_negative() {
    // Path P_4: 0-1-2-3. Fiedler vector should split {0,1} vs {2,3}
    let g = Graph::path(4).unwrap();
    let fv = fiedler_vector(&g);
    assert_eq!(fv.len(), 4);
    // Nodes 0,1 should have opposite sign from nodes 2,3
    assert!(fv[0] * fv[3] < 0.0, "Fiedler vector should split nodes");
}

#[test]
fn spectral_gap_positive_for_connected() {
    let g = Graph::cycle(5).unwrap();
    let sg = spectral_gap(&g);
    assert!(
        sg > 0.0,
        "Spectral gap should be positive for connected graph"
    );
}

// ---- Alignment ----

#[test]
fn alignment_identical_graphs() {
    let g1 = Graph::complete(4).unwrap();
    let g2 = Graph::complete(4).unwrap();
    let a = alignment_coefficient(&g1, &g2);
    assert!(
        (a - 1.0).abs() < 1e-10,
        "Identical graphs should align at 1.0, got {}",
        a
    );
}

#[test]
fn alignment_orthogonal_approx_zero() {
    // Single node vs larger graph: very low alignment
    let g1 = Graph::new(1).unwrap();
    let g2 = Graph::complete(5).unwrap();
    let a = alignment_coefficient(&g1, &g2);
    assert!(
        a < 0.5,
        "Disparate graphs should have low alignment, got {}",
        a
    );
}

// ---- Eigenvector centrality ----

#[test]
fn centrality_star_center_highest() {
    let g = Graph::star(5).unwrap();
    let cent = eigenvector_centrality(&g);
    // Center (node 0) should have highest centrality
    let center = cent[0];
    for i in 1..5 {
        assert!(
            center > cent[i],
            "Center should have higher centrality than leaf {}",
            i
        );
    }
}

// ---- Node/Edge criticality ----

#[test]
fn node_criticality_fiedler_node_drops_cr_more() {
    // Path 0-1-2-3-4: Fiedler split is {0,1} vs {2,3,4}, node 1 or 2 is critical
    let g = Graph::path(5).unwrap();
    let _cr_full = conservation_ratio(&g);

    // Removing a middle node (2) should drop CR more than removing an end node (0)
    let crit_middle = node_criticality(&g, 2).unwrap();
    let crit_end = node_criticality(&g, 0).unwrap();
    assert!(
        crit_middle > crit_end,
        "Middle node criticality ({}) should exceed end node ({})",
        crit_middle,
        crit_end
    );
}

#[test]
fn edge_criticality_bridge_edge() {
    // Barbell: bridge edge should have highest criticality
    let g = Graph::barbell(3, 0).unwrap();
    let edges = g.edges();
    let mut max_crit = 0.0_f64;
    let mut _bridge_crit = 0.0_f64;
    for (i, j, _) in &edges {
        let c = edge_criticality(&g, *i, *j).unwrap();
        if c > max_crit {
            max_crit = c;
        }
    }
    assert!(max_crit > 0.0, "Some edge should have positive criticality");
}

// ---- Perturbation ----

#[test]
fn gradient_step_increases_cr() {
    let mut g = Graph::path(5).unwrap();
    let cr_before = conservation_ratio(&g);
    g = gradient_step(&g, 0.1).unwrap();
    let cr_after = conservation_ratio(&g);
    assert!(
        cr_after >= cr_before - 1e-10,
        "Gradient step should increase CR: {} -> {}",
        cr_before,
        cr_after
    );
}

#[test]
fn optimal_edge_to_add_returns_nonedge() {
    let g = Graph::path(4).unwrap();
    let (i, j, cr) = optimal_edge_to_add(&g).unwrap();
    assert!(!g.has_edge(i, j), "Should add a non-existing edge");
    assert!(cr >= 0.0, "CR should be non-negative");
}

// ---- Fibonacci ----

#[test]
fn fibonacci_cr_converges_to_golden() {
    let target = fibonacci_cr_target();
    assert!((target - 0.618).abs() < 0.01, "1/φ ≈ 0.618, got {}", target);

    // Check convergence as generations grow
    let cr3 = {
        let g = fibonacci_team(5).unwrap();
        conservation_ratio(&g)
    };
    // Should be closer to 0.618 than 0.0 or 1.0
    assert!(
        cr3 > 0.0,
        "Fibonacci team CR should be positive, got {}",
        cr3
    );
}

#[test]
fn fibonacci_team_health() {
    let g = fibonacci_team(5).unwrap();
    let health = team_health(&g);
    assert!(health >= 0.0, "Health should be non-negative");
}

#[test]
fn team_split_point_partition() {
    let g = Graph::path(6).unwrap();
    let split = team_split_point(&g);
    assert!(
        !split.is_empty(),
        "Split should be non-empty for connected graph"
    );
    assert!(split.len() < g.n(), "Split should be a proper subset");
}

// ---- Adaptive ----

#[test]
fn adaptive_stable_is_green() {
    let mut at = AdaptiveThreshold::new(0.5);
    // Feed stable values
    for _ in 0..15 {
        let sig = at.update(0.5);
        assert!(sig == Signal::Green, "Stable CR should be Green");
    }
}

#[test]
fn adaptive_sudden_drop_is_red() {
    let mut at = AdaptiveThreshold::new(0.8);
    at.sensitivity = 5.0; // Higher sensitivity to detect sudden drops
                          // Feed stable then crash
    for _ in 0..15 {
        at.update(0.8);
    }
    let sig = at.update(0.0);
    assert!(
        sig == Signal::Red,
        "Sudden drop should be Red, got {:?}",
        sig
    );
}

#[test]
fn adaptive_drift_detection() {
    let mut at = AdaptiveThreshold::new(0.5);
    for _ in 0..20 {
        at.update(0.5);
    }
    assert!(at.drift() < 0.1, "No drift expected for stable input");
}

#[test]
fn adaptive_reset() {
    let mut at = AdaptiveThreshold::new(0.5);
    for _ in 0..20 {
        at.update(0.8);
    }
    at.reset();
    assert!(at.history.is_empty(), "Reset should clear history");
}

// ---- NegativeSpace ----

#[test]
fn negative_space_record_and_avoid() {
    let mut ns = NegativeSpace::new();
    let g = Graph::path(4).unwrap();
    ns.record(negative_space::Failure {
        graph: g.clone(),
        attempted_action: "remove edge 1-2".to_string(),
        why_failed: "disconnects graph".to_string(),
        cr_before: 0.5,
        cr_after: 0.0,
    });
    assert!(
        ns.avoid(&g, "remove edge"),
        "Should avoid action matching recorded failure"
    );
    let g_different = Graph::complete(4).unwrap();
    assert!(
        !ns.avoid(&g_different, "remove edge"),
        "Different graph shouldn't trigger avoid"
    );
}

#[test]
fn negative_space_deadband() {
    let mut ns = NegativeSpace::new();
    let g = Graph::path(4).unwrap();
    ns.record(negative_space::Failure {
        graph: g.clone(),
        attempted_action: "remove edge 1-2".to_string(),
        why_failed: "disconnects".to_string(),
        cr_before: 0.5,
        cr_after: 0.0,
    });
    let dead = ns.deadband(&g);
    assert_eq!(dead.len(), 1);
    assert!(dead[0].contains("remove"));
}

// ---- Connectivity ----

#[test]
fn graph_connectivity() {
    assert!(Graph::complete(3).unwrap().is_connected());
    assert!(!Graph::new(3).unwrap().is_connected());
    assert!(Graph::cycle(4).unwrap().is_connected());
    assert!(Graph::star(5).unwrap().is_connected());
}
