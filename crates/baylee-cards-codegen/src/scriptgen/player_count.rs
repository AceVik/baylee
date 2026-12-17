//! "If an opponent cast three or more spells this turn" (Mindbreak Trap,
//! Ertai's Scorn): a count of players who each meet a bound on their own,
//! compared against one — `PlayerCount<who>$Condition<bound> <property>`
//! with `SVarCompare$ GE1` (the default). One player must meet the bound
//! alone; three opponents casting one spell each are not "an opponent cast
//! three" (Mindbreak Trap's ruling of 2025-09-19). That is the highest
//! per-player figure among `who` reaching the bound.

use super::{Bound, Tx, count_bound};

impl Tx<'_> {
    /// `CheckSVar$ <var>` naming such a count, compared `cmp`.
    pub(super) fn player_count_condition(&self, var: &str, cmp: &str) -> Option<String> {
        let def = self.resolve_svar_or_inline(var)?;
        player_count_condition_of(&def, cmp)
    }
}

/// The reading of one resolved `PlayerCount…$Condition…` definition.
pub(super) fn player_count_condition_of(def: &str, cmp: &str) -> Option<String> {
    let (count, rest) = def.trim().split_once('$')?;
    let who = match count {
        "PlayerCountOpponents" => "PlayerRel::EachOpponent",
        "PlayerCountPlayers" => "PlayerRel::EachPlayer",
        _ => return None,
    };
    let (bound, property) = rest.strip_prefix("Condition")?.split_once(' ')?;
    let highest = match property.trim() {
        "SpellsCastThisTurn" => format!("Amount::HighestSpellsCastThisTurn({who})"),
        _ => return None,
    };
    let Bound::AtLeast(n) = count_bound(bound.trim())? else {
        return None;
    };
    if n == 0 {
        return None;
    }
    let one_does = format!("Condition::AmountAtLeast({highest}, {n})");
    match cmp.trim() {
        "GE1" | "GT0" => Some(one_does),
        "EQ0" | "LT1" | "LE0" => Some(format!("Condition::Not(&{one_does})")),
        _ => None,
    }
}
