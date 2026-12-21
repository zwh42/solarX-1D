//! Compact block-neighbour Jacobian. The upper band reserves space for pivot fill.
const LOWER: usize = 5;
const UPPER: usize = 2 * LOWER;
const WIDTH: usize = LOWER + 1 + UPPER;

pub(crate) struct Band(Vec<[f64; WIDTH]>);

impl Band {
    pub fn new(n: usize) -> Self {
        Self(vec![[0.; WIDTH]; n])
    }
    pub fn add(&mut self, i: usize, j: usize, value: f64) {
        self.0[i][j + LOWER - i] += value;
    }
    pub fn at(&self, i: usize, j: usize) -> f64 {
        self.0[i][j + LOWER - i]
    }

    /// Normalize equations with distinct dimensions before comparing residuals or pivoting.
    pub fn equilibrate(&mut self, rhs: &mut [f64]) -> Result<f64, String> {
        let mut norm = 0f64;
        for (i, (row, b)) in self.0.iter_mut().zip(rhs).enumerate() {
            let s: f64 = row.iter().map(|x| x.abs()).sum();
            if s == 0. || !s.is_finite() || !b.is_finite() {
                return Err(format!("singular/nonfinite equation {i}"));
            }
            for a in row {
                *a /= s;
            }
            *b /= s;
            norm = norm.max(b.abs());
        }
        Ok(norm)
    }

    pub fn solve(mut self, b: &mut [f64]) -> Result<(), String> {
        let n = b.len();
        for k in 0..n {
            let end = n.min(k + 1 + LOWER);
            let last = n.min(k + 1 + UPPER);
            let mut pivot = k;
            for i in k + 1..end {
                if self.at(i, k).abs() > self.at(pivot, k).abs() {
                    pivot = i
                }
            }
            if self.at(pivot, k) == 0. {
                return Err(format!("zero pivot {k}"));
            }
            if pivot != k {
                for j in k..last {
                    let tmp = self.at(k, j);
                    self.0[k][j + LOWER - k] = self.at(pivot, j);
                    self.0[pivot][j + LOWER - pivot] = tmp;
                }
                b.swap(k, pivot);
            }
            for i in k + 1..end {
                let m = self.at(i, k) / self.at(k, k);
                if m == 0. {
                    continue;
                }
                for j in k + 1..last {
                    self.add(i, j, -m * self.at(k, j));
                }
                b[i] -= m * b[k];
            }
        }
        for k in (0..n).rev() {
            for j in k + 1..n.min(k + 1 + UPPER) {
                b[k] -= self.at(k, j) * b[j];
            }
            b[k] /= self.at(k, k);
            if !b[k].is_finite() {
                return Err(format!("nonfinite correction at {k}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pivot_fill_agrees_with_dense_elimination() {
        const N: usize = 22;
        let mut a = [[0.; N]; N];
        let mut b = [0.; N];
        let mut band = Band::new(N);
        for (i, row) in a.iter_mut().enumerate() {
            for (j, x) in row.iter_mut().enumerate() {
                if i.abs_diff(j) <= 5 {
                    *x = if i == j && i > 0 {
                        30.
                    } else {
                        ((5 * i + 3 * j) % 11) as f64
                    };
                    b[i] += *x * (j as f64 - 5.);
                    band.add(i, j, *x);
                }
            }
        }
        let mut dense = b;
        band.solve(&mut b).unwrap();
        // Gauss-Jordan reference, with all columns explicitly present.
        for k in 0..N {
            let p = (k..N)
                .max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))
                .unwrap();
            dense.swap(k, p);
            a.swap(k, p);
            let pivot = a[k][k];
            for x in &mut a[k] {
                *x /= pivot;
            }
            dense[k] /= pivot;
            for i in 0..N {
                if i == k {
                    continue;
                }
                let m = a[i][k];
                for j in 0..N {
                    a[i][j] -= m * a[k][j];
                }
                dense[i] -= m * dense[k];
            }
        }
        for i in 0..N {
            assert!((b[i] - dense[i]).abs() < 1e-10);
            assert!((b[i] - i as f64 + 5.).abs() < 1e-10);
        }
    }
}
