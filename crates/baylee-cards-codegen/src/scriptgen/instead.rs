//! "Surveil 1. If her power is 4 or greater, instead draw a card" is one
//! decision, made once (CR 608.2c). A script writes it as two steps with
//! opposite conditions, and read as two the second would ask again after the
//! first had changed the answer. Here the two become the two branches of one
//! condition.

use super::CardBody;

const STEP: &str = "Effect::IfCondition { condition: ";
const THEN: &str = ", then: &";
const OTHERWISE: &str = ", otherwise: &";

/// Joins the steps of `body` that are one decision.
pub(super) fn join(body: &mut CardBody) {
    let CardBody {
        abilities, statics, ..
    } = body;
    for ability in abilities.iter_mut() {
        let mut from = 0;
        while let Some(at) = ability[from..].find(STEP).map(|at| from + at) {
            if let Some((end, joined)) = join_at(ability, at, statics) {
                ability.replace_range(at..end, &joined);
            }
            from = at + STEP.len();
        }
    }
    if let Some(back) = body.back.as_deref_mut() {
        // The statics of both faces are the front's.
        for ability in &mut back.abilities {
            let mut from = 0;
            while let Some(at) = ability[from..].find(STEP).map(|at| from + at) {
                if let Some((end, joined)) = join_at(ability, at, statics) {
                    ability.replace_range(at..end, &joined);
                }
                from = at + STEP.len();
            }
        }
    }
}

/// The step at `at` and the one after it as one, and where the second ends.
fn join_at(ability: &str, at: usize, statics: &str) -> Option<(usize, String)> {
    let (end, condition, then) = step(ability, at)?;
    let next = ability[end..].starts_with(", ").then_some(end + 2)?;
    let (end, other, otherwise) = step(ability, next)?;
    let asked = opposite(condition, other, statics)?;
    may_change(asked, then).then(|| {
        (
            end,
            format!("{STEP}{condition}{THEN}{then}{OTHERWISE}{otherwise} }}"),
        )
    })
}

/// The condition and the branch of the step at `at`, if it has one branch,
/// and where the step ends.
fn step(ability: &str, at: usize) -> Option<(usize, &str, &str)> {
    let rest = ability[at..].strip_prefix(STEP)?;
    let condition = &rest[..top_level(rest, THEN)?];
    let rest = &rest[condition.len() + THEN.len()..];
    let then = &rest[..top_level(rest, OTHERWISE)?];
    let rest = rest[then.len()..]
        .strip_prefix(OTHERWISE)?
        .strip_prefix("[] }")?;
    Some((ability.len() - rest.len(), condition, then))
}

/// Where `what` stands in `text` outside every bracket.
fn top_level(text: &str, what: &str) -> Option<usize> {
    let mut depth = 0_u32;
    for (at, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.checked_sub(1)?,
            _ if depth == 0 && text[at..].starts_with(what) => return Some(at),
            _ => {}
        }
    }
    None
}

/// The condition both ask, where one is the other's opposite.
fn opposite<'a>(one: &'a str, other: &'a str, statics: &'a str) -> Option<&'a str> {
    let negated = |condition: &'a str| {
        let inner = condition
            .strip_prefix("Condition::Not(&")?
            .strip_suffix(')')?;
        if inner.contains(':') {
            return Some(inner);
        }
        let (_, declared) = statics.split_once(&format!("static {inner}: Condition = "))?;
        declared.split_once(";\n").map(|(condition, _)| condition)
    };
    (negated(one) == Some(other))
        .then_some(other)
        .or_else(|| (negated(other) == Some(one)).then_some(one))
}

/// Whether the first step, `then`, can change the answer: an amount read off
/// the table. What was done before the two steps stays done, a life gained is
/// changed by no return to a hand, and a count of cards by no damage.
fn may_change(condition: &str, then: &str) -> bool {
    let Some(amount) = condition.strip_prefix("Condition::AmountAtLeast(Amount::") else {
        return false;
    };
    let does = |words: &[&str]| words.iter().any(|word| then.contains(word));
    if amount.starts_with("ThisWay") {
        false
    } else if amount.starts_with("LifeGainedThisTurn") {
        does(&["gain_life", "GainLife", "Damage", "damage"])
    } else if amount.starts_with("CountOf") {
        then.matches("Effect::").count() > 1 || !does(&["Effect::DealDamage {"])
    } else {
        true
    }
}
