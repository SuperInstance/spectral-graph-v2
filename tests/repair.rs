use spectral_graph_v2::*;

#[test]
fn fibonacci_team_is_connected() {
    for n in 2..=8 {
        assert!(fibonacci_team(n).unwrap().is_connected(), "generation {n}");
    }
}

#[test]
fn one_spike_after_a_steady_run_is_not_green() {
    let mut monitor = AdaptiveThreshold::new(0.5);
    for _ in 0..20 {
        monitor.update(0.5);
    }
    assert_eq!(monitor.update(0.9), Signal::Red);
}

#[test]
fn a_team_of_one_can_grow() {
    let team = grow_team(&Graph::new(1).unwrap(), 3).unwrap();
    assert!(team.is_connected());
}

#[test]
fn barbell_has_no_self_loop() {
    let g = Graph::barbell(3, 2).unwrap();
    assert!((0..g.n()).all(|i| g.weight(i, i) == 0.0));
}

#[test]
fn no_edge_is_suggested_for_a_complete_graph() {
    let g = Graph::complete(4).unwrap();
    assert_eq!(optimal_edge_to_add(&g), None);
}

#[test]
fn centrality_of_two_equal_parts_treats_them_alike() {
    let mut g = Graph::new(4).unwrap();
    g.add_edge(0, 1, 1.0).unwrap();
    g.add_edge(2, 3, 1.0).unwrap();
    let c = eigenvector_centrality(&g);
    assert!(c.iter().all(|x| (x - 0.5).abs() < 1e-9), "{c:?}");
}

#[test]
fn alignment_compares_the_largest_eigenvalues() {
    // K3 plus two isolated nodes has the same spectrum as K3 padded with zeros.
    let mut padded = Graph::new(5).unwrap();
    for (i, j) in [(0, 1), (1, 2), (0, 2)] {
        padded.add_edge(i, j, 1.0).unwrap();
    }
    let a = alignment_coefficient(&Graph::complete(3).unwrap(), &padded);
    assert!((a - 1.0).abs() < 1e-9, "{a}");
}

#[test]
fn unusable_input_is_an_error() {
    assert!(Graph::new(MAX_NODES + 1).is_err());
    assert!(Graph::barbell(usize::MAX, usize::MAX).is_err());
    assert!(fibonacci_team(usize::MAX).is_err());
    assert!(grow_team(&Graph::new(2).unwrap(), usize::MAX).is_err());
    let mut g = Graph::path(3).unwrap();
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(g.add_edge(0, 2, bad).is_err());
    }
    assert!(g.add_edge(0, 3, 1.0).is_err());
    assert!(g.add_edge(1, 1, 1.0).is_err());
    assert!(g.without_node(3).is_err());
    assert!(gradient_step(&g, f64::NAN).is_err());
    assert!(eigenvalues(&[vec![f64::NAN]])[0].is_nan());
    assert!(conservation_ratio(&Graph::new(0).unwrap()).is_nan());
}
