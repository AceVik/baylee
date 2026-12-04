use super::{Params, Tx, wave27a::parse_amount_cmp};
use baylee_cards_dsl::LifeTotalOperand;

impl Tx<'_> {
    pub(super) fn numeric_svar_condition(&self, left: &str, comparison: &str) -> Option<String> {
        let (op, right) = comparison.trim().split_at_checked(2)?;
        let op = parse_amount_cmp(op)?;
        let left = self.life_total_operand(left)?;
        let right = self.life_total_operand(right)?;
        Some(format!(
            "Condition::LifeTotalCompare {{ left: LifeTotalOperand::{left:?}, op: {op}, right: LifeTotalOperand::{right:?} }}"
        ))
    }

    fn life_total_operand(&self, value: &str) -> Option<LifeTotalOperand> {
        let value = value.trim();
        let raw = self.svars.get(value).map_or(value, String::as_str);
        match raw.trim() {
            "Count$YourLifeTotal" => Some(LifeTotalOperand::You),
            "PlayerCountOpponents$LowestLifeTotal" => Some(LifeTotalOperand::LowestOpponent),
            _ => None,
        }
    }

    pub(super) fn take_life_total_line_condition(&self, params: &mut Params) -> Option<String> {
        if params.peek("ConditionLifeTotal") != Some("You") {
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
