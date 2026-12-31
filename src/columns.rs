use crate::vector::*;
use crate::*;

#[derive(Clone)]
pub struct Columns {
    pub n: usize,
    pub used: u32,
    wide: usize,
    data: Vec<f64>,
}

#[derive(Clone, Default)]
pub struct Sparse {
    pub list: Vec<(usize, Vec<f64>)>,
}

impl Columns {
    pub fn zero(n: usize) -> Columns {
        Columns { n, used: 0, wide: padded(n), data: vec![0.0; padded(n) * BUCKETS] }
    }

    pub fn clear(&mut self) {
        for k in 0..BUCKETS {
            if self.used & (1 << k) != 0 {
                self.data[k * self.wide..(k + 1) * self.wide].fill(0.0);
            }
        }
        self.used = 0;
    }

    pub fn uses(&self, k: usize) -> bool {
        self.used & (1 << k) != 0
    }

    pub fn of(&self, k: usize) -> &[f64] {
        &self.data[k * self.wide..(k + 1) * self.wide]
    }

    pub fn of_mut(&mut self, k: usize) -> &mut [f64] {
        self.used |= 1 << k;
        &mut self.data[k * self.wide..(k + 1) * self.wide]
    }

    pub fn get(&self, i: usize, k: usize) -> f64 {
        self.data[k * self.wide + i]
    }

    pub fn set(&mut self, i: usize, k: usize, v: f64) {
        if v != 0.0 || self.uses(k) {
            self.used |= 1 << k;
            self.data[k * self.wide + i] = v;
        }
    }

    pub fn row(&self, i: usize) -> [f64; 23] {
        std::array::from_fn(|k| self.get(i, k))
    }

    pub fn add_rows(&mut self, rows: &[[f64; 23]], sign: f64) {
        for k in 0..BUCKETS {
            if rows.iter().any(|r| r[k] != 0.0) {
                let to = self.of_mut(k);
                for i in 0..rows.len() {
                    to[i] += sign * rows[i][k];
                }
            }
        }
    }

    pub fn add_sparse(&mut self, more: &Sparse) {
        for (k, v) in &more.list {
            add_to(self.of_mut(*k), v);
        }
    }

    pub fn take_sparse(&mut self, less: &Sparse) {
        for (k, v) in &less.list {
            add_times(self.of_mut(*k), v, -1.0);
        }
    }

    pub fn copy(&mut self, from: &Columns) {
        self.clear();
        for k in 0..BUCKETS {
            if from.uses(k) {
                self.of_mut(k).copy_from_slice(from.of(k));
            }
        }
    }

    pub fn max_with(&mut self, other: &Columns) {
        for k in 0..BUCKETS {
            if other.uses(k) {
                for (to, x) in self.of_mut(k).iter_mut().zip(other.of(k)) {
                    *to = to.max(*x);
                }
            }
        }
    }

    pub fn add_columns(&mut self, other: &Columns) {
        for k in 0..BUCKETS {
            if other.uses(k) {
                add_to(self.of_mut(k), other.of(k));
            }
        }
    }

    pub fn sparse(&self) -> Sparse {
        Sparse { list: (0..BUCKETS).filter(|&k| self.uses(k) && self.of(k).iter().any(|&v| v != 0.0)).map(|k| (k, self.of(k).to_vec())).collect() }
    }
}

impl Sparse {
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn of_rows(rows: &[[f64; 23]]) -> Sparse {
        let mut c = Columns::zero(rows.len());
        c.add_rows(rows, 1.0);
        c.sparse()
    }
}
