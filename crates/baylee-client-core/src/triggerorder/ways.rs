//! The orders one press brings: the suggestion, the reverse, the order they
//! came in, the last one used, and sorting by what a player looks for.
//!
//! A sort is stable and starts from what is on the sheet, so two of them one
//! after the other add up ("by source, the optional ones first").

/// One press.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Way {
    /// Back to the suggestion.
    Suggested,
    /// As this combination was sorted the last time.
    Last,
    /// As the question offered them.
    Came,
    /// The other way round.
    Reverse,
    /// Triggers of one permanent beside each other.
    BySource,
    /// What the player may decline first.
    OptionalFirst,
    /// What asks for a target first.
    TargetsFirst,
    /// What gains the player life first.
    LifeFirst,
}

impl Way {
    /// Every way, as the row of icons has them.
    pub const ALL: [Self; 8] = [
        Self::Suggested,
        Self::Last,
        Self::Came,
        Self::Reverse,
        Self::BySource,
        Self::OptionalFirst,
        Self::TargetsFirst,
        Self::LifeFirst,
    ];
}

/// `order` with everything `first` says so of in front, in the order it had.
pub(super) fn in_front(order: &[usize], first: impl Fn(usize) -> bool) -> Vec<usize> {
    let (mut front, back): (Vec<usize>, Vec<usize>) = order.iter().partition(|at| first(**at));
    front.extend(back);
    front
}

/// `order` with everything of one kind behind the first of that kind.
pub(super) fn gathered<K: PartialEq>(order: &[usize], kind: impl Fn(usize) -> K) -> Vec<usize> {
    let mut kinds: Vec<(K, Vec<usize>)> = Vec::new();
    for &at in order {
        let one = kind(at);
        match kinds.iter_mut().find(|(known, _)| *known == one) {
            Some((_, members)) => members.push(at),
            None => kinds.push((one, vec![at])),
        }
    }
    kinds.into_iter().flat_map(|(_, members)| members).collect()
}

/// `order` cut where one kind ends and another begins.
pub(super) fn gathered_runs<K: PartialEq>(
    order: &[usize],
    kind: impl Fn(usize) -> K,
) -> Vec<Vec<usize>> {
    let mut runs: Vec<Vec<usize>> = Vec::new();
    for &at in order {
        match runs.last_mut().filter(|run| kind(run[0]) == kind(at)) {
            Some(run) => run.push(at),
            None => runs.push(vec![at]),
        }
    }
    runs
}

/// How many kinds there are.
pub(super) fn kinds<K: PartialEq>(order: &[usize], kind: impl Fn(usize) -> K) -> usize {
    gathered_runs(&gathered(order, &kind), kind).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sort_keeps_the_order_within_what_it_sorts() {
        assert_eq!(in_front(&[3, 0, 2, 1], |at| at % 2 == 0), [0, 2, 3, 1]);
        assert_eq!(gathered(&[3, 0, 1, 2, 5], |at| at % 2), [3, 1, 5, 0, 2]);
    }
}
