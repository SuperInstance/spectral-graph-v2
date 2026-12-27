use crate::core::Graph;

/// A recorded failure — what was tried and why it failed.
#[derive(Debug, Clone)]
pub struct Failure {
    pub graph: Graph,
    pub attempted_action: String,
    pub why_failed: String,
    pub cr_before: f64,
    pub cr_after: f64,
}

/// Collection of failures that teaches the system what NOT to do.
#[derive(Debug, Clone)]
pub struct NegativeSpace {
    pub failures: Vec<Failure>,
}

impl NegativeSpace {
    pub fn new() -> Self {
        NegativeSpace {
            failures: Vec::new(),
        }
    }

    /// Record a failure for future avoidance.
    pub fn record(&mut self, failure: Failure) {
        self.failures.push(failure);
    }

    /// Would this action violate a known failure pattern?
    /// Checks if the proposed action matches any recorded failure's action on a similar graph.
    pub fn avoid(&self, graph: &Graph, proposed_action: &str) -> bool {
        let action_lower = proposed_action.to_lowercase();
        for f in &self.failures {
            if f.graph.n() == graph.n() && f.attempted_action.to_lowercase().contains(&action_lower)
            {
                // Count matching edges between failure graph and current graph
                let f_edges: std::collections::HashSet<(usize, usize)> = f
                    .graph
                    .edges()
                    .iter()
                    .map(|(i, j, _)| (*i.min(j), *i.max(j)))
                    .collect();
                let g_edges: std::collections::HashSet<(usize, usize)> = graph
                    .edges()
                    .iter()
                    .map(|(i, j, _)| (*i.min(j), *i.max(j)))
                    .collect();
                let overlap = f_edges.intersection(&g_edges).count();
                let total = f_edges.len().max(g_edges.len());
                // Two graphs with no edges are the same pattern.
                if total == 0 || overlap as f64 / total as f64 > 0.8 {
                    return true;
                }
            }
        }
        false
    }

    /// Directions that are known to fail — the "rocks" to navigate around.
    pub fn deadband(&self, graph: &Graph) -> Vec<String> {
        let mut dirs = Vec::new();
        for f in &self.failures {
            if f.graph.n() == graph.n()
                && f.cr_after.partial_cmp(&f.cr_before) != Some(std::cmp::Ordering::Greater)
                && f.cr_after != f.cr_before
            {
                dirs.push(f.attempted_action.clone());
            }
        }
        dirs.sort();
        dirs.dedup();
        dirs
    }
}

impl Default for NegativeSpace {
    fn default() -> Self {
        Self::new()
    }
}
