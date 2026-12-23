use super::{Params, Tx, counter_kind, wave27a::parse_amount_cmp};
use baylee_cards_dsl::{CounterPlacementSubject, LifeTotalOperand};

enum NumericOperand {
    LifeTotal(LifeTotalOperand),
    PreviousTurnLifeLoss {
        by_opponent: bool,
    },
    CounterPlacements {
        kind: Option<String>,
        by_you: bool,
        on: CounterPlacementSubject,
    },
    Constant(u32),
}

impl Tx<'_> {
    pub(super) fn numeric_svar_condition(&self, left: &str, comparison: &str) -> Option<String> {
        let (operator, right) = comparison.trim().split_at_checked(2)?;
        let (left, right) = (self.numeric_operand(left)?, self.numeric_operand(right)?);
        match (left, right) {
            (NumericOperand::LifeTotal(left), NumericOperand::LifeTotal(right)) => {
                let op = parse_amount_cmp(operator)?;
                Some(format!(
                    "Condition::LifeTotalCompare {{ left: LifeTotalOperand::{left:?}, op: {op}, right: LifeTotalOperand::{right:?} }}"
                ))
            }
            (NumericOperand::PreviousTurnLifeLoss { by_opponent }, NumericOperand::Constant(n))
                if matches!((operator, n), ("GT" | "NE", 0) | ("GE", 1)) =>
            {
                Some(format!(
                    "Condition::LifeLostLastTurn {{ by_opponent: {by_opponent} }}"
                ))
            }
            (
                NumericOperand::CounterPlacements { kind, by_you, on },
                NumericOperand::Constant(n),
            ) => {
                let kind = kind.map_or_else(|| "None".to_owned(), |kind| format!("Some({kind})"));
                let condition = format!(
                    "Condition::CountersPlacedThisTurn {{ kind: {kind}, by_you: {by_you}, on: CounterPlacementSubject::{on:?} }}"
                );
                match (operator, n) {
                    ("GT" | "NE", 0) | ("GE", 1) => Some(condition),
                    ("EQ" | "LE", 0) | ("LT", 1) => Some(format!("Condition::Not(&{condition})")),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn numeric_operand(&self, value: &str) -> Option<NumericOperand> {
        let value = value.trim();
        let raw = self.svars.get(value).map_or(value, String::as_str).trim();
        Some(match raw {
            "Count$YourLifeTotal" => NumericOperand::LifeTotal(LifeTotalOperand::You),
            "PlayerCountOpponents$LowestLifeTotal" => {
                NumericOperand::LifeTotal(LifeTotalOperand::LowestOpponent)
            }
            "PlayerCountOpponents$HighestLifeTotal" => {
                NumericOperand::LifeTotal(LifeTotalOperand::HighestOpponent)
            }
            "PlayerCountPropertyYou$LifeLostLastTurn" => {
                NumericOperand::PreviousTurnLifeLoss { by_opponent: false }
            }
            "PlayerCountOpponents$LifeLostLastTurn" => {
                NumericOperand::PreviousTurnLifeLoss { by_opponent: true }
            }
            raw if raw.starts_with("Count$CountersAddedThisTurn ") => {
                return counter_placement_operand(raw);
            }
            _ => NumericOperand::Constant(
                raw.strip_prefix("Number$")
                    .unwrap_or(raw)
                    .trim()
                    .parse()
                    .ok()?,
            ),
        })
    }

    pub(super) fn take_life_total_line_condition(&self, params: &mut Params) -> Option<String> {
        // An opponent who is ahead in life is `zones_opponent_ahead`.
        if params.peek("ConditionLifeTotal") != Some("You")
            || self.zones_prints(&["if an opponent has more life than you"])
        {
            return None;
        }
        let condition = self
            .numeric_svar_condition("Count$YourLifeTotal", params.peek("ConditionLifeAmount")?)?;
        let mut remaining = params.clone();
        remaining.take("ConditionLifeTotal");
        remaining.take("ConditionLifeAmount");
        remaining.take("ConditionDescription");
        if !remaining.exhausted() {
            return None;
        }
        *params = remaining;
        Some(condition)
    }
}

fn counter_placement_operand(raw: &str) -> Option<NumericOperand> {
    let mut fields = raw
        .strip_prefix("Count$CountersAddedThisTurn ")?
        .split_whitespace();
    let kind = match fields.next()? {
        "Any" => None,
        kind => Some(counter_kind(kind)?),
    };
    let by_you = match fields.next()? {
        "You" => true,
        "Player" => false,
        _ => return None,
    };
    let on = match fields.next()? {
        "Card.Self" => CounterPlacementSubject::Source,
        "Creature" => CounterPlacementSubject::Creature,
        "Permanent.YouCtrl" => CounterPlacementSubject::YourPermanent,
        _ => return None,
    };
    if fields.next().is_some() {
        return None;
    }
    Some(NumericOperand::CounterPlacements { kind, by_you, on })
}
