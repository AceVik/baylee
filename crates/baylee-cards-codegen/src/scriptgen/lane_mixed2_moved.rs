//! Wordings of the lane "mixed2" whose later sentences speak of what an earlier
//! one moved: "that creature gains haste", "if you do", "a card that player
//! milled this way". Each function answers `None` for a wording that is not its
//! own, so the reader that called it goes on.

use super::{Chain, Params, Tx};

/// `ConditionDefined$ Remembered | ConditionPresent$ Card`: something was moved.
fn only_if_moved(p: &mut Params) -> bool {
    match p.take("ConditionDefined").as_deref() {
        None => !p.has("ConditionPresent"),
        Some("Remembered") => p.take("ConditionPresent").as_deref() == Some("Card"),
        Some(_) => false,
    }
}

impl Tx<'_> {
    /// A step that moves cards, with the steps behind it that speak of them,
    /// or an `Effect` line (`lane_mixed2_effects`).
    pub(super) fn lane_mixed2_moved(
        &mut self,
        api: &str,
        p: &Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if self.capture_scope.is_some() {
            return None;
        }
        let before = self.mark(chain);
        let said = sub.clone();
        let mut step = p.clone();
        step.take("IsCurse");
        let read = match (api, p.peek("Origin"), p.peek("Destination")) {
            ("ChangeZone", Some("Graveyard"), Some("Exile")) => {
                self.moved_to_be_copied(&mut step, sub, chain)
            }
            ("Mill", None, None) => self.moved_by_milling(&mut step, sub),
            ("Effect", None, None) => self.lane_mixed2_effect(&mut step, chain),
            _ => None,
        }
        .filter(|_| step.exhausted());
        let read = if read.is_some() {
            read
        } else {
            self.put_back(&before, chain);
            sub.clone_from(&said);
            step = p.clone();
            step.take("IsCurse");
            self.lane_mixed2_among(api, &mut step, sub, chain)
                .filter(|_| step.exhausted())
        };
        if read.is_some() {
            return read;
        }
        self.put_back(&before, chain);
        sub.clone_from(&said);
        step = p.clone();
        let read = self
            .lane_mixed2_several(api, &mut step, sub, chain)
            .filter(|_| step.exhausted());
        if read.is_none() {
            self.put_back(&before, chain);
            *sub = said;
        }
        read
    }

    /// The next step, without the name of the one behind it.
    pub(super) fn moved_next(&self, sub: &mut Option<String>) -> Option<(String, Params)> {
        let (api, mut step) = self.named_step(sub.take().as_deref())?;
        *sub = step.take("SubAbility");
        Some((api, step))
    }

    /// The end of what is remembered. What an ability remembers and never
    /// forgets would still be there the next time it resolves.
    pub(super) fn moved_forgets(&self, sub: &mut Option<String>) -> Option<()> {
        let (api, mut last) = self.moved_next(sub)?;
        if api != "Cleanup" || last.take("ClearRemembered").as_deref() != Some("True") {
            return None;
        }
        last.take("ClearImprinted");
        last.exhausted().then_some(())
    }

    /// A line that stands for itself and targets nothing.
    pub(super) fn moved_apart(&mut self, spec: &str) -> Option<Vec<String>> {
        let mut apart = Chain::default();
        self.chain(spec, &mut apart)?;
        (apart.target.is_none() && !apart.effects.is_empty()).then_some(apart.effects)
    }

    /// "Exile up to one target instant or sorcery card from your graveyard. If a
    /// card is exiled this way, that creature gains 'Whenever this creature
    /// deals combat damage to a player, copy the exiled card. You may cast the
    /// copy without paying its mana cost.'"
    fn moved_to_be_copied(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        p.take("Origin");
        p.take("Destination");
        let target = chain.target.clone()?;
        if !target.starts_with("TargetSpec::CardInGraveyard(")
            || !Self::zones_aims_at_one(chain)
            || p.take("RememberChanged").as_deref() != Some("True")
        {
            return None;
        }
        let (api, mut gain) = self.moved_next(sub)?;
        if api != "Animate"
            || !only_if_moved(&mut gain)
            || !matches!(
                gain.take("Defined").as_deref(),
                Some("TriggeredCardLKICopy" | "TriggeredCard")
            )
            || self.trigger_mode.as_deref() != Some("ChangesZone")
            || gain.take("Duration").as_deref() != Some("Permanent")
            || gain.take("ImprintCards").as_deref() != Some("Remembered")
        {
            return None;
        }
        let watch = gain.take("Triggers")?;
        self.moved_forgets(sub)?;
        if !gain.exhausted() {
            return None;
        }
        let (mode, mut watch) = Params::parse(self.svars.get(watch.trim())?)?;
        watch.drop_prose();
        let body = watch.take("Execute")?;
        if mode != "DamageDone"
            || watch.take("ValidSource").as_deref() != Some("Card.Self")
            || watch.take("ValidTarget").as_deref() != Some("Player")
            || watch.take("CombatDamage").as_deref() != Some("True")
            || !matches!(
                watch.take("TriggerZones").as_deref(),
                None | Some("Battlefield")
            )
            || !watch.exhausted()
        {
            return None;
        }
        let mut body = Some(body);
        let (api, mut copy) = self.moved_next(&mut body)?;
        if api != "Play"
            || body.is_some()
            || copy.take("Defined").as_deref() != Some("Imprinted")
            || copy.take("ValidZone").as_deref() != Some("Exile")
            || copy.take("CopyCard").as_deref() != Some("True")
            || copy.take("ValidSA").as_deref() != Some("Spell")
            || copy.take("WithoutManaCost").as_deref() != Some("True")
            || copy.take("Optional").as_deref() != Some("True")
            || !copy.exhausted()
        {
            return None;
        }
        let gained = self.body.ability_static(
            "GRANTED_TRIGGER_",
            "triggered!(Trigger::DealsCombatDamageToPlayer(&Filter::This), &[Effect::Play { \
             source: PlaySource::OfGrant, filter: &Filter::Any, controller: PlayerRel::You, \
             count: PlayCount::One, cost: PlayCostMode::WithoutPayingManaCost, \
             cast_only: true, copy: true, exile_instead_of_graveyard: false, optional: true }])",
        );
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::exile({target})], \
             then: &[Effect::GrantAboutRemembered {{ target: TargetSpec::EventObject, \
             ability: &{gained} }}] }}"
        )])
    }

    /// "Each player mills that many cards. For each player, you may cast a card
    /// that player milled this way without paying its mana cost." The card is
    /// found wherever the milling put it, as long as that is a public zone
    /// (CR 701.17c).
    fn moved_by_milling(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("Defined").as_deref() != Some("Player")
            || p.take("RememberMilled").as_deref() != Some("True")
        {
            return None;
        }
        let count = p.take("NumCards")?;
        let (api, mut each) = self.moved_next(sub)?;
        if api != "RepeatEach" || each.take("RepeatPlayers").as_deref() != Some("Player") {
            return None;
        }
        let mut choice = Some(each.take("RepeatSubAbility")?);
        let (api, mut choose) = self.moved_next(&mut choice)?;
        if !each.exhausted()
            || choice.is_some()
            || api != "ChooseCard"
            || choose.take("Defined").as_deref() != Some("You")
            || choose.take("Choices").as_deref()
                != Some("Card.IsRemembered+nonLand+ControlledBy Remembered")
            || choose.take("ChoiceZone").as_deref() != Some("Graveyard")
            || choose.take("ImprintChosen").as_deref() != Some("True")
            || !choose.exhausted()
        {
            return None;
        }
        let (api, mut cast) = self.moved_next(sub)?;
        if api != "Play"
            || cast.take("Valid").as_deref() != Some("Card.IsImprinted")
            || cast.take("ValidZone").as_deref() != Some("Graveyard")
            || cast.take("Amount").as_deref() != Some("All")
            || cast.take("ValidSA").as_deref() != Some("Spell")
            || cast.take("WithoutManaCost").as_deref() != Some("True")
            || cast.take("Optional").as_deref() != Some("True")
            || !cast.exhausted()
        {
            return None;
        }
        self.moved_forgets(sub)?;
        let count = self.amount_or_count_ext(&count)?;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::Mill {{ target: PlayerRel::EachPlayer, \
             amount: {count} }}], then: &[Effect::ForEachPlayer {{ \
             players: PlayerRel::EachPlayer, effects: &[Effect::Play {{ \
             source: PlaySource::Remembered, filter: &Filter::OwnedBy(PlayerRel::EventPlayer), \
             controller: PlayerRel::You, count: PlayCount::One, \
             cost: PlayCostMode::WithoutPayingManaCost, cast_only: true, copy: false, \
             exile_instead_of_graveyard: false, optional: true }}] }}] }}"
        )])
    }
}
