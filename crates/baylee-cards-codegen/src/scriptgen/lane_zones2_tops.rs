//! The top of a library, shown, milled or exiled, and what each card has to
//! say about it: how many of a kind there were, what the first one is worth,
//! who decides where the cards go.
use super::lane_zones2::Aim;
use super::{Chain, Params, Tx};

/// `first`, and what follows from the cards it touched.
fn captured(first: &str, then: &str) -> String {
    format!("Effect::CaptureAffected {{ first: &[{first}], then: &[{then}] }}")
}

/// The top `count` cards of `library` shown to everybody (CR 701.20a).
fn shown(library: &str, count: &str) -> String {
    format!(
        "Effect::RevealTop {{ player: {library}, count: {count}, filter: &Filter::Any, \
         if_matches: &[], otherwise: &[] }}"
    )
}

/// The remembered cards still in `zone` go to `place`.
fn all_to(zone: &str, place: &str) -> String {
    format!(
        "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Remembered, \
         filter: &Filter::InZone(ZoneRef::{zone}), min: 0, max: Amount::Fixed(0), \
         reveal_chosen: false, movement: ChooseMove::None, not_chosen_movement: {place}, \
         then: &[], for_unchosen: &[] }}"
    )
}

/// The top `count` cards of your library go to `rest` without a choice.
fn top_goes(count: i64, rest: &str) -> String {
    format!(
        "Effect::PeekAndReveal {{ library: PlayerRel::You, count: Amount::Fixed({count}), \
         reveal_all: false, reveal_chosen: false, filter: &Filter::Any, min_pick: 0, \
         max_pick: 0, picked: PeekPickDest::StayOnTop, rest: {rest}, if_picked: &[] }}"
    )
}

impl Tx<'_> {
    /// A library's top cards, looked at or shown.
    pub(super) fn zones2_shows_the_top(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if aim.is_here() {
            return self.zones2_first_of(
                &[
                    |tx, p, sub, _, _| tx.zones2_each_pays_for_the_other(p, sub),
                    |tx, p, sub, _, _| tx.zones2_takes_one_of_theirs(p, sub),
                    |tx, p, sub, _, _| tx.zones2_pays_to_throw_it_away(p, sub),
                ],
                p,
                sub,
                aim,
                chain,
            );
        }
        if !aim.is_nobody() {
            return None;
        }
        self.zones2_first_of(
            &[
                |tx, p, sub, _, _| tx.zones2_peek_among(p, sub),
                |tx, p, sub, _, _| tx.zones2_draws_what_it_costs(p, sub),
                |tx, p, sub, _, _| tx.zones2_each_leaves_you_one(p, sub),
                |tx, p, sub, _, chain| tx.zones2_if_it_showed_it(p, sub, chain),
                |tx, p, sub, _, chain| tx.zones2_they_hand_it_over(p, sub, chain),
                |tx, p, sub, _, chain| tx.zones2_sends_them_down(p, sub, chain),
            ],
            p,
            sub,
            aim,
            chain,
        )
    }

    /// A look that takes some cards, and what the others or the lack of any
    /// are good for.
    pub(super) fn zones2_takes_and_counts(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        self.zones2_first_of(
            &[
                |tx, p, sub, aim, _| tx.zones2_tokens_for_the_rest(p, sub, aim),
                |tx, p, sub, aim, _| tx.zones2_draws_if_it_took_nothing(p, sub, aim),
            ],
            p,
            sub,
            aim,
            chain,
        )
    }

    /// The top of a library exiled, and an offer made with it.
    pub(super) fn zones2_exiles_and_offers(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        self.zones2_first_of(
            &[
                |tx, p, sub, aim, chain| tx.zones2_they_may_exile(p, sub, aim, chain),
                |tx, p, sub, _, chain| tx.zones2_casts_it_or_else(p, sub, chain),
                |tx, p, sub, _, _| tx.zones2_casts_it_or_keeps_it(p, sub),
                |tx, p, sub, aim, _| tx.zones2_they_cast_what_they_take(p, sub, aim),
            ],
            p,
            sub,
            aim,
            chain,
        )
    }

    /// "Exile the top X cards of your library", or of one other player's.
    pub(super) fn zones2_exile_the_top(
        &mut self,
        p: &mut Params,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        let defined = p.take("Defined");
        let caught = Self::zones2_says(
            p,
            &[
                ("DigNum", "*"),
                ("ChangeNum", "All"),
                ("?ChangeValid", "Card"),
                ("DestinationZone", "Exile"),
                ("?Reveal", "True"),
                ("?IsCurse", "True"),
            ],
        )?;
        let libraries = self.zones2_libraries(defined.as_deref(), aim)?;
        let count = self.amount_or_count_ext(&caught[0])?;
        libraries.is_one().then(|| {
            vec![format!(
                "Effect::ExileTop {{ who: {}, count: {count} }}",
                libraries.library()
            )]
        })
    }

    /// "Its controller may exile that many cards from the top of their
    /// library. They may play those cards …"
    pub(super) fn zones2_they_may_exile(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if p.take("Optional")? != "True" || !self.zones2_prints(&["may exile that many cards"]) {
            return None;
        }
        p.take("PromptToSkipOptionalAbility");
        let who = self.wave11_player_of_line(p.peek("Defined"), aim.named(), aim.is_here())?;
        let mut line = p.to_node_spec("Dig");
        if let Some(next) = sub.take() {
            line = format!("{line} | SubAbility$ {next}");
        }
        p.entries.clear();
        if !Self::is_single_player_rel(who) {
            return None;
        }
        let effects = self.zones2_apart(&line, chain)?;
        Some(vec![format!(
            "Effect::MayDoFor {{ player: {who}, effects: &[{}] }}",
            effects.join(", ")
        )])
    }

    /// "Reveal the top four cards of your library. Put any number of
    /// legendary cards from among them into your hand and the rest into your
    /// graveyard. Create a … token for each card put into your graveyard
    /// this way."
    pub(super) fn zones2_tokens_for_the_rest(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        if p.take("RememberRevealed")? != "True" || p.peek("DestinationZone2") != Some("Graveyard")
        {
            return None;
        }
        let mut effects = self.zones2_general("Dig", p, aim)?;
        let (api, mut made) = self.named_step(sub.take().as_deref())?;
        *sub = made.take("SubAbility");
        self.zones2_forgotten(sub);
        if api != "Token" || !matches!(made.take("TokenOwner").as_deref(), None | Some("You")) {
            return None;
        }
        let (token, raw) = self.zones2_plain_token(&mut made)?;
        if !self.zones2_number_is(&raw, &["Count$ValidGraveyard Card.IsRemembered"])
            || !self.zones2_prints(&["for each card put into your graveyard this way"])
        {
            return None;
        }
        effects.push(format!(
            "Effect::CreateTokenN {{ token: {token}, \
             amount: Amount::ThisWay(ThisWay::Milled(&Filter::Any)) }}"
        ));
        Some(effects)
    }

    /// "If you didn't put a card into your hand this way, draw a card."
    pub(super) fn zones2_draws_if_it_took_nothing(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        if p.take("RememberChanged")? != "True" || p.has("DestinationZone") {
            return None;
        }
        self.zones2_goes_on(
            sub,
            &[(
                "Draw",
                &[
                    ("ConditionDefined", "Remembered"),
                    ("ConditionPresent", "Card"),
                    ("ConditionCompare", "EQ0"),
                    ("?Defined", "You"),
                    ("?NumCards", "1"),
                ],
            )],
        )?;
        if !self.zones2_prints(&["if you didn't put a card into your hand this way, draw a card"]) {
            return None;
        }
        let look = self.zones2_general("Dig", p, aim)?;
        // What was only revealed is remembered too when nothing was picked:
        // the hand tells the two apart.
        Some(vec![captured(
            &look.join(", "),
            "Effect::IfCondition { condition: Condition::AmountAtLeast(Amount::CountOf { \
             filter: &Filter::IsRemembered, zone: ZoneSel::HandYou }, 1), then: &[], \
             otherwise: &[Effect::draw(1)] }",
        )])
    }

    /// "Look at the top card of your library. You may reveal it if it's a
    /// land card. Create a … token if you revealed it this way."
    pub(super) fn zones2_if_it_showed_it(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let caught = Self::zones2_says(
            p,
            &[
                ("PeekAmount", "1"),
                ("RevealValid", "*"),
                ("RevealOptional", "True"),
                ("RememberRevealed", "True"),
                ("?Defined", "You"),
            ],
        )?;
        let (api, mut step) = self.named_step(sub.take().as_deref())?;
        *sub = step.take("SubAbility");
        if step.take("ConditionDefined")? != "Remembered"
            || step.take("ConditionPresent")? != "Card"
            || step.take("ConditionCompare")? != "GE1"
            || !self.zones2_prints(&["you may reveal it"])
        {
            return None;
        }
        let then = self.zones2_apart(&step.to_node_spec(&api), chain)?;
        let filter = self.zones2_cards(&caught[0], "SHOWN")?;
        Some(vec![format!(
            "Effect::PeekAndReveal {{ library: PlayerRel::You, count: Amount::Fixed(1), \
             reveal_all: false, reveal_chosen: true, filter: &{filter}, min_pick: 0, \
             max_pick: 1, picked: PeekPickDest::StayOnTop, rest: PeekRestDest::StayInOrder, \
             if_picked: &[{}] }}",
            then.join(", ")
        )])
    }

    /// "Reveal the top card of your library. Draw cards equal to that card's
    /// mana value."
    pub(super) fn zones2_draws_what_it_costs(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        Self::zones2_says(p, &[("?PeekAmount", "1"), ("?Defined", "You")])?;
        let caught =
            self.zones2_goes_on(sub, &[("Draw", &[("NumCards", "*"), ("?Defined", "You")])])?;
        if !self.zones2_number_is(&caught[0], &["Count$TopOfLibraryCMC"])
            || !self.zones2_prints(&["reveal the top card of your library"])
        {
            return None;
        }
        Some(vec![captured(
            &shown("PlayerRel::You", "Amount::Fixed(1)"),
            "Effect::DrawCards { amount: Amount::RememberedManaValue }",
        )])
    }

    /// "You and target opponent each reveal the top card of your library. You
    /// each lose life equal to the mana value of the card revealed by the
    /// other player. You each put the card you revealed into your hand."
    pub(super) fn zones2_each_pays_for_the_other(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        Self::zones2_says(
            p,
            &[
                ("NoPeek", "True"),
                ("Defined", "TargetedAndYou"),
                ("RememberRevealed", "True"),
                ("?PeekAmount", "1"),
            ],
        )?;
        let caught = self.zones2_goes_on(
            sub,
            &[
                (
                    "RepeatEach",
                    &[
                        ("RepeatPlayers", "TargetedAndYou"),
                        ("RepeatSubAbility", "*"),
                    ],
                ),
                (
                    "ChangeZoneAll",
                    &[
                        ("ChangeType", "Card.IsRemembered"),
                        ("Origin", "Library"),
                        ("Destination", "Hand"),
                    ],
                ),
            ],
        )?;
        let (api, mut loses) = self.named_step(Some(&caught[0]))?;
        let lost = Self::zones2_says(
            &mut loses,
            &[("Defined", "Player.IsRemembered"), ("LifeAmount", "*")],
        )?;
        if api != "LoseLife"
            || !self
                .svars
                .get(lost[0].trim())?
                .starts_with("Count$ValidLibrary Card.IsRemembered+")
            || !self.zones2_prints(&["the card revealed by the other player"])
        {
            return None;
        }
        let loses = |who: &str, other: &str| {
            format!(
                "Effect::LoseLife {{ amount: Amount::ThisWayBy {{ \
                 what: ThisWay::RevealedManaValue, who: {other} }}, target: {who} }}"
            )
        };
        let (you, them) = ("PlayerRel::You", "PlayerRel::Chosen");
        Some(vec![captured(
            &[
                shown(you, "Amount::Fixed(1)"),
                shown(them, "Amount::Fixed(1)"),
            ]
            .join(", "),
            &[
                loses(you, them),
                loses(them, you),
                all_to("Library", "ChooseMove::Hand"),
            ]
            .join(", "),
        )])
    }

    /// "Reveal the top three cards of your library. Target opponent may
    /// choose to put those cards into your hand. If they don't, put those
    /// cards into your graveyard and draw five cards."
    pub(super) fn zones2_they_hand_it_over(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let caught = Self::zones2_says(
            p,
            &[
                ("PeekAmount", "*"),
                ("NoPeek", "True"),
                ("RememberRevealed", "True"),
            ],
        )?;
        let count = self.plain_num(&caught[0])?;
        let (api, mut choice) = self.named_step(sub.take().as_deref())?;
        *sub = choice.take("SubAbility");
        self.zones2_forgotten(sub);
        if api != "GenericChoice" {
            return None;
        }
        self.zones2_targets_a_player(&api, &mut choice, chain)?;
        let choices = choice.take("Choices")?;
        let (yes, no) = choices.split_once(',')?;
        let (api, mut hand) = self.named_step(Some(yes))?;
        Self::zones2_says(
            &mut hand,
            &[
                ("Defined", "Remembered"),
                ("Origin", "Library"),
                ("Destination", "Hand"),
            ],
        )?;
        let (other, mut mill) = self.named_step(Some(no))?;
        let mut next = mill.take("SubAbility");
        let milled = Self::zones2_says(
            &mut mill,
            &[("Defined", "SourceController"), ("NumCards", "*")],
        )?;
        let drawn = self.zones2_goes_on(
            &mut next,
            &[(
                "Draw",
                &[("Defined", "SourceController"), ("NumCards", "*")],
            )],
        )?;
        let drawn = self.plain_num(&drawn[0])?;
        if api != "ChangeZone"
            || other != "Mill"
            || next.is_some()
            || !choice.exhausted()
            || !self.zones2_number_is(&milled[0], &["Count$RememberedSize"])
            || !self.zones2_prints(&["put those cards into your graveyard and draw"])
        {
            return None;
        }
        // The cards revealed are the ones still on top: nothing happens
        // between the two halves.
        Some(vec![
            shown("PlayerRel::You", &format!("Amount::Fixed({count})")),
            captured(
                "Effect::AskPlayers { players: PlayerRel::Chosen, hand: 0 }",
                &format!(
                    "Effect::IfCondition {{ condition: Condition::AmountAtLeast(\
                     Amount::Players(PlayerRel::RememberedPlayer), 1), then: &[{}], \
                     otherwise: &[{}, Effect::draw({drawn})] }}",
                    top_goes(count, "PeekRestDest::Hand"),
                    top_goes(count, "PeekRestDest::Graveyard"),
                ),
            ),
        ])
    }

    /// "Reveal the top ten cards of your library. Starting with the next
    /// opponent in turn order, each opponent chooses a different nonland card
    /// from among them. Put the chosen cards into your hand and the rest on
    /// the bottom of your library in a random order."
    pub(super) fn zones2_each_leaves_you_one(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let count = Self::zones2_says(
            p,
            &[
                ("PeekAmount", "*"),
                ("?RevealValid", "Card"),
                ("?NoPeek", "True"),
                ("RememberRevealed", "True"),
            ],
        )?;
        let count = self.plain_num(&count[0])?;
        let caught = self.zones2_goes_on(
            sub,
            &[
                (
                    "RepeatEach",
                    &[
                        ("RepeatPlayers", "Player.Opponent"),
                        ("StartingWith", "Opponent"),
                        ("RepeatSubAbility", "*"),
                    ],
                ),
                (
                    "ChangeZoneAll",
                    &[
                        ("ChangeType", "Card.IsRemembered"),
                        ("Origin", "Library"),
                        ("Destination", "Library"),
                        ("LibraryPosition", "-1"),
                        ("RandomOrder", "True"),
                    ],
                ),
            ],
        )?;
        let mut each = Some(caught[0].clone());
        let picks = self.zones2_goes_on(
            &mut each,
            &[
                (
                    "ChooseCard",
                    &[
                        ("Mandatory", "True"),
                        ("ChoiceZone", "Library"),
                        ("Choices", "*"),
                        ("Defined", "Player.IsRemembered"),
                        ("ForgetChosen", "True"),
                        ("?Amount", "1"),
                    ],
                ),
                (
                    "ChangeZone",
                    &[
                        ("Origin", "Library"),
                        ("Destination", "Hand"),
                        ("Defined", "ChosenCard"),
                    ],
                ),
            ],
        )?;
        if each.is_some() {
            return None;
        }
        let valid = picks[0].strip_suffix("+IsRemembered")?;
        let expr = self.filter_expr_in_zone(valid, true)?;
        let filter = self.body.filter_static(
            "OFFERED",
            &format!("Filter::And(&[{expr}, Filter::InZone(ZoneRef::Library)])"),
        );
        Some(vec![captured(
            &shown("PlayerRel::You", &format!("Amount::Fixed({count})")),
            &format!(
                "Effect::ForEachPlayer {{ players: PlayerRel::EachOpponent, effects: &[\
                 Effect::ChooseCardEx {{ chooser: PlayerRel::EventPlayer, \
                 zone: ChooseZone::Remembered, filter: &{filter}, min: 1, max: Amount::Fixed(1), \
                 reveal_chosen: false, movement: ChooseMove::Hand, \
                 not_chosen_movement: ChooseMove::None, then: &[], for_unchosen: &[] }}] }}, {}",
                all_to("Library", "ChooseMove::BottomOfLibraryRandom")
            ),
        )])
    }

    /// "Target opponent reveals the top X cards of their library. You may put
    /// a nonland permanent card … from among them onto the battlefield under
    /// your control. That player puts the rest on the bottom of their library
    /// in a random order."
    pub(super) fn zones2_takes_one_of_theirs(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let count = Self::zones2_says(
            p,
            &[
                ("PeekAmount", "*"),
                ("NoPeek", "True"),
                ("RememberRevealed", "True"),
            ],
        )?;
        let count = self.amount_or_count_ext(&count[0])?;
        let caught = self.zones2_goes_on(
            sub,
            &[
                (
                    "ChooseCard",
                    &[
                        ("?Defined", "You"),
                        ("?Amount", "1"),
                        ("Choices", "*"),
                        ("ChoiceZone", "Library"),
                    ],
                ),
                (
                    "ChangeZone",
                    &[
                        ("Origin", "Library"),
                        ("Destination", "Battlefield"),
                        ("GainControl", "True"),
                        ("Defined", "ChosenCard"),
                    ],
                ),
                (
                    "ChangeZoneAll",
                    &[
                        ("ChangeType", "Card.IsRemembered"),
                        ("Origin", "Library"),
                        ("Destination", "Library"),
                        ("LibraryPosition", "-1"),
                        ("RandomOrder", "True"),
                    ],
                ),
            ],
        )?;
        if !self.zones2_prints(&["onto the battlefield under your control"])
            || !self.zones2_prints(&["you may put a "])
        {
            return None;
        }
        let valid = caught[0].strip_suffix("+IsRemembered")?;
        let expr = self.filter_expr_in_zone(valid, true)?;
        let filter = self.body.filter_static(
            "OFFERED",
            &format!("Filter::And(&[{expr}, Filter::InZone(ZoneRef::Library)])"),
        );
        Some(vec![captured(
            &shown("PlayerRel::Chosen", &count),
            &format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Remembered, \
                 filter: &{filter}, min: 0, max: Amount::Fixed(1), reveal_chosen: false, \
                 movement: ChooseMove::Battlefield {{ tapped: false }}, \
                 not_chosen_movement: ChooseMove::None, then: &[], for_unchosen: &[] }}, {}",
                all_to("Library", "ChooseMove::BottomOfLibraryRandom")
            ),
        )])
    }

    /// "Exile the top card of your library. You may cast that card. If you
    /// don't, …"
    pub(super) fn zones2_casts_it_or_else(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        Self::zones2_says(
            p,
            &[
                ("?Defined", "You"),
                ("DigNum", "1"),
                ("ChangeNum", "All"),
                ("DestinationZone", "Exile"),
                ("Imprint", "True"),
            ],
        )?;
        let (api, mut play) = self.named_step(sub.take().as_deref())?;
        let mut next = play.take("SubAbility");
        Self::zones2_says(
            &mut play,
            &[
                ("Valid", "Card.IsImprinted"),
                ("ValidSA", "Spell"),
                ("ValidZone", "Exile"),
                ("?Controller", "You"),
                ("Optional", "True"),
                ("?Amount", "*"),
                ("RememberPlayed", "True"),
                ("?ShowCardToActivator", "True"),
            ],
        )?;
        let (other, mut miss) = self.named_step(next.take().as_deref())?;
        *sub = miss.take("SubAbility");
        self.zones2_forgotten(sub);
        if api != "Play"
            || miss.take("ConditionDefined")? != "Remembered"
            || miss.take("ConditionPresent")? != "Card"
            || miss.take("ConditionCompare")? != "EQ0"
            || !self.zones2_prints(&["you may cast that card. if you don't, "])
        {
            return None;
        }
        let miss = self.zones2_apart(&miss.to_node_spec(&other), chain)?;
        let spells = self.zones2_cards("Card.nonLand", "SPELLS")?;
        Some(vec![captured(
            "Effect::ExileTop { who: PlayerRel::You, count: Amount::Fixed(1) }",
            &format!(
                "Effect::Play {{ source: PlaySource::Remembered, filter: &{spells}, \
                 controller: PlayerRel::You, count: PlayCount::One, cost: PlayCostMode::Normal, \
                 cast_only: true, copy: false, exile_instead_of_graveyard: false, \
                 optional: true }}, Effect::IfCondition {{ \
                 condition: Condition::RememberedMatches(&Filter::InZone(ZoneRef::Stack)), \
                 then: &[], otherwise: &[{}] }}",
                miss.join(", ")
            ),
        )])
    }

    /// "For each opponent, you mill a card, then return that card from your
    /// graveyard to your hand unless that player pays 3 life."
    pub(super) fn zones2_mills_for_each(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let caught = Self::zones2_says(
            p,
            &[("RepeatPlayers", "Opponent"), ("RepeatSubAbility", "*")],
        )?;
        let mut each = Some(caught[0].clone());
        let caught = self.zones2_goes_on(
            &mut each,
            &[
                (
                    "Mill",
                    &[("Imprint", "True"), ("?NumCards", "1"), ("?Defined", "You")],
                ),
                (
                    "ChangeZone",
                    &[
                        ("Defined", "Imprinted"),
                        ("Origin", "Graveyard"),
                        ("Destination", "Hand"),
                        ("UnlessCost", "*"),
                        ("UnlessPayer", "Remembered"),
                    ],
                ),
            ],
        )?;
        let life = caught[0].strip_prefix("PayLife<")?.strip_suffix('>')?;
        let life = self.plain_num(life)?;
        if each.is_some() {
            return None;
        }
        Some(vec![format!(
            "Effect::ForEachPlayer {{ players: PlayerRel::EachOpponent, effects: &[{}] }}",
            captured(
                "Effect::Mill { amount: Amount::Fixed(1), target: PlayerRel::You }",
                &format!(
                    "Effect::PlayerMayPayLifeOr {{ player: PlayerRel::EventPlayer, \
                     life: Amount::Fixed({life}), effect: &{} }}",
                    all_to("Graveyard", "ChooseMove::Hand")
                ),
            )
        )])
    }

    /// Two ways to go on with the cards remembered: "you may have [this] deal
    /// damage … equal to the exiled card's mana value. If you don't, you may
    /// play that card until end of turn", and "as many times as you choose,
    /// you may exile the top card of your library. If …, you may cast any
    /// number of spells from among those cards".
    pub(super) fn zones2_one_or_the_other(
        &mut self,
        p: &mut Params,
        aim: Aim<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let caught = Self::zones2_says(p, &[("Choices", "*"), ("?Defined", "You")])?;
        let (first, second) = caught[0].split_once(',')?;
        if self.capture_scope.is_none() {
            return self.zones2_exiles_as_often_as_it_likes(first, second);
        }
        if !self.zones2_prints(&["you may have "])
            || !self.zones2_prints(&["if you don't, you may play "])
        {
            return None;
        }
        let first = self.svars.get(first.trim())?.clone();
        let first = self.zones2_apart(&first, chain)?;
        let mut second = Some(second.trim().to_string());
        let permission = self.zones2_permission(&mut second, aim, false, "PlayerRel::You")?;
        Some(vec![format!(
            "Effect::MayDoElse {{ then: &[{}], otherwise: &[\
             Effect::GrantRememberedExilePermission {{ filter: &Filter::Any, \
             permission: {permission} }}] }}",
            first.join(", ")
        )])
    }

    fn zones2_exiles_as_often_as_it_likes(
        &mut self,
        first: &str,
        second: &str,
    ) -> Option<Vec<String>> {
        let mut sub = Some(first.trim().to_string());
        let (api, mut repeat) = self.named_step(sub.take().as_deref())?;
        let after = repeat.take("SubAbility")?;
        let caught = Self::zones2_says(
            &mut repeat,
            &[("RepeatSubAbility", "*"), ("RepeatOptional", "True")],
        )?;
        if api != "Repeat"
            || after.trim() != second.trim()
            || !self.zones2_prints(&["as many times as you choose, you may exile the top card"])
        {
            return None;
        }
        sub = Some(caught[0].clone());
        self.zones2_goes_on(
            &mut sub,
            &[(
                "Dig",
                &[
                    ("DigNum", "1"),
                    ("?Reveal", "True"),
                    ("ChangeNum", "All"),
                    ("?ChangeValid", "Card"),
                    ("DestinationZone", "Exile"),
                    ("RememberChanged", "True"),
                ],
            )],
        )?;
        let mut last = Some(after);
        let caught = self.zones2_goes_on(
            &mut last,
            &[(
                "Play",
                &[
                    ("Defined", "Remembered"),
                    ("ValidSA", "Spell"),
                    ("Amount", "All"),
                    ("WithoutManaCost", "True"),
                    ("Optional", "True"),
                    ("ConditionCheckSVar", "*"),
                    ("ConditionSVarCompare", "*"),
                ],
            )],
        )?;
        let most = self.plain_num(caught[1].strip_prefix("LE")?)?;
        if sub.is_some()
            || last.is_some()
            || !self.zones2_number_is(&caught[0], &["Remembered$CardManaCost"])
        {
            return None;
        }
        let spells = self.zones2_cards("Card.nonLand", "SPELLS")?;
        Some(vec![captured(
            "Effect::RepeatProcess { effects: &[Effect::ExileTop { who: PlayerRel::You, \
             count: Amount::Fixed(1) }], max_times: None, pre_condition: None, \
             post_condition: None, optional: true, optional_before_first: true, \
             per_pass_this_way: false }",
            &format!(
                "Effect::IfCondition {{ condition: Condition::AmountCompare {{ \
                 left: &Amount::RememberedManaValue, op: AmountCmp::AtMost, \
                 right: &Amount::Fixed({most}) }}, then: &[Effect::Play {{ \
                 source: PlaySource::Remembered, filter: &{spells}, controller: PlayerRel::You, \
                 count: PlayCount::All, cost: PlayCostMode::WithoutPayingManaCost, \
                 cast_only: true, copy: false, exile_instead_of_graveyard: false, \
                 optional: true }}], otherwise: &[] }}"
            ),
        )])
    }

    /// "Look at the top three cards of your library. You may put those cards
    /// on the bottom of your library in any order. If you do, … Otherwise,
    /// draw three cards."
    pub(super) fn zones2_sends_them_down(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let count = Self::zones2_says(p, &[("PeekAmount", "*"), ("NoReveal", "True")])?;
        let count = self.plain_num(&count[0])?;
        let caught = self.zones2_goes_on(
            sub,
            &[("GenericChoice", &[("Choices", "*"), ("?Defined", "You")])],
        )?;
        let (down, stay) = caught[0].split_once(',')?;
        let (api, mut dig) = self.named_step(Some(down))?;
        let next = dig.take("SubAbility")?;
        let same = Self::zones2_says(
            &mut dig,
            &[
                ("DigNum", "*"),
                ("ChangeNum", "All"),
                ("DestinationZone", "Library"),
                ("LibraryPosition", "-1"),
            ],
        )?;
        if api != "Dig"
            || self.plain_num(&same[0])? != count
            || !self.zones2_prints(&[
                "you may put those cards on the bottom of your library in any order",
            ])
        {
            return None;
        }
        let then = self.svars.get(next.trim())?.clone();
        let then = self.zones2_apart(&then, chain)?;
        let stay = self.svars.get(stay.trim())?.clone();
        let stay = self.zones2_apart(&stay, chain)?;
        Some(vec![
            top_goes(count, "PeekRestDest::StayInOrder"),
            format!(
                "Effect::MayDoElse {{ then: &[{}, {}], otherwise: &[{}] }}",
                top_goes(count, "PeekRestDest::BottomOfLibrary { random: false }"),
                then.join(", "),
                stay.join(", ")
            ),
        ])
    }
}
