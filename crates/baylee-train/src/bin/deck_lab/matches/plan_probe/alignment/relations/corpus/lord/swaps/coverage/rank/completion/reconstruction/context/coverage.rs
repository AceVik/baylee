//! Availability of a contextual contrast, without inspecting the answer.
//! Joint cells are indexed by outgoing row and incoming column.
use super::super::super::super::survey::Support;
use super::{Axis, Features, Result, ensure};
use anyhow::Context as _;

mod survey;
mod tests;

const MASKED: usize = 0;
const ZERO: usize = 1;
const TIED_POSITIVE: usize = 2;
const DISTINCT: usize = 3;

fn class(axis: &Axis, options: usize) -> Result<usize> {
    let Some(hits) = &axis.hits else {
        ensure!(axis.known == 0, "missing known counts");
        return Ok(MASKED);
    };
    ensure!(axis.known > 0 && hits.len() == options, "inconsistent axis");
    ensure!(hits.iter().all(|&n| n <= axis.known), "invalid hit count");
    Ok(if hits.iter().any(|&n| n != hits[0]) {
        DISTINCT
    } else if hits[0] == 0 {
        ZERO
    } else {
        TIED_POSITIVE
    })
}

pub(super) fn classify(input: &Features, options: usize) -> Result<(usize, usize)> {
    ensure!(options >= 2, "missing alternative");
    let partners = |a: &Axis| a.known.checked_add(a.unknown).context("partner overflow");
    ensure!(
        partners(&input.outgoing)? == partners(&input.incoming)?,
        "different partner sets"
    );
    Ok((
        class(&input.outgoing, options)?,
        class(&input.incoming, options)?,
    ))
}

#[derive(Default)]
struct Group {
    total: Support,
    distinct: Support,
    joint: [[Support; 4]; 4],
}

impl Group {
    fn record(&mut self, family: u64, cases: &[(usize, usize)]) -> Result<()> {
        let mut counts = [[0; 4]; 4];
        let mut different = 0;
        for &(outgoing, incoming) in cases {
            ensure!(outgoing < 4 && incoming < 4, "invalid response class");
            counts[outgoing][incoming] += 1;
            different += usize::from(outgoing == DISTINCT || incoming == DISTINCT);
        }
        self.total.record(cases.len(), family);
        self.distinct.record(different, family);
        for (cell, n) in self
            .joint
            .iter_mut()
            .flatten()
            .zip(counts.into_iter().flatten())
        {
            cell.record(n, family);
        }
        Ok(())
    }
}
