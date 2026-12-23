//! What the lane "targets" of December 2026 reads beside the older files:
//! targets of reflexive triggers, and instances of "target" that are neither
//! the first nor a repetition of it.

use super::{Chain, Params, Tx, counter_kind};

/// How an effect names the player its line targets ([`Tx::effect_target_of`]).
const THAT_PLAYER: &str = "TargetSpec::Player(PlayerRel::Chosen)";

/// A rules line with the space its writer left out before a bar put back
/// (`SubAbility$ Next| Description$ …`): the parameters are split at " | ".
pub(super) fn spaced_bars(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some((before, after)) = rest.split_once("| ") {
        out.push_str(before);
        let starts_a_parameter = after.split_once('$').is_some_and(|(key, _)| {
            !key.is_empty() && key.chars().all(|letter| letter.is_ascii_alphanumeric())
        });
        if starts_a_parameter && !out.is_empty() && !out.ends_with([' ', '|']) {
            out.push(' ');
        }
        out.push_str("| ");
        rest = after;
    }
    out.push_str(rest);
    out
}

impl Tx<'_> {
    /// "When you do, it deals 7 damage divided as you choose among one or two
    /// targets": the body of a reflexive or delayed trigger that divides, whose
    /// targets and shares are asked as it goes on the stack (CR 603.3d, 603.12).
    ///
    /// `None` leaves the body to the ordinary reader, untouched.
    pub(super) fn lane_targets_divided_body(
        &mut self,
        body: &str,
        chain: &mut Chain,
    ) -> Option<()> {
        if !body.contains("DividedAsYouChoose$") {
            return None;
        }
        let statics = self.body.statics.len();
        let unclaimed = self.unclaimed.borrow().clone();
        // Such a trigger has no X of its own (`DivisionAmount::XPlus`).
        let had_x = std::mem::replace(&mut self.has_x, false);
        let mut divided = Chain::default();
        let read = self.wave28a_divided_damage_trigger_chain(body, &mut divided);
        self.has_x = had_x;
        if read.is_none() {
            self.body.statics.truncate(statics);
            *self.unclaimed.borrow_mut() = unclaimed;
            return None;
        }
        *chain = divided;
        Some(())
    }

    /// "Put a +1/+1 counter on each creature target player controls": one sweep
    /// over what the player this line targets controls, all of it at once.
    pub(super) fn lane_targets_counters_on_their_permanents(
        &mut self,
        p: &mut Params,
    ) -> Option<Vec<String>> {
        let valid = p.take("ValidCards")?;
        // A controller or an owner of its own beside the targeted one is
        // another sentence.
        if valid.contains("Ctrl") || valid.contains("Own") || valid.contains("ControlledBy") {
            return self.deny(format!("counters of a targeted player on `{valid}`"));
        }
        let code = p.take("CounterType")?;
        let Some(kind) = counter_kind(&code) else {
            return self.deny(format!("counter `{code}`"));
        };
        let amount = self.amount_or_count_ext(p.take("CounterNum").as_deref().unwrap_or("1"))?;
        p.take("IsCurse");
        let base = self.filter_expr(&valid)?;
        let filter = self.body.filter_static(
            "THEIR_COUNTERS",
            &format!("Filter::And(&[{base}, Filter::ControlledBy(PlayerRel::Chosen)])"),
        );
        Some(vec![format!(
            "Effect::AddCounterFilter {{ filter: &{filter}, kind: {kind}, amount: {amount} }}"
        )])
    }

    /// "Each creature target player controls phases out", all of them at once.
    /// `None` leaves the line to the ordinary reader.
    pub(super) fn lane_targets_phase_theirs_out(
        &mut self,
        valid: &str,
        target: Option<&str>,
        p: &Params,
    ) -> Option<Vec<String>> {
        if target != Some(THAT_PLAYER) || p.has("Defined") {
            return None;
        }
        let (whose, valid) = self.extract_battlefield_ctrl_atom(valid, true)?;
        if whose != "PlayerRel::Chosen" {
            return None;
        }
        let base = self.filter_expr(&valid)?;
        let filter = self.body.filter_static(
            "THEIRS",
            &format!("Filter::And(&[{base}, Filter::ControlledBy({whose})])"),
        );
        Some(vec![format!("Effect::PhaseOutFilter(&{filter})")])
    }

    /// "Target creature phases out. If this spell was kicked, each creature
    /// target player controls phases out instead": two lines whose targets
    /// exclude each other, one target each. The kicked line's requirement takes
    /// the place of the spell's own (`FaceDef::kicked_targets`, CR 702.33g), and
    /// each line's instructions stand in their branch.
    ///
    /// Two lines that do the same to their targets are read before this, as
    /// one instruction ([`Tx::try_kicked_target_replacement`]). `None` leaves
    /// both lines to the ordinary reader, untouched.
    pub(super) fn lane_targets_kicked_instead(
        &mut self,
        api: &str,
        p: &Params,
        chain: &mut Chain,
    ) -> Option<()> {
        if !self.on_a_spell
            || !self.has_single_kicker
            || self.kicked_branch.is_some()
            || self.body.kicked_targets.is_some()
            || chain.target.is_some()
            || !chain.effects.is_empty()
            || self.exact_kicked_count(p) != Some((0, 1))
        {
            return None;
        }
        let later = self.svars.get(p.peek("SubAbility")?.trim())?.clone();
        let (kicked_api, mut kicked) = Params::parse(&later)?;
        let divides = kicked.has("DividedAsYouChoose");
        if (!divides && self.exact_kicked_count(&kicked) != Some((1, 0)))
            || kicked.has("SubAbility")
        {
            return None;
        }
        if kicked.peek("Condition") == Some("Kicked") {
            kicked.take("Condition");
            kicked.take("ConditionDescription");
        }
        let mut ordinary = p.clone();
        ordinary.take("SubAbility");
        let statics = self.body.statics.len();
        let unclaimed = self.unclaimed.borrow().clone();
        let read = self.one_target_line(api, ordinary).and_then(|first| {
            let second = if divides && kicked_api == "DealDamage" {
                self.lane_shield_kicked_division(&kicked)?
            } else {
                let (target, effects) = self.one_target_line(&kicked_api, kicked)?;
                (format!("TargetReq::one({target})"), effects)
            };
            Some((first, second))
        });
        let Some(((target, otherwise), (kicked_req, then))) = read else {
            self.body.statics.truncate(statics);
            self.body.kicked_targets = None;
            *self.unclaimed.borrow_mut() = unclaimed;
            return None;
        };
        chain.target = Some(target);
        self.body.kicked_targets = Some(format!("Some({kicked_req})"));
        chain.effects.push(format!(
            "Effect::IfKicked {{ then: &[{then}], otherwise: &[{otherwise}] }}"
        ));
        Some(())
    }

    /// "Counter up to two target spells", "counter up to four target spells
    /// and/or abilities": the two countering effects that take every target.
    /// A price, a memory of what was countered or another place for it is read
    /// for one spell alone.
    pub(super) fn lane_targets_counters_several(api: &str, p: &Params) -> bool {
        api == "Counter"
            && p.peek("TargetType")
                .is_some_and(|kind| kind.split(',').any(|one| one.trim() == "Spell"))
            && p.entries.iter().all(|(key, _)| {
                matches!(
                    key.as_str(),
                    "TargetType" | "ValidTgts" | "TargetMin" | "TargetMax" | "SubAbility"
                )
            })
    }

    /// What a line that names several targets does to each of them. "This" of
    /// a continuous effect is one permanent, the first target.
    pub(super) fn lane_targets_modify_each(effects: Vec<String>) -> Vec<String> {
        effects
            .into_iter()
            .map(|effect| {
                effect
                    .strip_prefix("Effect::continuous(&Filter::This, ")
                    .and_then(|rest| rest.strip_suffix(')')?.rsplit_once(", Duration::"))
                    .map(|(modifier, duration)| {
                        format!(
                            "Effect::ModifyTargets {{ modifier: {modifier}, \
                             duration: Duration::{duration} }}"
                        )
                    })
                    .unwrap_or(effect)
            })
            .collect()
    }

    /// "Two target players exchange life totals". Whether the line names
    /// exactly two is asked where its bounds are known
    /// ([`Tx::hold_to_several_players`]).
    pub(super) fn lane_targets_life_exchange(
        p: &Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        (targets_here && target == Some(THAT_PLAYER) && p.exhausted())
            .then(|| vec!["Effect::TargetPlayersExchangeLifeTotals".to_string()])
    }

    /// "Where X is the number of creatures on the battlefield as you cast this
    /// spell": the count a division makes as it is announced.
    pub(super) fn lane_targets_counted_as_cast(&mut self, definition: &str) -> Option<String> {
        let valid = definition
            .strip_prefix("Count$LastStateBattlefieldWithFallback ")
            .or_else(|| definition.strip_prefix("Count$LastStateBattlefield "))?
            .trim();
        if !self.on_a_spell || valid.contains(['$', '/']) {
            return None;
        }
        let expr = self.filter_expr(valid)?;
        let name = self.body.filter_static("COUNT", &expr);
        Some(format!(
            "Amount::CountOf {{ filter: &{name}, zone: ZoneSel::Battlefield }}"
        ))
    }

    /// "8 damage divided as you choose among X target creatures": the engine
    /// offers no X greater than the damage.
    #[allow(clippy::type_complexity)] // What `wave28a_read_divided_damage` answers.
    pub(super) fn lane_targets_x_shares(
        &mut self,
        mut p: Params,
        target: String,
        total: &str,
    ) -> Option<(Vec<String>, String, String, Option<String>)> {
        p.take("TargetMax");
        if !self.on_a_spell || !p.exhausted() {
            return self.deny("fixed divided damage among X targets with a rider".into());
        }
        let effect = format!("Effect::DealDamageDivided {{ amount: {total} }}");
        let req = format!("TargetReq::x_targets({target})");
        Some((vec![effect], target, req, None))
    }

    /// The number of targets of a line whose least and most are one kicked
    /// count: `(kicked, not kicked)`.
    fn exact_kicked_count(&self, p: &Params) -> Option<(u32, u32)> {
        let min = p.peek("TargetMin")?;
        (p.has("ValidTgts") && p.peek("TargetMax") == Some(min))
            .then(|| self.kicked_pair(min))
            .flatten()
    }

    /// One line read by itself with one target: that target and what is done.
    fn one_target_line(&mut self, api: &str, mut p: Params) -> Option<(String, String)> {
        p.take("TargetMin");
        p.take("TargetMax");
        let mut alone = Chain::default();
        self.chain(&p.to_node_spec(api), &mut alone)?;
        let plain = alone.second_target.is_none()
            && alone.third_target.is_none()
            && alone.target_up_to.is_none()
            && alone.target_exact.is_none()
            && alone.target_range.is_none()
            && alone.target_constraint.is_none()
            && !alone.target_is_x
            && !alone.target_up_to_x
            && !alone.has_times_kicked_target()
            && !alone.target_unique
            && !alone.target_distinct_mana_values
            && !alone.could_add_mana
            && !alone.moves_library
            && self.body.kicked_targets.is_none()
            && !alone.effects.is_empty();
        plain
            .then_some(alone.target)
            .flatten()
            .map(|target| (target, alone.effects.join(", ")))
    }

    /// "… Distribute three +1/+1 counters among up to three other target
    /// creatures. They gain trample": a second group of targets whose own
    /// sentences the ordinary second slot does not read. What follows the
    /// line is read with that group as its only targets, so "they" are these,
    /// and runs inside `Effect::WithSecondTarget`.
    ///
    /// A line that speaks of the first target has none here and is refused.
    pub(super) fn lane_targets_second_group(
        &mut self,
        api: &str,
        p: &Params,
        line: &str,
        chain: &mut Chain,
    ) -> Option<()> {
        if chain.target.is_none() || chain.second_target.is_some() || !p.has("ValidTgts") {
            return None;
        }
        let one_first = chain.target_up_to.is_none_or(|most| most == 1)
            && chain.target_exact.is_none()
            && chain.target_range.is_none()
            && chain.target_constraint.is_none()
            && !chain.target_is_x
            && !chain.target_up_to_x
            && !chain.has_times_kicked_target()
            && !chain.target_unique;
        // "Tap up to two target creatures. Up to two target players each draw
        // a card": the second group is several players.
        let players = chain
            .target
            .as_deref()
            .is_some_and(|spec| spec.starts_with("TargetSpec::Object("))
            && matches!(api, "Draw" | "Mill" | "Discard" | "GainLife" | "LoseLife")
            && p.has("TargetMax")
            && !p.has("SubAbility");
        let fits = match api {
            // The engine asks a trigger for the shares of its second group.
            "PutCounter" => p.has("DividedAsYouChoose") && self.trigger_mode.is_some(),
            "MultiplyCounter" => true,
            _ => false,
        };
        if !(players || fits && one_first) {
            return None;
        }
        let statics = self.body.statics.len();
        let unclaimed = self.unclaimed.borrow().clone();
        let mut group = Chain::default();
        let read = self.chain(line, &mut group).filter(|()| {
            group.target.is_some()
                && group.second_target.is_none()
                && group.third_target.is_none()
                && !group.target_is_x
                && !group.target_up_to_x
                && !group.has_times_kicked_target()
                && !group.target_unique
                && !group.target_distinct_mana_values
                && !group.could_add_mana
                && (!players
                    || group.target.as_deref().is_some_and(|spec| {
                        matches!(spec, "TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
                    }) && (group.target_up_to.is_some_and(|n| n > 1)
                        || group.target_exact.is_some_and(|n| n > 1)))
        });
        if read.is_none() {
            self.body.statics.truncate(statics);
            *self.unclaimed.borrow_mut() = unclaimed;
            return None;
        }
        chain.moves_library |= group.moves_library;
        chain.second_target = group.target;
        chain.second_target_up_to = group.target_up_to;
        chain.second_target_range = group
            .target_range
            .or_else(|| group.target_exact.map(|n| (n, n)));
        chain.second_target_constraint = group.target_constraint;
        chain.effects.push(format!(
            "Effect::WithSecondTarget(&[{}])",
            group.effects.join(", ")
        ));
        Some(())
    }
}
