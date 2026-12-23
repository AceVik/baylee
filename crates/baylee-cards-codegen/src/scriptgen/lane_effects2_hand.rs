//! Lines whose script spreads one printed sentence over several steps: a card
//! put from a hand with counters by what it is, a draw for each player who
//! fell short, and a permanent that changes sides with something for the
//! player who had it.

use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// "You may put a [kind or kind] card from your hand onto the
    /// battlefield. It enters with … if it's a [kind] and … if it's a
    /// [kind]": the script chooses the card first and puts it in with one
    /// step for each kind, of which the first that fits applies.
    pub(super) fn lane_effects2_put_by_kind(
        &mut self,
        p: &Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        const CHOSEN: &str = "TargetSpec::EventObject";
        let mut choose = p.clone();
        choose.take("ChoiceTitle");
        let own = choose
            .take("Choices")?
            .split(',')
            .map(|kind| kind.trim().strip_suffix(".YouOwn").map(str::to_string))
            .collect::<Option<Vec<_>>>()?
            .join(",");
        if choose.take("ChoiceZone")? != "Hand"
            || choose.take("Optional")? != "True"
            || !matches!(choose.take("Defined").as_deref(), None | Some("You"))
            || !choose.exhausted()
            || chain.target.is_some()
        {
            return None;
        }
        let filter = self.filter_expr_in_zone(&own, true)?;
        let filter = self.body.filter_static("CHOOSE", &filter);
        let mut kinds = Vec::new();
        let mut next = sub.map(str::to_string);
        while let Some((api, mut put)) = self.named_step(next.as_deref()) {
            if api != "ChangeZone" || put.peek("ConditionDefined") != Some("ChosenCard") {
                break;
            }
            put.take("ConditionDefined");
            let present = put.take("ConditionPresent")?;
            let unless = match put.take("ConditionCompare").as_deref() {
                None | Some("GE1") => false,
                Some("EQ0") => true,
                Some(_) => return None,
            };
            if !matches!(put.take("Origin").as_deref(), None | Some("Hand"))
                || put.take("Destination")? != "Battlefield"
                || put.take("Defined")? != "ChosenCard"
            {
                return None;
            }
            let mut counters = Vec::new();
            if let Some(codes) = put.take("WithCountersType") {
                let amount = self.amount_or_count_ext(&put.take("WithCountersAmount")?)?;
                for code in codes.split(',') {
                    counters.push((super::counter_kind(code)?, amount.clone()));
                }
            }
            next = put.take("SubAbility");
            if !put.exhausted() {
                return None;
            }
            let moved = Self::format_move_and_modify(
                &format!("MoveSubject::Target({CHOSEN})"),
                Some("ZoneRef::Hand"),
                false,
                false,
                false,
                None,
                counters.first(),
                &[],
                "Duration::Indefinitely",
            );
            // One instruction puts one kind of counter on what enters; what
            // is of both kinds gets the other before anything can happen.
            let mut arm = vec![moved];
            arm.extend(counters.iter().skip(1).map(|(kind, amount)| {
                format!(
                    "Effect::AddCounterFilter {{ filter: &Filter::Reference, kind: {kind}, \
                     amount: {amount} }}"
                )
            }));
            let mut kind = self.filter_expr_in_zone(&present, true)?;
            if unless {
                kind = format!("Filter::Not(&{kind})");
            }
            // Still in the hand: no step before this one put it in.
            let name = self.body.filter_static(
                "KIND",
                &format!("Filter::And(&[Filter::InZone(ZoneRef::Hand), {kind}])"),
            );
            kinds.push(format!(
                "Effect::IfEventObjectMatches {{ filter: &{name}, then: &[{}] }}",
                arm.join(", ")
            ));
        }
        if kinds.is_empty() {
            return None;
        }
        let then = kinds.join(", ");
        chain.effects.push(format!(
            "Effect::ChooseCard {{ chooser: PlayerRel::You, \
             zone: ChooseZone::Hand(PlayerRel::You), filter: &{filter}, min: 0, \
             max: Amount::Fixed(1), movement: ChooseMove::None, then: &[{then}] }}"
        ));
        // All that is left to forget is the choice itself.
        if let Some((api, mut tidy)) = self.named_step(next.as_deref())
            && api == "Cleanup"
            && tidy.take("ClearChosenCard").as_deref() == Some("True")
            && tidy.exhausted()
        {
            return Some(());
        }
        self.chain_sub_ability(next, chain)
    }

    /// The two below, with everything as it was if neither reads the line.
    pub(super) fn lane_effects2_spread_over_steps(
        &mut self,
        api: &str,
        p: &Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        let before = chain.clone();
        let statics = self.body.statics.len();
        let unclaimed = self.unclaimed.borrow().clone();
        let read = if api == "Discard" {
            self.lane_effects2_draw_for_each_short(p, sub, chain)
        } else {
            self.lane_effects2_for_who_had_it(p, sub, chain)
        };
        if read.is_none() {
            *chain = before;
            self.body.statics.truncate(statics);
            *self.unclaimed.borrow_mut() = unclaimed;
        }
        read
    }

    /// "Each opponent discards two cards. For each opponent who didn't
    /// discard two nonland cards this way, you draw a card": the script counts
    /// those players in a value of its own and draws that many at the end.
    fn lane_effects2_draw_for_each_short(
        &mut self,
        p: &Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        let mut discard = p.clone();
        if discard.take("RememberDiscarded")? != "True" {
            return None;
        }
        let who = discard.peek("Defined")?.to_string();
        let (api, mut zero) = self.named_step(sub)?;
        let counter = zero.take("SVar")?;
        if api != "StoreSVar" || zero.take("Type")? != "Number" || zero.take("Expression")? != "0" {
            return None;
        }
        let (api, mut each) = self.named_step(zero.take("SubAbility").as_deref())?;
        if api != "RepeatEach" || each.take("RepeatPlayers")? != who || !zero.exhausted() {
            return None;
        }
        let (api, mut plus) = self.named_step(each.take("RepeatSubAbility").as_deref())?;
        let (end, mut draw) = self.named_step(each.take("SubAbility").as_deref())?;
        if api != "StoreSVar"
            || plus.take("SVar")? != counter
            || plus.take("Type")? != "CountSVar"
            || plus.take("Expression")? != format!("{counter}/Plus.1")
            || !each.exhausted()
            || end != "Draw"
            || draw.take("NumCards")? != counter
            || !matches!(draw.take("Defined").as_deref(), None | Some("You"))
        {
            return None;
        }
        let of_theirs = self.svars.get(plus.take("ConditionCheckSVar")?.trim())?;
        let kind = of_theirs
            .trim()
            .strip_prefix("Remembered$Valid ")?
            .strip_suffix("+RememberedPlayerOwn")?
            .to_string();
        let enough: u32 = plus
            .take("ConditionSVarCompare")?
            .strip_prefix("LT")?
            .parse()
            .ok()?;
        let next = draw.take("SubAbility");
        if !plus.exhausted() || !draw.exhausted() {
            return None;
        }
        let players = self.wave11_player_of_line(Some(&who), chain.target.as_deref(), false)?;
        if Self::is_single_player_rel(players) {
            return None;
        }
        let filter = self.filter_expr_in_zone(&kind, true)?;
        let name = self.body.filter_static("DISCARDED", &filter);
        let before = chain.effects.len();
        let mut line = String::new();
        for (key, value) in &discard.entries {
            line.extend([" | ", key.as_str(), "$ ", value.as_str()]);
        }
        self.chain(&format!("DB$ Discard{line}"), chain)?;
        if chain.effects.len() == before {
            return None;
        }
        chain.effects.push(format!(
            "Effect::ForEachPlayer {{ players: {players}, effects: &[Effect::IfCondition {{ \
             condition: Condition::AmountAtLeast(Amount::ThisWayBy {{ \
             what: ThisWay::DiscardedMatching(&{name}), who: PlayerRel::EventPlayer }}, {enough}), \
             then: &[], otherwise: &[Effect::draw(1)] }}] }}"
        ));
        self.chain_sub_ability(next, chain)
    }

    /// "Gain control of target permanent an opponent controls. That opponent
    /// draws three cards": who had it is settled before it changes sides, so
    /// all that follows runs with that player as the event's.
    fn lane_effects2_for_who_had_it(
        &mut self,
        p: &Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        let mut only = p.clone();
        only.take("IsCurse");
        if only.take("RememberObjects")? != "TargetedController"
            || !only.exhausted()
            || !chain
                .target
                .as_deref()
                .is_some_and(|t| t.starts_with("TargetSpec::Object("))
            || chain.target_up_to.is_some()
            || chain.target_exact.is_some()
            || chain.target_range.is_some()
            || !chain.effects.is_empty()
        {
            return None;
        }
        let mut rest = Chain {
            target: chain.target.clone(),
            ..Chain::default()
        };
        let looped = std::mem::replace(&mut self.in_repeat_player, true);
        let read = self.chain_sub_ability(sub.map(str::to_string), &mut rest);
        self.in_repeat_player = looped;
        read?;
        if rest.effects.is_empty()
            || rest.target != chain.target
            || rest.second_target.is_some()
            || !rest
                .effects
                .iter()
                .any(|e| e.contains("PlayerRel::EventPlayer"))
        {
            return None;
        }
        chain.moves_library |= rest.moves_library;
        chain.effects.push(format!(
            "Effect::ForEachPlayer {{ players: PlayerRel::ControllerOfTarget, effects: &[{}] }}",
            rest.effects.join(", ")
        ));
        Some(())
    }

    /// "The Army you amassed deals damage equal to its power to each …" in the
    /// second half of a capture.
    pub(super) fn lane_effects2_army_damage(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let scope = self.capture_scope.as_ref()?;
        if !scope.single_object
            || !scope.from_battlefield
            || p.peek("DamageSource") != Some("Remembered")
            || p.peek("ConditionDefined") != Some("Remembered")
            || p.peek("ConditionPresent") != Some("Creature")
            || !matches!(p.peek("ConditionCompare"), Some("EQ1" | "GE1"))
            || self.svars.get(p.peek("NumDmg")?.trim())?.trim() != "Remembered$CardPower"
        {
            return None;
        }
        let mut line = p.clone();
        for key in [
            "ValidDescription",
            "DamageSource",
            "ConditionDefined",
            "ConditionPresent",
            "ConditionCompare",
            "NumDmg",
        ] {
            line.take(key);
        }
        let hit = self.filter_expr(&line.take("ValidCards")?)?;
        if !line.exhausted() {
            return None;
        }
        *p = line;
        let hit = self.body.filter_static("HIT", &hit);
        Some(vec![format!(
            "Effect::ForEachRemembered {{ filter: &Filter::Any, effects: &[\
             Effect::EventObjectDealsDamageEach {{ amount: Amount::EventPower, \
             filter: &{hit}, players: None, exclude_event_object: false }}] }}"
        )])
    }
}
