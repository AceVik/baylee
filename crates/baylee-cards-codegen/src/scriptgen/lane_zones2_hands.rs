//! Hands: a card drawn and shown, cards revealed from a hand and what they
//! are worth, a hand looked at for a spell to cast, a hand discarded.
use super::lane_zones2::Aim;
use super::{Chain, Params, Tx};

/// `first`, and what follows from the cards or players it names.
fn captured(first: &str, then: &str) -> String {
    format!("Effect::CaptureAffected {{ first: &[{first}], then: &[{then}] }}")
}

/// A card drawn and shown to everybody (CR 701.20a), kept if it is `keep`.
fn drawn_and_shown(keep: &str) -> String {
    format!("Effect::DrawRevealDiscardUnless {{ keep: &{keep} }}")
}

impl Tx<'_> {
    /// "Draw a card and reveal it."
    pub(super) fn zones2_draws_one_shown(p: &mut Params) -> Option<Vec<String>> {
        Self::zones2_says(
            p,
            &[("Reveal", "*"), ("?NumCards", "1"), ("?Defined", "You")],
        )
        .filter(|how| matches!(how[0].as_str(), "True" | "All"))
        .map(|_| vec![drawn_and_shown("Filter::Any")])
    }

    /// "Draw a card and reveal it. If it isn't a land card, discard it."
    pub(super) fn zones2_keeps_what_it_drew(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("RememberDrawn")? != "True" {
            return None;
        }
        Self::zones2_draws_one_shown(p)?;
        let caught = self.zones2_goes_on(
            sub,
            &[(
                "Discard",
                &[
                    ("Mode", "Defined"),
                    ("?Defined", "You"),
                    ("DefinedCards", "Remembered"),
                    ("ConditionDefined", "Remembered"),
                    ("ConditionPresent", "*"),
                    ("ConditionCompare", "EQ1"),
                ],
            )],
        )?;
        let keep = self.filter_expr_in_zone(caught[0].strip_prefix("Card.non")?, true)?;
        let keep = self.body.filter_static("KEPT", &keep);
        Some(vec![drawn_and_shown(&keep)])
    }

    /// "Sacrifice it unless {U} was spent to cast it."
    pub(super) fn zones2_sacrifice_unless_spent(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let caught = Self::zones2_says(p, &[("ConditionManaNotSpent", "*"), ("?Defined", "Self")])?;
        let color = super::mana_color_const(&caught[0])?;
        if !(self.on_a_spell || self.is_etb_self_trigger) {
            return None;
        }
        Some(vec![format!(
            "Effect::IfCondition {{ condition: Condition::AmountAtLeast(\
             Amount::ManaColorSpentToCast({color}), 1), then: &[], \
             otherwise: &[Effect::SacrificeSelf] }}"
        )])
    }

    /// "Reveal a creature card from your hand."
    pub(super) fn zones2_reveals_of_the_hand(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let caught = Self::zones2_says(
            p,
            &[
                ("?Defined", "You"),
                ("?NumCards", "*"),
                ("?RevealValid", "*"),
            ],
        )?;
        let n = match caught[0].as_str() {
            "" => 1,
            raw => u8::try_from(self.plain_num(raw)?).ok()?,
        };
        let filter = self.zones2_cards(&caught[1], "REVEALED")?;
        Some(vec![format!(
            "Effect::RevealFromHand {{ who: PlayerRel::You, filter: &{filter}, min: {n}, \
             max: Amount::Fixed({n}), if_revealed: &[] }}"
        )])
    }

    /// Whether the card says "look at a card at random in" somebody's hand
    /// (CR 701.20e): only the player told to look sees it, and a reveal would
    /// show it to everybody.
    pub(super) fn zones2_looks_at_random(&self) -> bool {
        self.oracle
            .to_ascii_lowercase()
            .split(['.', ':', '\n'])
            .map(str::trim)
            .any(|said| said.contains("look at ") && said.contains(" at random in "))
    }

    /// The filter for cards outside the battlefield, any of them for "".
    pub(super) fn zones2_cards(&mut self, valid: &str, name: &str) -> Option<String> {
        if matches!(valid, "" | "Card") {
            return Some("Filter::Any".to_string());
        }
        let expr = self.filter_expr_in_zone(valid, true)?;
        Some(self.body.filter_static(name, &expr))
    }

    /// "Reveal a card from your hand. Search your library for a card with
    /// the same name … Hellbent — If you have no cards in hand, instead
    /// search your library for a card, …"
    pub(super) fn zones2_reveals_or_just_searches(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let held = Self::zones2_says(
            p,
            &[
                ("RememberRevealed", "True"),
                ("?Defined", "You"),
                ("ConditionCheckSVar", "*"),
            ],
        )?;
        let caught = self.zones2_goes_on(
            sub,
            &[
                (
                    "ChangeZone",
                    &[
                        ("Origin", "Library"),
                        ("Destination", "Hand"),
                        ("ChangeType", "Remembered.sameName"),
                        ("?ChangeNum", "1"),
                        ("ConditionCheckSVar", "*"),
                    ],
                ),
                (
                    "ChangeZone",
                    &[
                        ("Origin", "Library"),
                        ("Destination", "Hand"),
                        ("ChangeType", "Card"),
                        ("?ChangeNum", "1"),
                        ("Mandatory", "True"),
                        ("ConditionCheckSVar", "*"),
                        ("ConditionSVarCompare", "LT1"),
                    ],
                ),
            ],
        )?;
        if held.iter().chain(&caught).any(|name| {
            !self.zones2_number_is(name, &["Count$ValidHand Card.YouOwn", "Count$InYourHand"])
        }) || !self.zones2_prints(&["if you have no cards in hand, instead search"])
        {
            return None;
        }
        let any = self.zones2_apart(
            "DB$ ChangeZone | Origin$ Library | Destination$ Hand | ChangeType$ Card | \
             ChangeNum$ 1 | Mandatory$ True",
            chain,
        )?;
        let same = captured(
            "Effect::RevealFromHand { who: PlayerRel::You, filter: &Filter::Any, min: 1, \
             max: Amount::Fixed(1), if_revealed: &[] }",
            "Effect::SearchLibrary { filter: &Filter::SharesNameWithRemembered, \
             finds: &[Find::HAND], optional: false }",
        );
        Some(vec![format!(
            "Effect::IfCondition {{ condition: Condition::HandSizeAtMost(0), then: &[{}], \
             otherwise: &[{same}] }}",
            any.join(", ")
        )])
    }

    /// "Reveal your hand. If cards with at least six different mana values
    /// are revealed this way, that player loses the game."
    pub(super) fn zones2_loses_to_a_hand(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        Self::zones2_says(p, &[("Defined", "You"), ("RememberRevealed", "True")])?;
        let (api, mut step) = self.named_step(sub.take().as_deref())?;
        *sub = step.take("SubAbility");
        self.zones2_forgotten(sub);
        let values = step.take("ConditionCheckSVar")?;
        let least = step.take("ConditionSVarCompare")?;
        let least: u8 = least.strip_prefix("GE")?.parse().ok()?;
        if !self.zones2_number_is(&values, &["Remembered$DifferentCardManaCost"]) {
            return None;
        }
        let then = self.zones2_apart(&step.to_node_spec(&api), chain)?;
        Some(vec![
            "Effect::RevealHand { who: PlayerRel::You }".to_string(),
            format!(
                "Effect::IfCondition {{ condition: Condition::AmountAtLeast(\
                 Amount::DistinctManaValuesInZone {{ zone: ZoneSel::HandYou, \
                 filter: &Filter::Any }}, {least}), then: &[{}], otherwise: &[] }}",
                then.join(", ")
            ),
        ])
    }

    /// "Look at that player's hand. You may cast a spell from among those
    /// cards without paying its mana cost."
    pub(super) fn zones2_casts_from_their_hand(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        let whose = p.peek("Defined").map(str::to_string);
        let who = self.wave11_player_of_line(whose.as_deref(), aim.named(), aim.is_here())?;
        Self::zones2_says(p, &[("?Defined", "*"), ("Look", "True")])?;
        let caught = self.zones2_goes_on(
            sub,
            &[(
                "Play",
                &[
                    ("Valid", "*"),
                    ("ValidZone", "Hand"),
                    ("ValidSA", "Spell"),
                    ("WithoutManaCost", "True"),
                    ("Optional", "True"),
                    ("?Controller", "You"),
                    ("?Amount", "1"),
                ],
            )],
        )?;
        let mut theirs = false;
        for atom in caught[0].strip_prefix("Card.")?.split('+') {
            match atom.split_once(' ') {
                Some(("ControlledBy" | "OwnedBy", player)) if Some(player) == whose.as_deref() => {
                    theirs = true;
                }
                None if atom == "nonLand" => {}
                _ => return None,
            }
        }
        if !theirs || !Self::is_single_player_rel(who) {
            return None;
        }
        // A land is no spell (CR 305.9).
        let spells = self.zones2_cards("Card.nonLand", "SPELLS")?;
        let mut effects = Vec::new();
        if who != "PlayerRel::Chosen" {
            effects.push(format!("Effect::ChoosePlayerFrom {{ among: {who} }}"));
        }
        effects.push("Effect::LookAtChosenHand".to_string());
        effects.push(format!(
            "Effect::Play {{ source: PlaySource::Zone {{ zone: ZoneRef::Hand, \
             owner: PlayerRel::Chosen }}, filter: &{spells}, controller: PlayerRel::You, \
             count: PlayCount::One, cost: PlayCostMode::WithoutPayingManaCost, cast_only: true, \
             copy: false, exile_instead_of_graveyard: false, optional: true }}"
        ));
        Some(effects)
    }

    /// "Each player may discard their hand and draw five cards. Then … deals
    /// 5 damage to each opponent who discarded their hand this way." An empty
    /// hand can be discarded too.
    pub(super) fn zones2_hands_for_a_price(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        Self::zones2_says(
            p,
            &[
                ("Mode", "Hand"),
                ("Defined", "Player"),
                ("Optional", "True"),
                ("RememberDiscardingPlayers", "True"),
            ],
        )?;
        let caught = self.zones2_goes_on(
            sub,
            &[
                ("Draw", &[("Defined", "Remembered"), ("NumCards", "*")]),
                (
                    "DamageAll",
                    &[("ValidPlayers", "Opponent.IsRemembered"), ("NumDmg", "*")],
                ),
            ],
        )?;
        let (cards, damage) = (self.plain_num(&caught[0])?, self.plain_num(&caught[1])?);
        Some(vec![captured(
            "Effect::AskPlayers { players: PlayerRel::EachPlayer, hand: 0 }",
            &format!(
                "Effect::DiscardHand {{ who: PlayerRel::RememberedPlayer }}, \
                 Effect::DrawCardsFor {{ amount: Amount::Fixed({cards}), \
                 who: PlayerRel::RememberedPlayer }}, \
                 Effect::DealDamage {{ target: TargetSpec::Player(PlayerRel::RememberedOpponent), \
                 amount: Amount::Fixed({damage}) }}"
            ),
        )])
    }

    /// "Counter target spell unless its controller discards their hand."
    /// They may do so with no card in it.
    pub(super) fn zones2_countered_unless_the_hand_goes(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        if p.take("UnlessCost")? != "Discard<1/Hand>"
            || !matches!(
                p.take("UnlessPayer").as_deref(),
                None | Some("TargetedController")
            )
        {
            return None;
        }
        let sub = p.take("SubAbility");
        let counters = self.zones2_apart(&p.to_node_spec("Counter"), chain)?;
        if counters != ["Effect::CounterTargetSpell"] {
            return None;
        }
        chain.effects.push(captured(
            "Effect::AskPlayers { players: PlayerRel::ControllerOfTarget, hand: 0 }",
            "Effect::DiscardHand { who: PlayerRel::RememberedPlayer }, \
             Effect::IfCondition { condition: Condition::AmountAtLeast(\
             Amount::Players(PlayerRel::RememberedPlayer), 1), then: &[], \
             otherwise: &[Effect::CounterTargetSpell] }",
        ));
        self.chain_sub_ability(sub, chain)
    }

    /// "Each player may reveal any number of creature cards from their hand.
    /// Then each player creates a … token for each card they revealed this
    /// way."
    pub(super) fn zones2_tokens_for_cards_shown(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("RepeatPlayers")? != "Player" {
            return None;
        }
        let (api, mut show) = self.named_step(p.take("RepeatSubAbility").as_deref())?;
        if api != "Reveal" || !p.exhausted() {
            return None;
        }
        let caught = Self::zones2_says(
            &mut show,
            &[
                ("Defined", "Player.IsRemembered"),
                ("AnyNumber", "True"),
                ("RevealValid", "*"),
                ("RememberRevealed", "True"),
            ],
        )?;
        let again = self.zones2_goes_on(
            sub,
            &[(
                "RepeatEach",
                &[
                    ("RepeatPlayers", "Player"),
                    ("RepeatSubAbility", "*"),
                    ("?ChangeZoneTable", "True"),
                ],
            )],
        )?;
        let (api, mut made) = self.named_step(Some(&again[0]))?;
        if api != "Token" || made.take("TokenOwner")? != "Player.IsRemembered" {
            return None;
        }
        let (token, raw) = self.zones2_plain_token(&mut made)?;
        if !self.zones2_number_is(
            &raw,
            &["Count$ValidHand Card.IsRemembered+RememberedPlayerCtrl"],
        ) {
            return None;
        }
        let shown = self.zones2_cards(&caught[0], "SHOWN")?;
        Some(vec![
            format!(
                "Effect::ForEachPlayer {{ players: PlayerRel::EachPlayer, effects: &[\
                 Effect::RevealFromHand {{ who: PlayerRel::EventPlayer, filter: &{shown}, min: 0, \
                 max: Amount::Fixed(u32::MAX), if_revealed: &[] }}] }}"
            ),
            format!(
                "Effect::ForEachPlayer {{ players: PlayerRel::EachPlayer, effects: &[\
                 Effect::CreateTokensFor {{ player: PlayerRel::EventPlayer, token: {token}, \
                 amount: Amount::ThisWayBy {{ what: ThisWay::Revealed(&{shown}), \
                 who: PlayerRel::EventPlayer }} }}] }}"
            ),
        ])
    }
}
