//! Candidate responses to the same residual main deck. No observed ID,
//! family, donor count or original position is available to this encoder.
use super::super::super::{Orientation, direct, printed_creature};
use super::{BTreeSet, CardIndex, Result, ensure};

mod coverage;
mod projection;
mod tests;

#[derive(Debug, PartialEq, Eq)]
struct Features {
    outgoing: Axis,
    incoming: Axis,
    excluded: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct Axis {
    known: usize,
    unknown: usize,
    /// One count per option, in input order. A known zero is a value.
    hits: Option<Vec<usize>>,
}

fn axis(rest: &[CardIndex], options: &[CardIndex], orient: Orientation) -> Result<Axis> {
    let mut hits = vec![0; options.len()];
    let mut matched = Vec::with_capacity(options.len());
    let mut known = 0;
    for &partner in rest {
        // Never credit only the candidates whose relation was understood.
        // All options must share each counted physical copy on this axis.
        let mut complete = true;
        matched.clear();
        for (i, &option) in options.iter().enumerate() {
            let (source, recipient) = orient(option, partner);
            match direct::edge(source, recipient)? {
                Some(true) => matched.push(i),
                Some(false) => (),
                None => complete = false,
            }
        }
        if complete {
            known += 1;
            for &i in &matched {
                hits[i] += 1;
            }
        }
    }
    Ok(Axis {
        known,
        unknown: rest.len() - known,
        hits: (known != 0).then_some(hits),
    })
}

/// Eligibility and matching are established by the donor pool upstream.
fn features(rest: &[CardIndex], options: &[CardIndex]) -> Result<Features> {
    let distinct = BTreeSet::from_iter(options.iter().copied());
    ensure!(
        options.len() >= 2 && distinct.len() == options.len(),
        "invalid option set"
    );
    ensure!(
        rest.iter().all(|id| !distinct.contains(id)),
        "occupied option"
    );
    let partners: Vec<_> = rest
        .iter()
        .copied()
        .filter(|&id| printed_creature(id).is_some())
        .collect();
    Ok(Features {
        outgoing: axis(&partners, options, |option, partner| (option, partner))?,
        incoming: axis(&partners, options, |option, partner| (partner, option))?,
        excluded: rest.len() - partners.len(),
    })
}
