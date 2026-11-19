//! Factorisation de Cholesky dense avec détection des pivots nuls (mécanismes).

/// Facteur L (triangulaire inférieur, stockage ligne par ligne plein) tel que K = L·Lᵀ.
pub struct Cholesky {
    pub n: usize,
    l: Vec<f64>,
}

/// Échec : le pivot de rang `index` est nul ou négatif (structure instable selon ce ddl).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SingularPivot {
    pub index: usize,
}

/// Seuil relatif du pivot (par rapport au terme diagonal initial).
pub const PIVOT_TOL: f64 = 1e-10;

impl Cholesky {
    /// `a` : matrice symétrique n×n stockée ligne par ligne.
    pub fn factor(mut a: Vec<f64>, n: usize) -> Result<Self, SingularPivot> {
        assert_eq!(a.len(), n * n);
        for j in 0..n {
            let d0 = a[j * n + j];
            let s: f64 = a[j * n..j * n + j].iter().map(|x| x * x).sum();
            let piv = a[j * n + j] - s;
            if !(d0 > 0.0) || !(piv > PIVOT_TOL * d0) {
                return Err(SingularPivot { index: j });
            }
            let ljj = piv.sqrt();
            a[j * n + j] = ljj;
            let row_j = a[j * n..j * n + j].to_vec();
            for i in j + 1..n {
                let row_i = &mut a[i * n..i * n + n];
                let dotp: f64 = row_i[..j].iter().zip(&row_j[..j]).map(|(x, y)| x * y).sum();
                row_i[j] = (row_i[j] - dotp) / ljj;
            }
        }
        // annule la partie supérieure (non utilisée)
        for i in 0..n {
            for j in i + 1..n {
                a[i * n + j] = 0.0;
            }
        }
        Ok(Cholesky { n, l: a })
    }

    #[inline]
    pub fn l(&self, i: usize, j: usize) -> f64 {
        self.l[i * self.n + j]
    }

    /// Résout L y = b.
    pub fn forward(&self, b: &[f64]) -> Vec<f64> {
        let n = self.n;
        let mut y = b.to_vec();
        for i in 0..n {
            let row = &self.l[i * n..i * n + i];
            let s: f64 = row.iter().zip(&y[..i]).map(|(a, b)| a * b).sum();
            y[i] = (y[i] - s) / self.l[i * n + i];
        }
        y
    }

    /// Résout Lᵀ x = y.
    pub fn backward(&self, y: &[f64]) -> Vec<f64> {
        let n = self.n;
        let mut x = y.to_vec();
        for i in (0..n).rev() {
            x[i] /= self.l[i * n + i];
            let xi = x[i];
            for k in 0..i {
                x[k] -= self.l[i * n + k] * xi;
            }
        }
        x
    }

    /// Résout K x = b.
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        self.backward(&self.forward(b))
    }
}
