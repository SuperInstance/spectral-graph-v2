use std::fmt;

/// The most nodes a graph may have. An eigendecomposition is O(n³) and at
/// this size takes seconds.
pub const MAX_NODES: usize = 500;

/// The largest edge weight accepted; larger ones could overflow a degree.
pub const MAX_WEIGHT: f64 = 1e100;

/// Why a graph could not be built or changed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GraphError {
    /// More than [`MAX_NODES`] nodes were asked for.
    TooManyNodes(usize),
    /// A node index that the graph does not have.
    NoSuchNode(usize),
    /// An edge from a node to itself.
    SelfLoop(usize),
    /// A weight that is negative, not a number or above [`MAX_WEIGHT`].
    BadWeight(f64),
    /// An adjacency matrix that is not square and symmetric.
    NotSymmetric,
    /// A parameter outside its range.
    BadParameter(&'static str),
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyNodes(n) => write!(f, "{n} nodes; the limit is {MAX_NODES}"),
            Self::NoSuchNode(i) => write!(f, "there is no node {i}"),
            Self::SelfLoop(i) => write!(f, "an edge from node {i} to itself"),
            Self::BadWeight(w) => write!(f, "unusable edge weight {w}"),
            Self::NotSymmetric => write!(f, "the adjacency matrix is not square and symmetric"),
            Self::BadParameter(what) => f.write_str(what),
        }
    }
}

impl std::error::Error for GraphError {}

fn good_weight(w: f64) -> Result<(), GraphError> {
    if (0.0..=MAX_WEIGHT).contains(&w) {
        Ok(())
    } else {
        Err(GraphError::BadWeight(w))
    }
}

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
    pub fn new(n: usize) -> Result<Self, GraphError> {
        if n > MAX_NODES {
            return Err(GraphError::TooManyNodes(n));
        }
        Ok(Graph {
            n,
            adj: vec![vec![0.0; n]; n],
        })
    }

    /// From a square, symmetric matrix of non-negative weights with a zero
    /// diagonal.
    pub fn from_adj(adj: Vec<Vec<f64>>) -> Result<Self, GraphError> {
        let n = adj.len();
        if n > MAX_NODES {
            return Err(GraphError::TooManyNodes(n));
        }
        if adj.iter().any(|row| row.len() != n) {
            return Err(GraphError::NotSymmetric);
        }
        for i in 0..n {
            for j in 0..n {
                good_weight(adj[i][j])?;
                if adj[i][j] != adj[j][i] {
                    return Err(GraphError::NotSymmetric);
                }
            }
            if adj[i][i] != 0.0 {
                return Err(GraphError::SelfLoop(i));
            }
        }
        Ok(Graph { n, adj })
    }

    pub fn n(&self) -> usize {
        self.n
    }

    fn check_pair(&self, i: usize, j: usize) -> Result<(), GraphError> {
        for node in [i, j] {
            if node >= self.n {
                return Err(GraphError::NoSuchNode(node));
            }
        }
        if i == j {
            return Err(GraphError::SelfLoop(i));
        }
        Ok(())
    }

    /// Sets the weight of an edge. A weight of 0 is no edge.
    pub fn add_edge(&mut self, i: usize, j: usize, w: f64) -> Result<(), GraphError> {
        self.check_pair(i, j)?;
        good_weight(w)?;
        self.adj[i][j] = w;
        self.adj[j][i] = w;
        Ok(())
    }

    pub fn remove_edge(&mut self, i: usize, j: usize) -> Result<(), GraphError> {
        self.check_pair(i, j)?;
        self.adj[i][j] = 0.0;
        self.adj[j][i] = 0.0;
        Ok(())
    }

    /// The weight between two nodes, or NaN if either does not exist.
    pub fn weight(&self, i: usize, j: usize) -> f64 {
        let w = self.adj.get(i).and_then(|row| row.get(j));
        w.copied().unwrap_or(f64::NAN)
    }

    pub fn has_edge(&self, i: usize, j: usize) -> bool {
        self.weight(i, j) > 0.0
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
        self.adj.get(i).map_or(f64::NAN, |row| row.iter().sum())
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

    pub fn complete(n: usize) -> Result<Self, GraphError> {
        let mut g = Graph::new(n)?;
        for i in 0..n {
            for j in (i + 1)..n {
                g.add_edge(i, j, 1.0)?;
            }
        }
        Ok(g)
    }

    pub fn path(n: usize) -> Result<Self, GraphError> {
        let mut g = Graph::new(n)?;
        for i in 1..n {
            g.add_edge(i - 1, i, 1.0)?;
        }
        Ok(g)
    }

    pub fn cycle(n: usize) -> Result<Self, GraphError> {
        let mut g = Self::path(n)?;
        if n > 2 {
            g.add_edge(n - 1, 0, 1.0)?;
        }
        Ok(g)
    }

    pub fn star(n: usize) -> Result<Self, GraphError> {
        let mut g = Graph::new(n)?;
        for i in 1..n {
            g.add_edge(0, i, 1.0)?;
        }
        Ok(g)
    }

    /// Barbell: two cliques of size n joined by a path of k edges. A k of 0
    /// joins them directly, as a k of 1 does.
    pub fn barbell(n: usize, k: usize) -> Result<Self, GraphError> {
        if n == 0 {
            return Err(GraphError::BadParameter(
                "a barbell needs cliques of at least one node",
            ));
        }
        let between = k.saturating_sub(1);
        let total = n.saturating_mul(2).saturating_add(between);
        let mut g = Graph::new(total)?;
        let right = n + between;
        for start in [0, right] {
            for i in start..start + n {
                for j in (i + 1)..start + n {
                    g.add_edge(i, j, 1.0)?;
                }
            }
        }
        for i in (n - 1)..right {
            g.add_edge(i, i + 1, 1.0)?;
        }
        Ok(g)
    }

    /// Random graph: each edge included with probability p
    pub fn random(n: usize, p: f64, seed: u64) -> Result<Self, GraphError> {
        if !(0.0..=1.0).contains(&p) {
            return Err(GraphError::BadParameter("p must be between 0 and 1"));
        }
        let mut g = Graph::new(n)?;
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
                    g.add_edge(i, j, 1.0)?;
                }
            }
        }
        Ok(g)
    }

    /// Copy with one edge added
    pub fn with_edge(&self, i: usize, j: usize, w: f64) -> Result<Self, GraphError> {
        let mut g = self.clone();
        g.add_edge(i, j, w)?;
        Ok(g)
    }

    /// Copy with one node removed
    pub fn without_node(&self, node: usize) -> Result<Self, GraphError> {
        if node >= self.n {
            return Err(GraphError::NoSuchNode(node));
        }
        let mut adj = self.adj.clone();
        adj.remove(node);
        for row in &mut adj {
            row.remove(node);
        }
        Ok(Graph { n: self.n - 1, adj })
    }
}

// ---- Eigen decomposition via Jacobi rotation ----

/// Eigenvalues of a symmetric matrix, ascending. All NaN if the matrix is not
/// square, symmetric and finite.
pub fn eigenvalues(mat: &[Vec<f64>]) -> Vec<f64> {
    eigen(mat).0
}

/// Eigenvalues (ascending) and the matching eigenvectors, one per entry, by
/// cyclic Jacobi rotation. All NaN if the matrix is not square, symmetric and
/// finite, or if the rotations do not settle.
pub fn eigen(mat: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = mat.len();
    let unknown = || (vec![f64::NAN; n], vec![vec![f64::NAN; n]; n]);
    let usable = mat.iter().all(|row| row.len() == n)
        && (0..n).all(|i| (0..n).all(|j| mat[i][j].is_finite() && mat[i][j] == mat[j][i]));
    if !usable {
        return unknown();
    }
    // Work on a copy scaled to size 1, so that squares cannot overflow.
    let largest = mat.iter().flatten().fold(0.0_f64, |m, x| m.max(x.abs()));
    let scale = if largest > 0.0 { largest } else { 1.0 };
    let mut a: Vec<Vec<f64>> = mat
        .iter()
        .map(|row| row.iter().map(|x| x / scale).collect())
        .collect();
    let mut v = vec![vec![0.0; n]; n];
    for (i, row) in v.iter_mut().enumerate() {
        row[i] = 1.0;
    }

    let norm: f64 = a.iter().flatten().map(|x| x * x).sum::<f64>().sqrt();
    let negligible = 1e-17 * norm;
    let mut settled = false;
    for _ in 0..60 {
        let mut rotated = false;
        for p in 0..n {
            for q in (p + 1)..n {
                let apq = a[p][q];
                if apq.abs() <= negligible {
                    continue;
                }
                rotated = true;
                let theta = (a[q][q] - a[p][p]) / (2.0 * apq);
                let t = theta.signum() / (theta.abs() + theta.hypot(1.0));
                let c = 1.0 / t.hypot(1.0);
                let s = t * c;
                for i in 0..n {
                    if i != p && i != q {
                        let (aip, aiq) = (a[i][p], a[i][q]);
                        a[i][p] = c * aip - s * aiq;
                        a[p][i] = a[i][p];
                        a[i][q] = s * aip + c * aiq;
                        a[q][i] = a[i][q];
                    }
                }
                a[p][p] -= t * apq;
                a[q][q] += t * apq;
                a[p][q] = 0.0;
                a[q][p] = 0.0;
                // v holds one eigenvector per row.
                let (head, tail) = v.split_at_mut(q);
                for (x, y) in head[p].iter_mut().zip(tail[0].iter_mut()) {
                    (*x, *y) = (c * *x - s * *y, s * *x + c * *y);
                }
            }
        }
        if !rotated {
            settled = true;
            break;
        }
    }
    if !settled {
        return unknown();
    }

    let mut pairs: Vec<(f64, Vec<f64>)> = (0..n)
        .zip(v)
        .map(|(i, vector)| (a[i][i] * scale, vector))
        .collect();
    pairs.sort_by(|x, y| x.0.total_cmp(&y.0));
    pairs.into_iter().unzip()
}
