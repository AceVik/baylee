//! Words of a card's printed text that nothing in its definition answers.
//!
//! The checks beside this one ask of a whole card whether a construct is
//! there at all. A script that leaves one word out passes them as soon as
//! another ability has it, and that is the fault a review by hand kept
//! finding: "other attacking creatures you control" read as every other
//! attacking creature. So here each printed ability is held against its own
//! definition, phrase by phrase.
//!
//! It is a reading aid and no proof. It finds what a definition says less
//! than the card, or something else; whether the engine then does what the
//! definition says is what a card's own test is for.

mod clauses;
mod definition;
mod filters;
mod offers;
mod phrases;
mod rules;
#[cfg(test)]
mod tests;
mod tokens;

pub(crate) use definition::{Definition, Vocabulary};

use super::strip_reminders;
use clauses::Clause;
use definition::{Node, Shape, Unit};

/// A printed word without an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    /// The rule that asked.
    pub(crate) rule: &'static str,
    /// What is missing, in the words of the card where there are any.
    pub(crate) missing: String,
    /// The phrase it is missing from.
    pub(crate) phrase: String,
    /// The printed paragraph.
    pub(crate) clause: String,
}

/// How much of a card was held against its definition.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Asked {
    pub(crate) clauses: usize,
    pub(crate) phrases: usize,
}

/// Holds a card's printed text, all faces joined, against its definition.
pub(crate) fn check(
    name: &str,
    printed: &str,
    card: &Definition,
    known: &Vocabulary,
    asked: &mut Asked,
) -> Vec<Finding> {
    let clauses = clauses::clauses(printed, &clauses::names(name));
    let places = places(card, &clauses, known);
    let mut out = Vec::new();
    for (clause, place) in clauses.iter().zip(places) {
        if clause.shape == Shape::Keyword {
            continue;
        }
        asked.clauses += 1;
        let (nodes, own) = match place {
            Some(place) => (flat(&[&card.units[place]]), true),
            None => (answers(card, clause), false),
        };
        rules::judge(clause, &nodes, own, known, asked, &mut out);
    }
    out
}

fn flat(units: &[&Unit]) -> Vec<Node> {
    let nodes = units
        .iter()
        .map(|unit| Node::Group('[', unit.nodes.clone()));
    nodes.collect()
}

/// The ability of a definition that stands for each clause, where the card
/// has as many of its shape as it prints. They are taken in their order,
/// and two change places where that leaves fewer words open.
fn places(card: &Definition, clauses: &[Clause], known: &Vocabulary) -> Vec<Option<usize>> {
    let mut out = vec![None; clauses.len()];
    for shape in [Shape::Activated, Shape::Triggered, Shape::Loyalty] {
        let printed: Vec<usize> = (0..clauses.len())
            .filter(|&i| clauses[i].shape == shape)
            .collect();
        let mut units: Vec<usize> = (0..card.units.len())
            .filter(|&i| card.units[i].shape == shape)
            .collect();
        if printed.len() != units.len() {
            continue;
        }
        let open = |clause: usize, unit: usize| {
            let mut found = Vec::new();
            let nodes = flat(&[&card.units[unit]]);
            rules::judge(
                &clauses[clause],
                &nodes,
                true,
                known,
                &mut Asked::default(),
                &mut found,
            );
            found.len()
        };
        for one in 0..printed.len() {
            for other in one + 1..printed.len() {
                let now = open(printed[one], units[one]) + open(printed[other], units[other]);
                if now > 0
                    && open(printed[one], units[other]) + open(printed[other], units[one]) < now
                {
                    units.swap(one, other);
                }
            }
        }
        for (clause, unit) in printed.into_iter().zip(units) {
            out[clause] = Some(unit);
        }
    }
    out
}

/// What answers a clause without an ability of its own: the chapter it
/// numbers, every ability of its shape, or the whole card.
fn answers(card: &Definition, clause: &Clause) -> Vec<Node> {
    let of = |fits: &dyn Fn(&Shape) -> bool| -> Vec<&Unit> {
        card.units.iter().filter(|unit| fits(&unit.shape)).collect()
    };
    let own = match &clause.shape {
        Shape::Plain => of(&|_| true),
        Shape::Chapter(numbers) => of(
            &|shape| matches!(shape, Shape::Chapter(own) if own.iter().any(|n| numbers.contains(n))),
        ),
        // An ability a static one gives is printed like any other.
        shape => of(&|own| own == shape || *own == Shape::Plain),
    };
    if !own.is_empty() && matches!(clause.shape, Shape::Chapter(_)) {
        return flat(&own);
    }
    let mut out = if own.is_empty() {
        flat(&of(&|_| true))
    } else {
        flat(&own)
    };
    out.push(Node::Group('[', card.rest.clone()));
    out
}

/// Whether a definition offers a choice whose options the client can only
/// name from rows written for the card.
pub(crate) fn needs_label_rows(card: &Definition) -> bool {
    let mut found = false;
    let units = card.units.iter().flat_map(|unit| &unit.nodes);
    for node in units.chain(&card.rest) {
        node.words(&mut |word| found |= word == "ChooseOne" || word == "ChooseShape");
    }
    found
}
