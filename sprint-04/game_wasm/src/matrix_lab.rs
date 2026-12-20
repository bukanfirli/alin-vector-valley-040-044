pub const EPS: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum NonHomogenSolution {
    Unique(Vec<f64>),
    Infinite,
    Inconsistent,
}
#[derive(Clone, Debug, PartialEq)]
pub enum HomogenSolution {
    TrivialOnly,
    NonTrivial(Vec<f64>),
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(rows.checked_mul(cols), Some(data.len()));
        Self { rows, cols, data }
    }
    pub fn get(&self, row: usize, col: usize) -> f64 {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col]
    }
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col] = value;
    }
    pub fn multiply(&self, rhs: &Matrix) -> Option<Matrix> {
        if self.cols != rhs.rows {
            return None;
        }
        let mut data = vec![0.0; self.rows * rhs.cols];
        for i in 0..self.rows {
            for k in 0..self.cols {
                let aik = self.get(i, k);
                for j in 0..rhs.cols {
                    data[i * rhs.cols + j] += aik * rhs.get(k, j);
                }
            }
        }
        Some(Matrix::new(self.rows, rhs.cols, data))
    }
    pub fn transpose(&self) -> Matrix {
        let mut data = vec![0.0; self.rows * self.cols];
        for i in 0..self.rows {
            for j in 0..self.cols {
                data[j * self.rows + i] = self.get(i, j);
            }
        }
        Matrix::new(self.cols, self.rows, data)
    }
    pub fn det_obe(&self) -> Option<f64> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        let mut rows = to_rows(self);
        let mut det = 1.0;
        for c in 0..n {
            let best = (c..n)
                .max_by(|&a, &b| rows[a][c].abs().total_cmp(&rows[b][c].abs()))
                .unwrap();
            if rows[best][c].abs() <= EPS {
                return Some(0.0);
            }
            if best != c {
                rows.swap(c, best);
                det = -det;
            }
            let pivot = rows[c][c];
            det *= pivot;
            for r in (c + 1)..n {
                let factor = rows[r][c] / pivot;
                for j in (c + 1)..n {
                    rows[r][j] -= factor * rows[c][j];
                }
            }
        }
        Some(det)
    }
    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        let mut aug: Vec<Vec<f64>> = (0..n)
            .map(|r| {
                let mut row = Vec::with_capacity(2 * n);
                row.extend_from_slice(&self.data[r * n..(r + 1) * n]);
                row.resize(2 * n, 0.0);
                row[n + r] = 1.0;
                row
            })
            .collect();
        if rref(&mut aug, n).len() != n {
            return None;
        }
        let data = aug.into_iter().flat_map(|row| row.into_iter().skip(n)).collect();
        Some(Matrix::new(n, n, data))
    }
    pub fn rank_and_nullity(&self) -> (usize, usize) {
        let mut rows = to_rows(self);
        let rank = rref(&mut rows, self.cols).len();
        (rank, self.cols - rank)
    }
}

fn to_rows(m: &Matrix) -> Vec<Vec<f64>> {
    (0..m.rows)
        .map(|r| m.data[r * m.cols..(r + 1) * m.cols].to_vec())
        .collect()
}

/// Reduces `rows` to RREF across `0..pivot_cols` with partial pivoting; returns pivot columns.
fn rref(rows: &mut [Vec<f64>], pivot_cols: usize) -> Vec<usize> {
    let mut pivots = Vec::new();
    let mut r = 0;
    let total_cols = rows.first().map_or(0, Vec::len);
    for c in 0..pivot_cols {
        if r >= rows.len() {
            break;
        }
        let best = (r..rows.len())
            .max_by(|&a, &b| rows[a][c].abs().total_cmp(&rows[b][c].abs()))
            .unwrap();
        if rows[best][c].abs() <= EPS {
            continue;
        }
        rows.swap(r, best);
        let pivot = rows[r][c];
        rows[r][c] = 1.0;
        for j in (c + 1)..total_cols {
            rows[r][j] /= pivot;
        }
        for i in 0..rows.len() {
            if i == r {
                continue;
            }
            let factor = rows[i][c];
            if factor.abs() > 0.0 {
                rows[i][c] = 0.0;
                for j in (c + 1)..total_cols {
                    rows[i][j] -= factor * rows[r][j];
                }
            }
        }
        pivots.push(c);
        r += 1;
    }
    pivots
}

pub fn solve_spl_non_homogen(a: &Matrix, b: &[f64]) -> NonHomogenSolution {
    assert_eq!(b.len(), a.rows);
    let mut aug: Vec<Vec<f64>> = (0..a.rows)
        .map(|r| {
            let mut row = Vec::with_capacity(a.cols + 1);
            row.extend_from_slice(&a.data[r * a.cols..(r + 1) * a.cols]);
            row.push(b[r]);
            row
        })
        .collect();
    let pivots = rref(&mut aug, a.cols);
    if aug[pivots.len()..].iter().any(|row| row[a.cols].abs() > EPS) {
        return NonHomogenSolution::Inconsistent;
    }
    if pivots.len() < a.cols {
        return NonHomogenSolution::Infinite;
    }
    NonHomogenSolution::Unique((0..a.cols).map(|i| aug[i][a.cols]).collect())
}
pub fn solve_spl_homogen(a: &Matrix) -> HomogenSolution {
    let mut rows = to_rows(a);
    let pivots = rref(&mut rows, a.cols);
    if pivots.len() == a.cols {
        return HomogenSolution::TrivialOnly;
    }
    let free_col = (0..a.cols).find(|c| !pivots.contains(c)).unwrap();
    let mut v = vec![0.0; a.cols];
    v[free_col] = 1.0;
    for (row_idx, &pivot_col) in pivots.iter().enumerate() {
        v[pivot_col] = -rows[row_idx][free_col];
    }
    HomogenSolution::NonTrivial(v)
}
pub fn cross_product_3d(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests;
