//! Wordings of effects, modes and choices the card language says and no
//! older reader knew. A function that finds a wording that is not its own
//! leaves the script as it was, so the reader that called it goes on.

use super::{Params, Tx};

/// "You've been attacked this step", as a count of you.
const YOU_WERE_ATTACKED: &str = "PlayerCountPropertyYou$HasPropertyBeenAttackedThisCombat";

impl Tx<'_> {
    /// "Cast this spell only … if you've been attacked this step" (CR 601.3,
    /// CR 508.6): the clause of a `CheckSVar$` on a spell, with the keys it
    /// claimed.
    pub(super) fn lane_effects_spell_check_svar(
        &self,
        probe: &mut Params,
        name: &str,
        clauses: &mut Vec<String>,
        claimed: &mut Vec<&'static str>,
    ) -> bool {
        if self.svars.get(name.trim()).map(|raw| raw.trim()) != Some(YOU_WERE_ATTACKED)
            || !matches!(probe.peek("SVarCompare"), None | Some("GE1"))
        {
            return false;
        }
        if probe.take("SVarCompare").is_some() {
            claimed.push("SVarCompare$");
        }
        clauses.push("Condition::YouWereAttackedThisCombat".to_string());
        claimed.push("CheckSVar$");
        true
    }

    /// "Choose up to one —" on a trigger (CR 603.3c, CR 700.2b): declining is
    /// one more mode, which has no effect and no target.
    pub(super) fn lane_effects_up_to_one_mode(p: &mut Params) -> bool {
        if p.peek("MinCharmNum") != Some("0") || p.has("ChoiceRestriction") {
            return false;
        }
        p.take("MinCharmNum");
        true
    }

    /// `Announce$ X` on a modal spell whose X is the one in its mana cost:
    /// the value is announced with the cost (CR 601.2b), before the targets
    /// its modes measure by it, which is what every {X} spell does.
    pub(super) fn lane_effects_announced_x(&self, p: &mut Params) {
        if p.peek("Announce") == Some("X")
            && self.svars.get("X").map(|raw| raw.trim()) == Some("Count$xPaid")
        {
            p.take("Announce");
        }
    }
}
