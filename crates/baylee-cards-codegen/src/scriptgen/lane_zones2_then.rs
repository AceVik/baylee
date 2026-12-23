//! What a card does with, or because of, the cards one of its lines has just
//! discarded, sacrificed, revealed or exiled from a graveyard.
use super::lane_zones2::Aim;
use super::{Chain, Params, Tx};

/// `Creature.IsRemembered+cmcEQ1` without the memory.
fn forgotten(valid: &str) -> Option<String> {
    let mut kinds = Vec::new();
    for one in valid.split(',') {
        let (kind, atoms) = one.trim().split_once('.')?;
        let atoms: Vec<&str> = atoms.split('+').collect();
        let kept: Vec<&str> = atoms
            .iter()
            .copied()
            .filter(|atom| *atom != "IsRemembered")
            .collect();
        if kept.len() + 1 != atoms.len() {
            return None;
        }
        kinds.push(if kept.is_empty() {
            kind.to_string()
        } else {
            format!("{kind}.{}", kept.join("+"))
        });
    }
    Some(kinds.join(","))
}

/// `then` for the cards `first` touched.
fn captured(first: &[String], then: &[String]) -> String {
    format!(
        "Effect::CaptureAffected {{ first: &[{}], then: &[{}] }}",
        first.join(", "),
        then.join(", ")
    )
}

impl Tx<'_> {
    /// Whether `name` counts the remembered cards.
    fn zones2_counts_them(&self, name: Option<&str>) -> bool {
        name.and_then(|name| self.svars.get(name.trim()))
            .is_some_and(|said| matches!(said.trim(), "Remembered$Amount" | "Count$RememberedSize"))
    }

    /// Ends the memory of a line, which nothing may read later.
    fn zones2_forgets(&self, sub: &mut Option<String>) -> Option<()> {
        let (api, mut p) = self.named_step(sub.take().as_deref())?;
        for key in ["ClearRemembered", "ClearImprinted", "ClearChosenCard"] {
            if !matches!(p.take(key).as_deref(), None | Some("True")) {
                return None;
            }
        }
        *sub = p.take("SubAbility");
        (api == "Cleanup" && p.exhausted()).then_some(())
    }

    /// What the reader makes of a line by itself, with the targets `chain`
    /// has already.
    fn zones2_plain(&mut self, spec: &str, chain: &Chain) -> Option<Vec<String>> {
        let mut own = chain.clone();
        own.effects.clear();
        self.chain(spec, &mut own)?;
        (own.target == chain.target && !own.effects.is_empty()).then_some(own.effects)
    }

    /// "Exile a card at random from your graveyard. You may play that card
    /// this turn."
    pub(super) fn zones2_exiles_at_random_then_plays(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        if !aim.is_nobody()
            || p.take("Hidden")? != "True"
            || p.take("Origin")? != "Graveyard"
            || p.take("Destination")? != "Exile"
            || p.take("RememberChanged")? != "True"
            || p.take("AtRandom")? != "True"
            || !matches!(p.take("DefinedPlayer").as_deref(), None | Some("You"))
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !matches!(p.take("Mandatory").as_deref(), None | Some("True"))
            || !self.zones2_prints(&[
                "at random from your graveyard",
                "from your graveyard at random",
            ])
        {
            return None;
        }
        let valid = p.take("ChangeType")?.replace(".YouOwn", "");
        let filter = if valid == "Card" {
            "Filter::Any".to_string()
        } else {
            let expr = self.filter_expr_in_zone(&valid, true)?;
            self.body.filter_static("CHOOSE", &expr)
        };
        let permission = self.zones2_permission(sub, aim, false, "PlayerRel::You")?;
        Some(vec![captured(
            &[format!(
                "Effect::ChooseCardConstrained {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Graveyard(PlayerRel::You), filter: &{filter}, min: 1, \
                 max: Amount::Fixed(1), at_random: true, distinct_names: false, \
                 reveal_chosen: false, movement: ChooseMove::Exile, then: &[] }}"
            )],
            &[format!(
                "Effect::GrantRememberedExilePermission {{ filter: &Filter::Any, \
                 permission: {permission} }}"
            )],
        )])
    }

    /// "Sacrifice any number of artifacts, enchantments, and/or tokens.
    /// Return that many creature cards from your graveyard to the
    /// battlefield."
    pub(super) fn zones2_sacrifices_and_returns_as_many(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || p.take("Optional")? != "True"
            || p.take("RememberSacrificed")? != "True"
            || !self.zones2_prints(&["sacrifice any number of "])
            || !self.zones2_prints(&["return that many "])
        {
            return None;
        }
        let valid = p.take("SacValid")?;
        let all_of_them = valid
            .split(',')
            .map(|one| {
                let mark = if one.contains('.') { '+' } else { '.' };
                format!("{one}{mark}YouCtrl")
            })
            .collect::<Vec<_>>()
            .join(",");
        if self.svars.get(p.take("Amount")?.trim())?.trim() != format!("Count$Valid {all_of_them}")
        {
            return None;
        }
        let (api, mut back) = self.named_step(sub.take().as_deref())?;
        if api != "ChangeZone"
            || back.take("Origin")? != "Graveyard"
            || back.take("Destination")? != "Battlefield"
            || back.take("Hidden")? != "True"
            || back.take("Mandatory")? != "True"
            || !self.zones2_counts_them(back.take("ChangeNum").as_deref())
        {
            return None;
        }
        let returned = back.take("ChangeType")?.replace(".YouOwn", "");
        *sub = back.take("SubAbility");
        self.zones2_forgets(sub)?;
        if !back.exhausted() {
            return None;
        }
        let expr = self.filter_expr(&valid)?;
        let paid = self.body.filter_static("SACRIFICE", &expr);
        let expr = self.filter_expr_in_zone(&returned, true)?;
        let returned = self.body.filter_static("RETURNED", &expr);
        Some(vec![
            format!("Effect::SacrificeAnyNumber {{ who: PlayerRel::You, filter: &{paid} }}"),
            format!(
                "Effect::ChooseWith {{ by: PlayerRel::You, count: \
                 Some(ChosenCount::Of(Amount::ThisWay(ThisWay::SacrificedCount))), most: None, \
                 effect: &Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Graveyard(PlayerRel::You), filter: &{returned}, min: 1, \
                 max: Amount::ThisWay(ThisWay::SacrificedCount), reveal_chosen: false, \
                 movement: ChooseMove::Battlefield {{ tapped: false }}, \
                 not_chosen_movement: ChooseMove::None, then: &[], for_unchosen: &[] }} }}"
            ),
        ])
    }

    /// "Discard a card at random. If you do, [this] deals damage equal to
    /// that card's mana value to each creature. You may repeat this process
    /// any number of times." No card, no damage.
    pub(super) fn zones2_discards_and_burns(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if p.take("RepeatOptional")? != "True"
            || !self.zones2_prints(&["you may repeat this process any number of times"])
            || !self.zones2_prints(&["damage equal to that card's mana value to each "])
        {
            return None;
        }
        let (api, mut first) = self.named_step(p.take("RepeatSubAbility").as_deref())?;
        if api != "Discard"
            || !matches!(first.take("Defined").as_deref(), None | Some("You"))
            || !matches!(first.take("NumCards").as_deref(), None | Some("1"))
            || first.take("Mode")? != "Random"
            || first.take("RememberDiscarded")? != "True"
        {
            return None;
        }
        let (api, mut burn) = self.named_step(first.take("SubAbility").as_deref())?;
        if api != "DamageAll"
            || !first.exhausted()
            || self.svars.get(burn.take("NumDmg")?.trim())?.trim() != "Remembered$CardManaCost"
            || !self.zones2_counts_them(burn.take("ConditionCheckSVar").as_deref())
            || burn.take("ConditionCompare")? != "GE1"
        {
            return None;
        }
        let expr = self.filter_expr(&burn.take("ValidCards")?)?;
        let filter = self.body.filter_static("DAMAGED", &expr);
        let mut next = burn.take("SubAbility");
        self.zones2_forgets(&mut next)?;
        if next.is_some() || !burn.exhausted() {
            return None;
        }
        let pass = captured(
            &[
                "Effect::DiscardRandom { who: PlayerRel::You, count: Amount::Fixed(1) }"
                    .to_string(),
            ],
            &[format!(
                "Effect::DealDamageEach {{ filter: &{filter}, amount: Amount::RememberedManaValue }}"
            )],
        );
        Some(vec![format!(
            "Effect::RepeatProcess {{ effects: &[{pass}], max_times: None, pre_condition: None, \
             post_condition: None, optional: true, optional_before_first: false, \
             per_pass_this_way: true }}"
        )])
    }

    /// "Each player discards all the cards in their hand, then draws that
    /// many cards": every player discards before the first one draws.
    pub(super) fn zones2_each_draws_what_they_discarded(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("RepeatPlayers")? != "Player"
            || !self.zones2_prints(&[
                "each player discards all the cards in their hand, then draws that many cards",
            ])
        {
            return None;
        }
        let (api, mut all) = self.named_step(p.take("RepeatSubAbility").as_deref())?;
        if api != "Discard"
            || all.take("Defined")? != "Player.IsRemembered"
            || all.take("Mode")? != "Hand"
            || all.take("RememberDiscarded")? != "True"
        {
            return None;
        }
        for name in [all.take("SubAbility"), sub.take()] {
            let (api, mut draw) = self.named_step(name.as_deref())?;
            if api != "Draw"
                || draw.take("Defined")? != "Player.IsRemembered"
                || !self.zones2_counts_them(draw.take("NumCards").as_deref())
            {
                return None;
            }
            let mut next = draw.take("SubAbility");
            self.zones2_forgets(&mut next)?;
            if next.is_some() || !draw.exhausted() {
                return None;
            }
        }
        all.exhausted().then(|| {
            vec![
                "Effect::DiscardHand { who: PlayerRel::EachPlayer }".to_string(),
                "Effect::ForEachPlayer { players: PlayerRel::EachPlayer, effects: \
                 &[Effect::DrawCardsFor { amount: Amount::ThisWayBy { what: \
                 ThisWay::Discarded, who: PlayerRel::EventPlayer }, who: \
                 PlayerRel::EventPlayer }] }"
                    .to_string(),
            ]
        })
    }

    /// "Discard all the cards in your hand, then draw that many cards. You
    /// may choose an artifact or creature card with mana value 1 you
    /// discarded this way, then do the same for … 2 and 3. Return those cards
    /// to the battlefield."
    pub(super) fn zones2_discards_then_picks(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        if !aim.is_nobody()
            || p.take("Mode")? != "Hand"
            || !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || p.take("RememberDiscarded")? != "True"
            || !self.zones2_prints(&["return those cards to the battlefield"])
        {
            return None;
        }
        let (api, mut draw) = self.named_step(sub.take().as_deref())?;
        if api != "Draw"
            || !matches!(draw.take("Defined").as_deref(), None | Some("You"))
            || !self.zones2_counts_them(draw.take("NumCards").as_deref())
        {
            return None;
        }
        let mut next = draw.take("SubAbility");
        if !draw.exhausted() {
            return None;
        }
        let mut picks = Vec::new();
        let last = loop {
            let (api, mut step) = self.named_step(next.take().as_deref())?;
            next = step.take("SubAbility");
            if api != "ChooseCard" {
                break (api, step);
            }
            step.take("ChoiceTitle");
            if !matches!(step.take("Defined").as_deref(), None | Some("You"))
                || step.take("ImprintChosen")? != "True"
                || step.take("ChoiceZone")? != "Graveyard,Exile"
                || picks.len() > 7
            {
                return None;
            }
            let expr = self.filter_expr_in_zone(&forgotten(&step.take("Choices")?)?, true)?;
            let filter = self.body.filter_static("PICK", &expr);
            if !step.exhausted() {
                return None;
            }
            picks.push(format!(
                "CardPick {{ filter: &{filter}, to: ChooseMove::Battlefield {{ tapped: false }} }}"
            ));
        };
        let (api, mut back) = last;
        self.zones2_forgets(&mut next)?;
        if api != "ChangeZone"
            || picks.is_empty()
            || back.take("Defined")? != "Imprinted"
            || back.take("Origin")? != "Graveyard,Exile"
            || back.take("Destination")? != "Battlefield"
            || !back.exhausted()
        {
            return None;
        }
        *sub = next;
        Some(vec![captured(
            &["Effect::DiscardHand { who: PlayerRel::You }".to_string()],
            &[
                "Effect::DrawCards { amount: Amount::RememberedCount }".to_string(),
                format!(
                    "Effect::PickEach {{ from: PickFrom::Zone(ChooseZone::Remembered), \
                     picks: &[{}], rest: ChooseMove::None }}",
                    picks.join(", ")
                ),
            ],
        )])
    }

    /// "Then you may sacrifice it. If you do, exile the top X cards of your
    /// library, where X is the number of skewer counters on [this]. You may
    /// play those cards this turn": the counters it had (CR 608.2h).
    pub(super) fn zones2_may_sacrifice_itself_then(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        if p.take("SacValid")? != "Card.Self"
            || p.take("RememberSacrificed")? != "True"
            || p.take("Optional")? != "True"
            || !self.zones2_prints(&["you may sacrifice it. if you do, exile the top "])
        {
            return None;
        }
        let (api, mut top) = self.named_step(sub.take().as_deref())?;
        if api != "Dig"
            || top.take("ConditionDefined")? != "Remembered"
            || top.take("ConditionPresent")? != "Card"
            || !matches!(top.take("Defined").as_deref(), None | Some("You"))
            || top.take("DestinationZone")? != "Exile"
            || top.take("ChangeNum")? != "All"
            || top.take("Imprint")? != "True"
        {
            return None;
        }
        let count = self.zones2_amount(&top.take("DigNum")?)?;
        let (api, mut effect) = self.named_step(top.take("SubAbility").as_deref())?;
        if api != "Effect" || effect.take("RememberObjects")? != "Imprinted" || !top.exhausted() {
            return None;
        }
        let permission =
            self.zones2_permission_of(&mut effect, sub, aim, false, "PlayerRel::You")?;
        self.zones2_forgets(sub)?;
        let exiled = captured(
            &[format!(
                "Effect::ExileTop {{ who: PlayerRel::You, count: {count} }}"
            )],
            &[format!(
                "Effect::GrantRememberedExilePermission {{ filter: &Filter::Any, \
                 permission: {permission} }}"
            )],
        );
        Some(vec![format!(
            "Effect::MayDo {{ effects: &[Effect::SacrificeSelfThen {{ then: &[{exiled}] }}] }}"
        )])
    }

    /// "You may reveal a Dinosaur card from your hand. If you do or if you
    /// control another Dinosaur, …"
    pub(super) fn zones2_reveals_or_controls(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if p.take("Optional")? != "True"
            || p.take("RememberRevealed")? != "True"
            || !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || !self.zones2_prints(&["if you do or if you control "])
        {
            return None;
        }
        let expr = self.filter_expr_in_zone(&p.take("RevealValid")?, true)?;
        let shown = self.body.filter_static("REVEAL", &expr);
        let (api, mut then) = self.named_step(sub.take().as_deref())?;
        let gate = then.take("ConditionCheckSVar")?;
        let other = gate.trim().strip_prefix("Count$RememberedSize/Plus.")?;
        let other = self.amount_or_count_ext(other)?;
        *sub = then.take("SubAbility");
        self.zones2_forgets(sub)?;
        if then
            .entries
            .iter()
            .any(|(key, value)| key.starts_with("Condition") || value.contains("Remembered"))
        {
            return None;
        }
        let effects = self.zones2_plain(&then.to_node_spec(&api), chain)?;
        Some(vec![
            format!(
                "Effect::RevealFromHand {{ who: PlayerRel::You, filter: &{shown}, min: 0, \
                 max: Amount::Fixed(1), if_revealed: &[] }}"
            ),
            format!(
                "Effect::IfCondition {{ condition: Condition::AmountAtLeast(Amount::Sum {{ \
                 left: &Amount::ThisWay(ThisWay::Revealed(&Filter::Any)), right: &{other} }}, 1), \
                 then: &[{}], otherwise: &[] }}",
                effects.join(", ")
            ),
        ])
    }

    /// "Whenever an opponent casts a spell, you may reveal the top card of
    /// your library. If you do, counter that spell if it has the same mana
    /// value as the revealed card."
    pub(super) fn zones2_counters_its_equal(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if p.take("DigNum")? != "1"
            || p.take("Reveal")? != "True"
            || p.take("DestinationZone")? != "Library"
            || p.take("LibraryPosition")? != "0"
            || p.take("LibraryPosition2")? != "0"
            || !self.zones2_prints(&[
                "counter that spell if it has the same mana value as the revealed card",
            ])
        {
            return None;
        }
        let (api, mut then) = self.named_step(sub.take().as_deref())?;
        let equal = then
            .take("ConditionPresent")?
            .strip_prefix("Card.cmcEQ")?
            .to_string();
        if api != "Counter"
            || then.take("ConditionDefined")? != "TriggeredCard"
            || then.take("ConditionCompare")? != "GE1"
            || self.svars.get(&equal)?.trim() != "Count$TopOfLibraryCMC"
        {
            return None;
        }
        let counter = self
            .zones2_plain(&then.to_node_spec(&api), chain)?
            .join(", ");
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::PeekAndReveal {{ \
             library: PlayerRel::You, count: Amount::Fixed(1), reveal_all: true, \
             reveal_chosen: false, filter: &Filter::Any, min_pick: 0, max_pick: 0, \
             picked: PeekPickDest::StayOnTop, rest: PeekRestDest::StayInOrder, \
             if_picked: &[] }}], then: &[Effect::IfCondition {{ condition: Condition::All(&[\
             Condition::AmountAtLeast(Amount::RememberedCount, 1), \
             Condition::AmountCompare {{ left: &Amount::RememberedManaValue, \
             op: AmountCmp::Equal, right: &Amount::EventManaValue }}]), then: &[{counter}], \
             otherwise: &[] }}] }}"
        )])
    }

    /// "Look at the top card of your library. If it shares a card type with
    /// that permanent, you may reveal that card and put it into your hand."
    pub(super) fn zones2_takes_what_shares_a_type(
        &mut self,
        p: &mut Params,
    ) -> Option<Vec<String>> {
        if p.take("DigNum")? != "1"
            || p.take("ChangeNum")? != "1"
            || p.take("Optional")? != "True"
            || p.take("LibraryPosition")? != "0"
            || p.take("LibraryPosition2")? != "0"
            || p.take("ChangeValid")? != "Card.sharesCardTypeWith TriggeredCard"
            || !self.zones2_prints(&[
                "if it shares a card type with that permanent, you may reveal that card and put \
                 it into your hand",
            ])
        {
            return None;
        }
        Some(vec![
            "Effect::PeekAndReveal { library: PlayerRel::You, count: Amount::Fixed(1), \
             reveal_all: false, reveal_chosen: true, filter: \
             &Filter::SharesCardTypeWithReference, min_pick: 0, max_pick: 1, picked: \
             PeekPickDest::Hand, rest: PeekRestDest::StayInOrder, if_picked: &[] }"
                .to_string(),
        ])
    }

    /// "Reveal the top seven cards of your library, then put those cards on
    /// the bottom of your library in any order. If a card named … was
    /// revealed this way, …"
    pub(super) fn zones2_shows_and_buries(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if p.take("Reveal")? != "True"
            || p.take("RememberRevealed")? != "True"
            || p.take("ChangeNum")? != "0"
            || !matches!(
                p.take("DestinationZone2").as_deref(),
                None | Some("Library")
            )
            || !self.zones2_prints(&[
                "then put those cards on the bottom of your library in any order. if a card named ",
            ])
        {
            return None;
        }
        let count = self.zones2_amount(&p.take("DigNum")?)?;
        let (api, mut then) = self.named_step(sub.take().as_deref())?;
        if then.take("ConditionDefined")? != "Remembered" || then.take("ConditionCompare")? != "GE1"
        {
            return None;
        }
        let expr = self.filter_expr_in_zone(&then.take("ConditionPresent")?, true)?;
        let named = self.body.filter_static("NAMED", &expr);
        *sub = then.take("SubAbility");
        self.zones2_forgets(sub)?;
        let mut own = chain.clone();
        own.effects.clear();
        self.chain(&then.to_node_spec(&api), &mut own)?;
        let effects = std::mem::replace(&mut own.effects, chain.effects.clone());
        *chain = own;
        Some(vec![
            format!(
                "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, \
                 reveal_all: true, reveal_chosen: false, filter: &Filter::Any, min_pick: 0, \
                 max_pick: 0, picked: PeekPickDest::StayOnTop, \
                 rest: PeekRestDest::BottomOfLibrary {{ random: false }}, if_picked: &[] }}"
            ),
            format!(
                "Effect::IfCondition {{ condition: \
                 Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Revealed(&{named})), 1), \
                 then: &[{}], otherwise: &[] }}",
                effects.join(", ")
            ),
        ])
    }

    /// "You may discard any number of land cards", "you may discard a nonland
    /// card": chosen first, since nothing else says which kind may go.
    pub(super) fn zones2_may_discard_some(&mut self, p: &mut Params) -> Option<String> {
        if p.take("Mode")? != "TgtChoose"
            || p.take("Optional")? != "True"
            || !matches!(p.take("Defined").as_deref(), None | Some("You"))
        {
            return None;
        }
        p.take("DiscardValidDesc");
        let valid = p.take("DiscardValid")?;
        let max = match p.take("NumCards") {
            None if self.zones2_prints(&["you may discard a "]) => "Amount::Fixed(1)",
            Some(name) => {
                let mark = if valid.contains('.') { '+' } else { '.' };
                let every = format!("Count$ValidHand {valid}{mark}YouOwn");
                if self.svars.get(name.trim())?.trim() != every
                    || !self.zones2_prints(&["you may discard any number of "])
                {
                    return None;
                }
                "Amount::HandSize(PlayerRel::You)"
            }
            None => return None,
        };
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("DISCARD", &expr);
        Some(format!(
            "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
             zone: ChooseZone::Hand(PlayerRel::You), filter: &{filter}, min: 0, max: {max}, \
             reveal_chosen: false, movement: ChooseMove::None, \
             not_chosen_movement: ChooseMove::None, \
             then: &[Effect::DiscardDefined {{ cards: DefinedObjects::Found }}], \
             for_unchosen: &[] }}"
        ))
    }

    /// Whether the card a line targets in a graveyard is on the battlefield
    /// under your control once the line before is done.
    pub(super) fn zones2_came_back_yours(&self, target: Option<&str>) -> bool {
        target.is_some_and(|spec| {
            spec.starts_with("TargetSpec::CardInGraveyard(")
                && (self.zones2_prints(&[" onto the battlefield under your control"])
                    || spec.ends_with("PlayerRel::You)")
                        && self.zones2_prints(&["from your graveyard to the battlefield"]))
        })
    }
}
