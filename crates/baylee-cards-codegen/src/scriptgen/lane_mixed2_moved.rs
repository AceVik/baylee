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
            ("ChangeZone", Some("Hand"), Some("Battlefield")) => {
                self.moved_from_hand(&mut step, sub)
            }
            ("ChangeZone", Some("Graveyard"), Some("Exile")) => {
                self.moved_to_be_copied(&mut step, sub, chain)
            }
            ("Dig", None, None) => self.moved_from_tops(&mut step, sub, chain),
            ("Mill", None, None) => self.moved_by_milling(&mut step, sub),
            ("Effect", None, None) => self.lane_mixed2_effect(&mut step, chain),
            _ => None,
        }
        .filter(|_| step.exhausted());
        if read.is_none() {
            self.put_back(&before, chain);
            *sub = said;
        }
        read
    }

    /// The next step, without the name of the one behind it.
    fn moved_next(&self, sub: &mut Option<String>) -> Option<(String, Params)> {
        let (api, mut step) = self.named_step(sub.take().as_deref())?;
        *sub = step.take("SubAbility");
        Some((api, step))
    }

    /// The end of what is remembered. What an ability remembers and never
    /// forgets would still be there the next time it resolves.
    fn moved_forgets(&self, sub: &mut Option<String>) -> Option<()> {
        let (api, mut last) = self.moved_next(sub)?;
        if api != "Cleanup" || last.take("ClearRemembered").as_deref() != Some("True") {
            return None;
        }
        last.take("ClearImprinted");
        last.exhausted().then_some(())
    }

    /// "You may put a creature card from your hand onto the battlefield. That
    /// creature gains haste. At the beginning of the next end step, …"
    fn moved_from_hand(&mut self, p: &mut Params, sub: &mut Option<String>) -> Option<Vec<String>> {
        p.take("Origin");
        p.take("Destination");
        p.take("Hidden");
        if p.take("RememberChanged").as_deref() != Some("True")
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !self
                .oracle
                .to_ascii_lowercase()
                .contains(" card from your hand onto the battlefield.")
            || !self.oracle.to_ascii_lowercase().contains("you may put a")
        {
            return None;
        }
        let valid = p.take("ChangeType")?;
        let valid = Self::strip_filter_attr(&valid, "YouOwn").unwrap_or(valid);
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("FROM_HAND", &expr);
        let mut then = Vec::new();
        loop {
            if self
                .named_step(sub.as_deref())
                .is_some_and(|(api, _)| api == "Cleanup")
            {
                self.moved_forgets(sub)?;
                break;
            }
            let (api, mut step) = self.moved_next(sub)?;
            match api.as_str() {
                "Pump" => {
                    if step.take("Defined").as_deref() != Some("Remembered")
                        || step.take("KW").as_deref() != Some("Haste")
                    {
                        return None;
                    }
                    let duration = match step.take("Duration").as_deref() {
                        None => "UntilEndOfTurn",
                        Some("Permanent") => "Indefinitely",
                        Some(_) => return None,
                    };
                    then.push(format!(
                        "Effect::ModifyEvent {{ modifier: \
                         Modifier::AddKeyword(KeywordSet::HASTE), duration: Duration::{duration} }}"
                    ));
                }
                "DelayedTrigger" => then.push(self.moved_later(&mut step)?),
                _ => return None,
            }
            if !step.exhausted() {
                return None;
            }
        }
        Some(vec![format!(
            "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
             zone: ChooseZone::Hand(PlayerRel::You), filter: &{filter}, min: 0, \
             max: Amount::Fixed(1), reveal_chosen: false, \
             movement: ChooseMove::Battlefield {{ tapped: false }}, \
             not_chosen_movement: ChooseMove::None, then: &[{}], for_unchosen: &[] }}",
            then.join(", ")
        )])
    }

    /// "At the beginning of the next end step, …", about the card that was put
    /// onto the battlefield or about something else.
    fn moved_later(&mut self, step: &mut Params) -> Option<String> {
        if step.take("Mode").as_deref() != Some("Phase")
            || step.take("Phase").as_deref() != Some("End of Turn")
            || !only_if_moved(step)
        {
            return None;
        }
        let about_it = match step.take("RememberObjects").as_deref() {
            None => false,
            Some("Remembered" | "RememberedLKI") => true,
            Some(_) => return None,
        };
        let name = step.take("Execute")?;
        let effects = if about_it {
            self.moved_put_under(&name)?
        } else {
            let body = self.svars.get(name.trim())?.clone();
            if body.contains("Remembered") {
                return None;
            }
            self.moved_apart(&body)?
        };
        let remember = if about_it { "EventObject" } else { "None" };
        Some(format!(
            "Effect::RegisterDelayedTrigger {{ when: DelayedTriggerWhen::AtStep {{ \
             step: DelayedStep::EndStep, whose: None, this_turn_only: false, recurring: false }}, \
             condition: None, targets: None, remember: TriggerRemember::{remember}, \
             effects: &[{}] }}",
            effects.join(", ")
        ))
    }

    /// A line that stands for itself and targets nothing.
    fn moved_apart(&mut self, spec: &str) -> Option<Vec<String>> {
        let mut apart = Chain::default();
        self.chain(spec, &mut apart)?;
        (apart.target.is_none() && !apart.effects.is_empty()).then_some(apart.effects)
    }

    /// "Put it on the bottom of your library. When you do, …"
    fn moved_put_under(&mut self, name: &str) -> Option<Vec<String>> {
        let mut sub = Some(name.to_string());
        let (api, mut put) = self.moved_next(&mut sub)?;
        if api != "ChangeZone"
            || !matches!(
                put.take("Defined").as_deref(),
                Some("DelayTriggerRemembered" | "DelayTriggerRememberedLKI")
            )
            || put.take("Origin").as_deref() != Some("Battlefield")
            || put.take("Destination").as_deref() != Some("Library")
            || put.take("LibraryPosition").as_deref() != Some("-1")
        {
            return None;
        }
        let under = "Effect::PutOnBottomOfLibrary { target: TargetSpec::EventObject }";
        if sub.is_none() {
            return put.exhausted().then(|| vec![under.to_string()]);
        }
        if put.take("RememberChanged").as_deref() != Some("True") || !put.exhausted() {
            return None;
        }
        let (api, mut when) = self.moved_next(&mut sub)?;
        if api != "ImmediateTrigger" || !only_if_moved(&mut when) {
            return None;
        }
        let body = when.take("Execute")?;
        self.moved_forgets(&mut sub)?;
        if !when.exhausted() || sub.is_some() {
            return None;
        }
        let when = self.moved_apart(&format!("DB$ ImmediateTrigger | Execute$ {body}"))?;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{under}], then: &[Effect::IfCondition {{ \
             condition: Condition::AmountAtLeast(Amount::RememberedCount, 1), \
             then: &[{}], otherwise: &[] }}] }}",
            when.join(", ")
        )])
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

    /// "Exile the top card of two target players' libraries. For each nonland
    /// card exiled this way, its owner loses life equal to its mana value and
    /// it becomes plotted."
    fn moved_from_tops(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if !matches!(
            chain.target.as_deref(),
            Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
        ) || p.take("DigNum").as_deref() != Some("1")
            || p.take("ChangeNum").as_deref() != Some("All")
            || p.take("DestinationZone").as_deref() != Some("Exile")
            || p.take("RememberChanged").as_deref() != Some("True")
        {
            return None;
        }
        let (api, mut each) = self.moved_next(sub)?;
        if api != "RepeatEach"
            || each.take("Zone").as_deref() != Some("Exile")
            || each.take("ClearRemembered").as_deref() != Some("True")
        {
            return None;
        }
        let cards = each.take("RepeatCards")?;
        let rest = cards.strip_prefix("Card.IsRemembered")?;
        let filter = match rest.strip_prefix('+') {
            None if rest.is_empty() => "Filter::Any".to_string(),
            None => return None,
            Some(atoms) => {
                let expr = self.filter_expr_in_zone(&format!("Card.{atoms}"), true)?;
                self.body.filter_static("MOVED", &expr)
            }
        };
        let mut body = Some(each.take("RepeatSubAbility")?);
        if !each.exhausted() {
            return None;
        }
        let mut effects = Vec::new();
        while body.is_some() {
            effects.push(self.moved_card_step(&mut body)?);
        }
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::ExileTop {{ who: PlayerRel::Chosen, \
             count: Amount::Fixed(1) }}], then: &[Effect::ForEachRemembered {{ \
             filter: &{filter}, effects: &[{}] }}] }}",
            effects.join(", ")
        )])
    }

    /// One step about each of the cards in turn.
    fn moved_card_step(&self, body: &mut Option<String>) -> Option<String> {
        let (api, mut step) = self.moved_next(body)?;
        let effect = match api.as_str() {
            "LoseLife" if step.take("Defined").as_deref() == Some("RememberedOwner") => {
                let amount = step.take("LifeAmount")?;
                if self.svars.get(amount.trim())?.trim() != "Remembered$CardManaCost" {
                    return None;
                }
                "Effect::LoseLife { target: PlayerRel::OwnerOfEvent, \
                 amount: Amount::EventManaValue }"
            }
            "AlterAttribute"
                if step.take("Defined").as_deref() == Some("Remembered")
                    && step.take("Attributes").as_deref() == Some("Plotted") =>
            {
                "Effect::Plot { target: TargetSpec::EventObject }"
            }
            _ => return None,
        };
        step.exhausted().then(|| effect.to_string())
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

    /// "Copy that card X times. You may cast the copies without paying their
    /// mana costs": what is done with the exiled card, for a number that is
    /// counted.
    pub(super) fn lane_mixed2_counted_copies(&mut self, count: &str) -> Option<String> {
        let count = self.amount_or_count_ext(count)?;
        Some(format!(
            "Effect::Play {{ source: PlaySource::Remembered, filter: &Filter::Any, \
             controller: PlayerRel::You, count: PlayCount::Repeated(&{count}), \
             cost: PlayCostMode::WithoutPayingManaCost, cast_only: true, copy: true, \
             exile_instead_of_graveyard: false, optional: true }}"
        ))
    }
}
