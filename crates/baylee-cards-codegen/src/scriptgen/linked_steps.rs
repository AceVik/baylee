//! Readers for instructions that share a value, a turn or a group of cards.
use super::{Chain, Params, Tx};

impl Tx<'_> {
    pub(super) fn life_for_cards(&mut self, mut p: Params, chain: &mut Chain) -> Option<()> {
        let cost = p.take("Cost")?;
        let var = cost.strip_prefix("PayLife<")?.strip_suffix('>')?;
        if p.take("NumCards")? != var || !p.exhausted() {
            return None;
        }
        let amount = self.wave30_reduce_cost_amount(&self.svars.get(var)?.clone())?;
        // Only a count invariant under the life payment can be evaluated twice.
        if amount != "Amount::OpponentsDealtCombatDamageThisTurn" {
            return None;
        }
        chain.effects.push(format!("Effect::PlayerMayPayLifeThen {{ player: PlayerRel::You, life: {amount}, effects: &[Effect::DrawCards {{ amount: {amount} }}] }}"));
        Some(())
    }

    pub(super) fn turn_with_end_step(&self, p: &mut Params) -> Option<String> {
        let raw = self.svars.get(&p.take("ExtraTurnDelayedTrigger")?)?;
        let (_, mut when) = Params::parse(&format!("DB$ Trigger | {raw}"))?;
        when.drop_prose();
        let name = p.take("ExtraTurnDelayedTriggerExecute")?;
        if when.take("ThisTurn")? != "True"
            || when.take("Mode")? != "Phase"
            || when.take("Phase")? != "End of Turn"
            || when.take("Execute").is_some_and(|s| s != name)
            || !when.exhausted()
        {
            return None;
        }
        let (api, mut next) = self.named_step(Some(&name))?;
        if api != "LosesGame" || next.take("Defined")? != "You" || !next.exhausted() {
            return None;
        }
        Some("Effect::ExtraTurnWithEndStep { effects: &[Effect::LoseGame] }".into())
    }

    pub(super) fn graveyard_exile_chain(&self, mut p: Params, chain: &mut Chain) -> Option<()> {
        let player = match p.take("Defined")?.as_str() {
            "Player.Opponent" | "Opponent" => "PlayerRel::EachOpponent",
            "Player" => "PlayerRel::EachPlayer",
            "You" => "PlayerRel::You",
            _ => return None,
        };
        p.take("Origin");
        p.take("Destination");
        p.take("RememberChanged");
        let (api, mut grant) = self.named_step(p.take("SubAbility").as_deref())?;
        if p.take("ChangeType")? != "Card" || !p.exhausted() || api != "Effect" {
            return None;
        }
        let permission = self.exile_cast_permission(&mut grant)?;
        let (api, mut delay) = self.named_step(grant.take("SubAbility").as_deref())?;
        if !grant.exhausted() || api != "DelayedTrigger" {
            return None;
        }
        self.return_remaining_exile(&mut delay)?;
        chain
            .effects
            .push(format!("Effect::ExileGraveyard {{ player: {player} }}"));
        chain.effects.push(format!(
            "Effect::GrantExiledThisWayPermission({permission})"
        ));
        chain.effects.push("Effect::AtNextEndStepIfStillExiled { effects: &[Effect::ReturnDelayedExileToGraveyard] }".into());
        if let Some(name) = delay.take("SubAbility") {
            let (api, mut last) = self.named_step(Some(&name))?;
            if api != "ChangeZone"
                || last.take("Defined")? != "Self"
                || last.take("Origin")? != "Stack"
                || last.take("Destination")? != "Exile"
                || !last.exhausted()
            {
                return None;
            }
            chain.effects.push("Effect::ExileSource".into());
        }
        delay.exhausted().then_some(())
    }

    fn exile_cast_permission(&self, p: &mut Params) -> Option<String> {
        if p.take("RememberObjects")? != "Remembered" || p.take("ForgetOnMoved")? != "Exile" {
            return None;
        }
        // Some scripts use a permanent effect and rely on the delayed return
        // for expiry. The actual cast window still expires at cleanup if the
        // trigger is countered, or the end step is skipped.
        let duration = p.take("Duration")?;
        if duration != "EndOfTurn"
            && !(duration == "Permanent"
                && self.oracle.split('.').any(|sentence| {
                    let sentence = sentence.trim();
                    sentence.starts_with("You may cast ")
                        && sentence.contains("those cards this turn")
                }))
        {
            return None;
        }
        let (mode, mut st) = self.named_step(p.take("StaticAbilities").as_deref())?;
        if mode != "Continuous"
            || st.take("AffectedZone")? != "Exile"
            || st.take("MayPlay")? != "True"
            || st.take("Affected")? != "Card.nonLand+IsRemembered"
        {
            return None;
        }
        let mana = match st.take("MayPlayIgnoreType").as_deref() {
            Some("True") => ".spend_mana_as_any_type()",
            None => "",
            _ => return None,
        };
        st.exhausted()
            .then(|| format!("ExilePermission::cast(PlayWindow::ThisTurn){mana}"))
    }

    fn return_remaining_exile(&self, p: &mut Params) -> Option<()> {
        if p.take("Mode")? != "Phase"
            || p.take("Phase")? != "End of Turn"
            || p.take("RememberObjects")? != "RememberedLKI"
            || p.take("IsPresent")? != "Card.IsTriggerRemembered"
            || p.take("PresentZone")? != "Exile"
        {
            return None;
        }
        let (api, mut movement) = self.named_step(p.take("Execute").as_deref())?;
        (api == "ChangeZone"
            && movement.take("Origin")? == "Exile"
            && movement.take("Destination")? == "Graveyard"
            && movement.take("Defined")? == "DelayTriggerRememberedLKI"
            && movement.exhausted())
        .then_some(())
    }
}
