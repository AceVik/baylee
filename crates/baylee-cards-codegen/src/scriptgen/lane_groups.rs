//! Lane "targets", December 2026: what one target may do, done to a group of
//! them, and targets measured by something of their own controller's.

use super::{Chain, Params, Tx};

const EXCHANGE: &str = "Effect::ExchangeControl";
const DISTINCT: &str = "TargetConstraint::DistinctFromPriorTargetGroups";
const OWN_GRAVEYARD: &str = "Filter::CmcAtMostControllersGraveyard";

impl Chain {
    /// Whether its one group may hold more than one target.
    fn targets_a_group(&self) -> bool {
        self.target_up_to.is_some_and(|most| most > 1)
            || self.target_exact.is_some_and(|n| n > 1)
            || self.target_range.is_some()
            || self.target_is_x
            || self.target_up_to_x
    }

    /// "Exchange control of two target creatures" beside other modes: a
    /// permanent may be a target of two modes (CR 115.3), so the pair is one
    /// group of its mode rather than two that shun every earlier one.
    pub(super) fn pair_in_one_group(&mut self) -> bool {
        let pair = self.target.is_some()
            && self.target == self.second_target
            && self.second_target_constraint == Some(DISTINCT)
            && self.target_constraint.is_none()
            && self.effects == [EXCHANGE];
        if pair {
            self.second_target = None;
            self.second_target_constraint = None;
            self.target_exact = Some(2);
        }
        pair
    }
}

impl Tx<'_> {
    /// "Exile up to one target … for each counter on it until this leaves the
    /// battlefield": each of them is exiled with the source, and all return.
    pub(super) fn lane_group_exiled(&self, chain: &Chain) -> bool {
        !self.on_a_spell
            && (chain.target_constraint == Some("TargetConstraint::OnePerPlayer")
                || chain.targets_a_group())
    }

    /// "Each of X target creatures gains protection from the color of your
    /// choice": one color, chosen once, for all of them.
    pub(super) fn lane_group_protection(p: &Params) -> bool {
        p.peek("Gains") == Some("Choice")
            && p.peek("Choices") == Some("AnyColor")
            && p.peek("Duration").is_none()
    }

    /// The effects of such a line.
    pub(super) fn lane_group_protected(p: &mut Params) -> Vec<String> {
        p.take("Gains");
        p.take("Choices");
        vec![
            "Effect::ChooseColor".to_string(),
            "Effect::GrantProtectionFromChosenColorUntilEot { filter: &Filter::This }".to_string(),
        ]
    }

    /// "Any number of target creatures become the color of your choice": how
    /// many the line targets, for a reader that took one. `false` where the
    /// number is not said.
    pub(super) fn lane_group_recolored(
        &self,
        valid: &str,
        p: &mut Params,
        chain: &mut Chain,
    ) -> bool {
        let Some(most) = p.peek("TargetMax").map(str::trim) else {
            return false;
        };
        let every = self
            .svars
            .get(most)
            .and_then(|def| def.trim().strip_prefix("Count$Valid "))
            .is_some_and(|counted| counted.trim() == valid.trim());
        if p.peek("TargetMin") != Some("0") || !every {
            return false;
        }
        p.take("TargetMin");
        p.take("TargetMax");
        chain.target_up_to = Some(u8::MAX);
        true
    }

    /// "… with mana value less than or equal to the number of cards in its
    /// controller's graveyard", joined to the target the line reads as.
    pub(super) fn lane_group_measured(
        &mut self,
        spec: String,
        valid: &str,
        p: &mut Params,
    ) -> Option<String> {
        match p.peek("TargetsWithControllerProperty") {
            None => return Some(spec),
            Some("cmcLECardsInGraveyard") => {}
            Some(other) => {
                let other = other.to_string();
                return self.deny(format!("`TargetsWithControllerProperty$ {other}`"));
            }
        }
        let kind = ["TargetSpec::Spell(", "TargetSpec::Object("]
            .into_iter()
            .find(|kind| spec.starts_with(kind))?;
        p.take("TargetsWithControllerProperty");
        let joined = match self.filter_expr(valid)?.as_str() {
            "Filter::Any" => OWN_GRAVEYARD.to_string(),
            base => format!("Filter::And(&[{base}, {OWN_GRAVEYARD}])"),
        };
        let name = self.body.filter_static("TARGET", &joined);
        Some(format!("{kind}&{name})"))
    }

    /// "Up to X target creatures, where X is one plus the number of cards named
    /// … in all graveyards as you cast this spell": the bound is read as the
    /// targets are chosen, which is while the spell is cast (CR 601.2c), so
    /// the plain count is the count then. A count of what a target's player
    /// has is left alone: it is not known yet.
    pub(super) fn lane_group_as_cast(&self, def: &str) -> Option<String> {
        if !self.on_a_spell || def.contains("Target") {
            return None;
        }
        [
            ("Count$LastStateGraveyardWithFallback ", "ValidGraveyard"),
            ("Count$LastStateBattlefieldWithFallback ", "Valid"),
        ]
        .into_iter()
        .find_map(|(head, zone)| {
            let counted = def.strip_prefix(head)?.replace('_', " ");
            Some(format!("Count${zone} {counted}"))
        })
    }

    /// The bounds of a target, said once more on the line of its trigger: one
    /// target is what the ability's own line says without them.
    pub(super) fn lane_group_one_on_the_trigger(p: &mut Params) {
        if p.peek("TargetMin") == Some("1") && p.peek("TargetMax") == Some("1") {
            p.take("TargetMin");
            p.take("TargetMax");
        }
    }
}
