use std::fmt;

/// Weighted undirected graph stored as a dense adjacency matrix.
#[derive(Clone)]
pub struct Graph {
    n: usize,
    adj: Vec<Vec<f64>>, // adj[i][j] = weight, 0.0 means no edge
}

impl fmt::Debug for Graph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Graph(n={})", self.n)
    }
}

impl Graph {
    pub fn new(n: usize) -> Self {
        Graph {
            n,
            adj: vec![vec![0.0; n]; n],
        }
    }

    pub fn from_adj(adj: Vec<Vec<f64>>) -> Self {
        let n = adj.len();
        Graph { n, adj }
    }

    pub fn n(&self) -> usize {
        self.n
    }

    pub fn add_edge(&mut self, i: usize, j: usize, w: f64) {
        self.adj[i][j] = w;
        self.adj[j][i] = w;
    }

    pub fn remove_edge(&mut self, i: usize, j: usize) {
        self.adj[i][j] = 0.0;
        self.adj[j][i] = 0.0;
    }

    pub fn weight(&self, i: usize, j: usize) -> f64 {
        self.adj[i][j]
    }

    pub fn has_edge(&self, i: usize, j: usize) -> bool {
        self.adj[i][j] > 0.0
    }

    pub fn edges(&self) -> Vec<(usize, usize, f64)> {
        let mut e = Vec::new();
        for i in 0..self.n {
            for j in (i + 1)..self.n {
                if self.adj[i][j] > 0.0 {
                    e.push((i, j, self.adj[i][j]));
                }
            }
        }
        e
    }

    pub fn degree(&self, i: usize) -> f64 {
        self.adj[i].iter().sum()
    }

    pub fn degree_matrix(&self) -> Vec<Vec<f64>> {
        let mut d = vec![vec![0.0; self.n]; self.n];
        for i in 0..self.n {
            d[i][i] = self.degree(i);
        }
        d
    }

    pub fn adjacency_matrix(&self) -> &Vec<Vec<f64>> {
        &self.adj
    }

    /// Laplacian L = D - A
    pub fn laplacian(&self) -> Vec<Vec<f64>> {
        let d = self.degree_matrix();
        let mut l = vec![vec![0.0; self.n]; self.n];
        for i in 0..self.n {
            for j in 0..self.n {
                l[i][j] = d[i][j] - self.adj[i][j];
            }
        }
        l
    }

    /// Normalized Laplacian: L_norm = D^{-1/2} L D^{-1/2}
    pub fn normalized_laplacian(&self) -> Vec<Vec<f64>> {
        let d: Vec<f64> = (0..self.n).map(|i| self.degree(i)).collect();
        let mut l = vec![vec![0.0; self.n]; self.n];
        for i in 0..self.n {
            for j in 0..self.n {
                if i == j {
                    if d[i] > 0.0 {
                        l[i][i] = 1.0;
                    }
                } else if self.adj[i][j] > 0.0 {
                    let denom = (d[i] * d[j]).sqrt();
                    if denom > 0.0 {
                        l[i][j] = -self.adj[i][j] / denom;
                    }
                }
            }
        }
        l
    }

    /// Signless Laplacian: Q = D + A
    pub fn signless_laplacian(&self) -> Vec<Vec<f64>> {
        let d = self.degree_matrix();
        let mut q = vec![vec![0.0; self.n]; self.n];
        for i in 0..self.n {
            for j in 0..self.n {
                q[i][j] = d[i][j] + self.adj[i][j];
            }
        }
        q
    }

    /// Is the graph connected?
    pub fn is_connected(&self) -> bool {
        if self.n == 0 {
            return true;
        }
        let mut visited = vec![false; self.n];
        let mut stack = vec![0];
        visited[0] = true;
        while let Some(u) = stack.pop() {
            for v in 0..self.n {
                if self.adj[u][v] > 0.0 && !visited[v] {
                    visited[v] = true;
                    stack.push(v);
                }
            }
        }
        visited.iter().all(|&b| b)
    }

    // ---- Constructor methods ----

    pub fn complete(n: usize) -> Self {
        let mut g = Graph::new(n);
        for i in 0..n {
            for j in (i + 1)..n {
                g.add_edge(i, j, 1.0);
            }
        }
        g
    }

    pub fn path(n: usize) -> Self {
        let mut g = Graph::new(n);
        for i in 0..n.saturating_sub(1) {
            g.add_edge(i, i + 1, 1.0);
        }
        g
    }

    pub fn cycle(n: usize) -> Self {
        let mut g = Self::path(n);
        if n > 2 {
            g.add_edge(n - 1, 0, 1.0);
        }
        g
    }

    pub fn star(n: usize) -> Self {
        let mut g = Graph::new(n);
        for i in 1..n {
            g.add_edge(0, i, 1.0);
        }
        g
    }

    /// Barbell: two cliques of size n connected by a path of length k
    pub fn barbell(n: usize, k: usize) -> Self {
        let total = 2 * n + k.saturating_sub(1).max(0);
        let mut g = Graph::new(total);
        // left clique [0..n)
        for i in 0..n {
            for j in (i + 1)..n {
                g.add_edge(i, j, 1.0);
            }
        }
        // right clique [n+k-1..2n+k-1)
        let rstart = n + k.saturating_sub(1);
        for i in rstart..total {
            for j in (i + 1)..total {
                g.add_edge(i, j, 1.0);
            }
        }
        // path connecting them
        if k == 0 {
            g.add_edge(n - 1, n, 1.0);
        } else {
            for i in 0..k.saturating_sub(1) {
                g.add_edge(n + i, n + i + 1, 1.0);
            }
            if n > 0 && k > 0 {
                g.add_edge(n - 1, n, 1.0);
            }
            if rstart > 0 && k > 0 {
                g.add_edge(n + k - 1, rstart, 1.0);
            }
        }
        g
    }

    /// Random graph: each edge included with probability p
    pub fn random(n: usize, p: f64, seed: u64) -> Self {
        let mut g = Graph::new(n);
        // Simple LCG PRNG
        let mut state = seed;
        let mut rng = || -> f64 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as f64 / (1u64 << 31) as f64
        };
        for i in 0..n {
            for j in (i + 1)..n {
                if rng() < p {
                    g.add_edge(i, j, 1.0);
                }
            }
        }
        g
    }

    /// Copy with one edge added
    pub fn with_edge(&self, i: usize, j: usize, w: f64) -> Self {
        let mut g = self.clone();
        g.add_edge(i, j, w);
        g
    }

    /// Copy with one node removed
    pub fn without_node(&self, node: usize) -> Self {
        let mut g = Graph::new(self.n - 1);
        let mut ri = 0;
        for i in 0..self.n {
            if i == node {
                continue;
            }
            let mut rj = 0;
            for j in 0..self.n {
                if j == node {
                    continue;
                }
                if self.adj[i][j] > 0.0 {
                    g.add_edge(ri, rj, self.adj[i][j]);
                }
                rj += 1;
            }
            ri += 1;
        }
        g
    }
}

// ---- Eigen decomposition via Jacobi rotation ----

/// Compute eigenvalues of a symmetric matrix using Jacobi rotation.
/// Returns eigenvalues sorted ascending.
pub fn eigenvalues(mat: &[Vec<f64>]) -> Vec<f64> {
    let n = mat.len();
    if n == 0 {
        return vec![];
    }
    let mut a = mat.to_vec();
    let tol = 1e-14;
    let max_iter = 100 * n * n;

    for _ in 0..max_iter {
        // Find largest off-diagonal element
        let mut max_val = 0.0_f64;
        let mut p = 0;
        let mut q = 1;
        for i in 0..n {
            for j in (i + 1)..n {
                let v = a[i][j].abs();
                if v > max_val {
                    max_val = v;
                    p = i;
                    q = j;
                }
            }
        }
        if max_val < tol {
            break;
        }

        // Compute rotation angle
        let app = a[p][p];
        let aqq = a[q][q];
        let apq = a[p][q];

        let theta = if (app - aqq).abs() < 1e-30 {
            std::f64::consts::FRAC_PI_4
        } else {
            0.5 * (2.0 * apq / (app - aqq)).atan()
        };
        let c = theta.cos();
        let s = theta.sin();

        // Apply rotation
        // We need to update rows/cols p and q
        let mut rp = vec![0.0; n];
        let mut rq = vec![0.0; n];
        for i in 0..n {
            rp[i] = c * a[i][p] + s * a[i][q];
            rq[i] = -s * a[i][p] + c * a[i][q];
        }
        for i in 0..n {
            a[i][p] = rp[i];
            a[p][i] = rp[i];
            a[i][q] = rq[i];
            a[q][i] = rq[i];
        }
        a[p][p] = c * c * app + 2.0 * s * c * apq + s * s * aqq;
        a[q][q] = s * s * app - 2.0 * s * c * apq + c * c * aqq;
        a[p][q] = 0.0;
        a[q][p] = 0.0;
    }

    let mut eigen: Vec<f64> = (0..n).map(|i| a[i][i]).collect();
    eigen.sort_by(|a, b| a.partial_cmp(b).unwrap());
    eigen
}

/// Compute eigenvalues and eigenvectors via Jacobi rotation.
/// Returns (eigenvalues sorted ascending, eigenvectors as columns).
pub fn eigen(mat: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = mat.len();
    if n == 0 {
        return (vec![], vec![]);
    }
    let mut a = mat.to_vec();
    let mut v = vec![vec![0.0; n]; n];
    for i in 0..n {
        v[i][i] = 1.0;
    }

    let tol = 1e-14;
    let max_iter = 100 * n * n;

    for _ in 0..max_iter {
        let mut max_val = 0.0_f64;
        let mut p = 0;
        let mut q = 1;
        for i in 0..n {
            for j in (i + 1)..n {
                let val = a[i][j].abs();
                if val > max_val {
                    max_val = val;
                    p = i;
                    q = j;
                }
            }
        }
        if max_val < tol {
            break;
        }

        let app = a[p][p];
        let aqq = a[q][q];
        let apq = a[p][q];

        let theta = if (app - aqq).abs() < 1e-30 {
            std::f64::consts::FRAC_PI_4
        } else {
            0.5 * (2.0 * apq / (app - aqq)).atan()
        };
        let c = theta.cos();
        let s = theta.sin();

        // Update matrix
        for i in 0..n {
            if i != p && i != q {
                let aip = a[i][p];
                let aiq = a[i][q];
                a[i][p] = c * aip + s * aiq;
                a[p][i] = a[i][p];
                a[i][q] = -s * aip + c * aiq;
                a[q][i] = a[i][q];
            }
        }
        a[p][p] = c * c * app + 2.0 * s * c * apq + s * s * aqq;
        a[q][q] = s * s * app - 2.0 * s * c * apq + c * c * aqq;
        a[p][q] = 0.0;
        a[q][p] = 0.0;

        // Update eigenvectors
        for i in 0..n {
            let vip = v[i][p];
            let viq = v[i][q];
            v[i][p] = c * vip + s * viq;
            v[i][q] = -s * vip + c * viq;
        }
    }

    let mut pairs: Vec<(f64, Vec<f64>)> = (0..n)
        .map(|i| {
            let col: Vec<f64> = (0..n).map(|j| v[j][i]).collect();
            (a[i][i], col)
        })
        .collect();
    pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

    let eigenvalues: Vec<f64> = pairs.iter().map(|p| p.0).collect();
    let eigenvectors: Vec<Vec<f64>> = pairs.into_iter().map(|p| p.1).collect();
    (eigenvalues, eigenvectors)
}
