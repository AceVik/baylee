//! What the cards of a look are good for once they have gone where they go:
//! the greatest power among those put into a graveyard, the mana symbols of
//! those shown, a spell for who took one.
use super::lane_zones2::Aim;
use super::{Chain, Params, Tx};

const LEFT: &str = "Filter::InZone(ZoneRef::Library)";

/// A choice of `(min, max)` among the cards remembered.
fn choice(
    chooser: &str,
    filter: &str,
    (min, max): (u8, u8),
    movement: &str,
    others: &str,
) -> String {
    format!(
        "Effect::ChooseCardEx {{ chooser: PlayerRel::{chooser}, zone: ChooseZone::Remembered, \
         filter: &{filter}, min: {min}, max: Amount::Fixed({max}), reveal_chosen: false, \
         movement: ChooseMove::{movement}, not_chosen_movement: ChooseMove::{others}, \
         then: &[], for_unchosen: &[] }}"
    )
}

/// The remembered cards still in `zone` go somewhere together.
fn all_of(zone: &str, movement: &str) -> String {
    choice(
        "You",
        &format!("Filter::InZone(ZoneRef::{zone})"),
        (0, 0),
        "None",
        movement,
    )
}

/// The top cards of your library, and whether everybody sees them.
fn turned_over(count: &str, public: bool) -> String {
    format!(
        "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, \
         reveal_all: {public}, reveal_chosen: false, filter: &Filter::Any, min_pick: 0, \
         max_pick: 0, picked: PeekPickDest::StayOnTop, rest: PeekRestDest::StayInOrder, \
         if_picked: &[] }}"
    )
}

/// A card the ability remembers is cast for nothing, if `player` likes.
fn cast_for_nothing(player: &str, filter: &str) -> String {
    format!(
        "Effect::Play {{ source: PlaySource::Remembered, filter: &{filter}, \
         controller: PlayerRel::{player}, count: PlayCount::One, \
         cost: PlayCostMode::WithoutPayingManaCost, cast_only: true, copy: false, \
         exile_instead_of_graveyard: false, optional: true }}"
    )
}

/// `first` in order, and `then` about the cards the first of them chose.
fn captured(first: &[String], then: &str) -> String {
    format!(
        "Effect::CaptureAffected {{ first: &[{}], then: &[{then}] }}",
        first.join(", ")
    )
}

impl Tx<'_> {
    /// "For each blue mana symbol in the mana costs of the revealed cards":
    /// the scripts' `ChromaSource`, of one color.
    pub(super) fn zones2_symbols_shown(said: &str) -> Option<String> {
        let color = said.strip_prefix("Remembered$ChromaSource.")?;
        matches!(color, "White" | "Blue" | "Black" | "Red" | "Green")
            .then(|| format!("Amount::RememberedManaSymbols(ColorSet::of(Color::{color}))"))
    }

    /// "Reveal the top ten cards of your library. For each blue mana symbol
    /// in the mana costs of the revealed cards, target opponent mills a card.
    /// Then put the cards you revealed this way on the bottom of your library
    /// in any order."
    pub(super) fn zones2_mills_for_symbols(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let count = Self::zones2_says(
            p,
            &[
                ("DigNum", "*"),
                ("Reveal", "True"),
                ("ChangeNum", "0"),
                ("RememberRevealed", "True"),
            ],
        )?;
        let (api, mut mill) = self.named_step(sub.take().as_deref())?;
        *sub = mill.take("SubAbility");
        self.zones2_forgotten(sub);
        let raw = mill.take("NumCards")?;
        let symbols = Self::zones2_symbols_shown(self.svars.get(raw.trim())?.trim())?;
        let valid = mill.take("ValidTgts")?;
        if api != "Mill"
            || valid != "Opponent"
            || chain.target.is_some()
            || !self.zones2_prints(&[
                "target opponent mills a card. then put the cards you revealed this way on the \
                 bottom of your library in any order",
            ])
        {
            return None;
        }
        self.chain_target("Mill", &mut mill, &valid, chain, None)?;
        if !mill.exhausted() {
            return None;
        }
        let count = self.zones2_amount(&count[0])?;
        Some(vec![Self::zones2_captured(
            turned_over(&count, true),
            &[
                format!("Effect::Mill {{ amount: {symbols}, target: PlayerRel::Chosen }}"),
                all_of("Library", "BottomOfLibraryChosenOrder"),
            ],
        )])
    }

    /// "Reveal any number of cards in your hand."
    pub(super) fn zones2_reveals_any_number(&self, p: &mut Params) -> Option<Vec<String>> {
        Self::zones2_says(p, &[("AnyNumber", "True"), ("?Defined", "You")])?;
        self.zones2_prints(&["reveal any number of cards in your hand."])
            .then(|| {
                vec![
                    "Effect::RevealFromHand { who: PlayerRel::You, filter: &Filter::Any, min: 0, \
                     max: Amount::Fixed(u32::MAX), if_revealed: &[] }"
                        .to_string(),
                ]
            })
    }

    /// "Look at the top four cards of your library. Put one of them into your
    /// hand and the rest into your graveyard. You gain life equal to the
    /// greatest power among creature cards put into your graveyard this way."
    pub(super) fn zones2_life_for_what_it_buries(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let count = Self::zones2_says(
            p,
            &[
                ("DigNum", "*"),
                ("?ChangeNum", "1"),
                ("DestinationZone2", "Graveyard"),
                ("NoReveal", "True"),
                ("RememberMovedToZone", "2"),
            ],
        )?;
        let life = self.zones2_goes_on(
            sub,
            &[("GainLife", &[("?Defined", "You"), ("LifeAmount", "*")])],
        )?;
        if !self.zones2_number_is(
            &life[0],
            &["Count$ValidGraveyard Creature.IsRemembered$GreatestCardPower"],
        ) || !self.zones2_prints(&[
            "put one of them into your hand and the rest into your graveyard. you gain life equal \
             to the greatest power among creature cards put into your graveyard this way",
        ]) {
            return None;
        }
        let count = self.zones2_amount(&count[0])?;
        let buried = self.body.filter_static(
            "BURIED",
            "Filter::And(&[Filter::CREATURE, Filter::InZone(ZoneRef::Graveyard), \
             Filter::IsRemembered])",
        );
        // The rest goes by itself, so that it alone is remembered of the move.
        let rest = Self::zones2_captured(
            all_of("Library", "Graveyard"),
            &[format!(
                "Effect::GainLife {{ amount: Amount::GreatestPowerAmong(&{buried}) }}"
            )],
        );
        Some(vec![Self::zones2_captured(
            turned_over(&count, false),
            &[choice("You", LEFT, (1, 1), "Hand", "None"), rest],
        )])
    }

    /// "Exile one of them face down … You may cast the exiled card without
    /// paying its mana cost if it's an instant spell with mana value 2 or
    /// less. If you don't, put that card into your hand."
    pub(super) fn zones2_casts_it_or_keeps_it(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let count = Self::zones2_says(
            p,
            &[
                ("?Defined", "You"),
                ("DigNum", "*"),
                ("?ChangeNum", "1"),
                ("DestinationZone", "Exile"),
                ("ExileFaceDown", "True"),
                ("RememberChanged", "True"),
                ("RestRandomOrder", "True"),
            ],
        )?;
        let caught = self.zones2_goes_on(
            sub,
            &[
                (
                    "Play",
                    &[
                        ("Optional", "True"),
                        ("Defined", "Remembered"),
                        ("?DefinedDesc", "*"),
                        ("ValidSA", "*"),
                        ("WithoutManaCost", "True"),
                        ("?IfDesc", "*"),
                        ("ForgetPlayed", "True"),
                    ],
                ),
                (
                    "ChangeZone",
                    &[
                        ("Origin", "Exile"),
                        ("Destination", "Hand"),
                        ("Defined", "Remembered"),
                        ("?DefinedDesc", "*"),
                        ("ForgetChanged", "True"),
                        ("?ConditionDescription", "*"),
                    ],
                ),
            ],
        )?;
        let most: u8 = caught[1].strip_prefix("Instant.cmcLE")?.parse().ok()?;
        if !self.zones2_prints(&[
            "exile one of them face down and put the rest on the bottom of \
                                  your library in a random order",
        ]) || !self.zones2_prints(&[&format!(
            "you may cast the exiled card without paying its mana cost if it's an instant \
                 spell with mana value {most} or less. if you don't, put that card into your hand"
        )]) {
            return None;
        }
        let count = self.zones2_amount(&count[0])?;
        let spell = self.body.filter_static(
            "CHEAP",
            &format!("Filter::And(&[Filter::INSTANT, Filter::CmcAtMost({most})])"),
        );
        Some(vec![Self::zones2_captured(
            format!(
                "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, \
                 reveal_all: false, reveal_chosen: false, filter: &Filter::Any, min_pick: 1, \
                 max_pick: 1, picked: PeekPickDest::ExileFaceDown {{ \
                 seen_by: Some(PlayerRel::You) }}, \
                 rest: PeekRestDest::BottomOfLibrary {{ random: true }}, if_picked: &[] }}"
            ),
            &[cast_for_nothing("You", &spell), all_of("Exile", "Hand")],
        )])
    }

    /// "An opponent exiles a nonland card from among them, then you put the
    /// rest into your hand. That opponent may cast the exiled card without
    /// paying its mana cost."
    pub(super) fn zones2_they_cast_what_they_take(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        let caught = Self::zones2_says(
            p,
            &[
                ("DigNum", "*"),
                ("Reveal", "True"),
                ("Choser", "Opponent"),
                ("SetChosenPlayer", "True"),
                ("ChangeNum", "1"),
                ("ChangeValid", "Card.nonLand"),
                ("DestinationZone", "Exile"),
                ("DestinationZone2", "Hand"),
                ("RememberChanged", "True"),
            ],
        )?;
        self.zones2_goes_on(
            sub,
            &[(
                "Play",
                &[
                    ("WithoutManaCost", "True"),
                    ("Controller", "ChosenPlayer"),
                    ("Optional", "True"),
                    ("Defined", "Remembered"),
                ],
            )],
        )?;
        if !aim.is_nobody()
            || !self.zones2_prints(&[
                "an opponent exiles a nonland card from among them, then you put the rest into \
                 your hand. that opponent may cast the exiled card without paying its mana cost",
            ])
        {
            return None;
        }
        let count = self.zones2_amount(&caught[0])?;
        let taken = captured(
            &[
                choice("Chosen", "Filter::NONLAND", (1, 1), "Exile", "None"),
                all_of("Library", "Hand"),
            ],
            &cast_for_nothing(
                "Chosen",
                "Filter::And(&[Filter::NONLAND, Filter::InZone(ZoneRef::Exile)])",
            ),
        );
        Some(vec![Self::zones2_captured(
            turned_over(&count, true),
            &[format!(
                "Effect::ChoosePlayerEx {{ chooser: PlayerRel::You, \
                 filter: PlayerFilter::Among(PlayerRel::EachOpponent), random: false, \
                 remember: false, if_none: &[], then: &[{taken}] }}"
            )],
        )])
    }
}
