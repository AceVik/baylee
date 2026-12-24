//! Unregularized conditional log loss. Aggregate each registration once,
//! then each family once, regardless of its number of supported slots.
use super::{Projection, Result, ensure};
use std::collections::BTreeMap;

pub(in super::super::super) mod copies;
mod learn;
mod newton;
mod tests;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Stats {
    nll: f64,
    gradient: [f64; 2],
    hessian: [[f64; 2]; 2],
}

impl Stats {
    fn checked(self) -> Result<Self> {
        ensure!(
            self.nll.is_finite()
                && self
                    .gradient
                    .iter()
                    .chain(self.hessian.iter().flatten())
                    .all(|v| v.is_finite()),
            "non-finite loss or derivative"
        );
        Ok(self)
    }
}

fn observation<R: AsRef<[[f64; 2]]>>(p: &Projection<R>, target: usize) -> Result<Stats> {
    let rows = p.rows.as_ref();
    let (nll, gradient, probabilities) = p.loss_terms(target)?;
    // Covariance under the current softmax. Center the differences to
    // the chosen row to keep a tied or masked column exactly zero.
    let mut xx = 0.0;
    let mut xy = 0.0;
    let mut yy = 0.0;
    for (row, prob) in rows.iter().zip(probabilities) {
        let x = (row[0] - rows[target][0]) - gradient[0];
        let y = (row[1] - rows[target][1]) - gradient[1];
        xx += prob * x * x;
        xy += prob * x * y;
        yy += prob * y * y;
    }
    Stats {
        nll,
        gradient,
        hessian: [[xx, xy], [xy, yy]],
    }
    .checked()
}

#[derive(Default)]
struct Mean {
    sum: Stats,
    count: usize,
}

impl Mean {
    fn add(&mut self, value: Stats) -> Result<()> {
        let mut next = self.sum;
        next.nll += value.nll;
        for i in 0..2 {
            next.gradient[i] += value.gradient[i];
            for j in 0..2 {
                next.hessian[i][j] += value.hessian[i][j];
            }
        }
        self.sum = next.checked()?;
        self.count += 1;
        Ok(())
    }

    fn value(&self) -> Result<Stats> {
        ensure!(self.count != 0, "no covered observations");
        let n = f64::from(u32::try_from(self.count)?);
        Stats {
            nll: self.sum.nll / n,
            gradient: self.sum.gradient.map(|x| x / n),
            hessian: self.sum.hessian.map(|row| row.map(|x| x / n)),
        }
        .checked()
    }
}

#[derive(Default)]
struct Families(BTreeMap<u64, Mean>);

impl Families {
    fn record(&mut self, family: u64, cases: &[Stats]) -> Result<()> {
        if cases.is_empty() {
            return Ok(());
        }
        let mut list = Mean::default();
        for &case in cases {
            list.add(case)?;
        }
        self.0.entry(family).or_default().add(list.value()?)
    }

    fn mean(&self) -> Result<Stats> {
        let mut all = Mean::default();
        for family in self.0.values() {
            all.add(family.value()?)?;
        }
        all.value()
    }
}
