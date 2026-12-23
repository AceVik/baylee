//! The cards of one look dealt with in rounds: one is taken, then the next
//! choice is about those left.
use super::{Params, Tx};

const LEFT: &str = "Filter::InZone(ZoneRef::Library)";

const COLORS: [&str; 5] = ["White", "Blue", "Black", "Red", "Green"];

/// The cards still in the library that are exactly the colors `pair`.
fn exactly(pair: [&str; 2]) -> String {
    let has = |color: &str| format!("Filter::HasColor(ColorSet::from_slice(&[Color::{color}]))");
    let others: Vec<String> = COLORS
        .iter()
        .filter(|color| !pair.contains(color))
        .map(|color| format!("Color::{color}"))
        .collect();
    format!(
        "Filter::And(&[{LEFT}, {}, {}, Filter::Not(&Filter::HasColor(ColorSet::from_slice(\
         &[{}])))])",
        has(pair[0]),
        has(pair[1]),
        others.join(", ")
    )
}

/// A choice among the cards looked at that are still in the library; `rest`
/// moves the ones that could be chosen and were not.
fn among(filter: &str, max: &str, movement: &str, rest: &str) -> String {
    format!(
        "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Remembered, \
         filter: &{filter}, min: 0, max: Amount::Fixed({max}), reveal_chosen: false, \
         movement: {movement}, not_chosen_movement: {rest}, then: &[], for_unchosen: &[] }}"
    )
}

/// `who` puts one of the cards `zone` names somewhere, `after` is about the
/// others.
fn puts_one(who: &str, zone: &str, movement: &str, rest: &str, after: &str) -> String {
    format!(
        "Effect::ChooseCardEx {{ chooser: PlayerRel::{who}, zone: ChooseZone::{zone}, \
         filter: &Filter::Any, min: 1, max: Amount::Fixed(1), reveal_chosen: false, \
         movement: {movement}, not_chosen_movement: {rest}, then: &[], \
         for_unchosen: &[{after}] }}"
    )
}

fn turned_over(library: &str, count: &str, public: bool) -> String {
    format!(
        "Effect::PeekAndReveal {{ library: {library}, count: {count}, \
         reveal_all: {public}, reveal_chosen: false, filter: &Filter::Any, min_pick: 0, \
         max_pick: 0, picked: PeekPickDest::StayOnTop, rest: PeekRestDest::StayInOrder, \
         if_picked: &[] }}"
    )
}

impl Tx<'_> {
    pub(super) fn zones2_rounds(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.has("Reveal") {
            self.zones2_takes_turns_with_an_opponent(p, sub)
        } else {
            self.zones2_takes_one_and_puts_lands_down(p, sub)
        }
    }

    /// "You may put one of them into your hand. Then put any number of land
    /// cards from among them onto the battlefield tapped and the rest into
    /// your graveyard."
    fn zones2_takes_one_and_puts_lands_down(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let seen = Self::zones2_says(
            p,
            &[
                ("DigNum", "*"),
                ("ChangeNum", "1"),
                ("Optional", "True"),
                ("ChangeValid", "Card"),
                ("DestinationZone", "Hand"),
                ("DestinationZone2", "Library"),
                ("LibraryPosition2", "0"),
                ("SkipReorder", "True"),
                ("RememberChanged", "True"),
            ],
        )?;
        let next = self.zones2_goes_on(
            sub,
            &[(
                "Dig",
                &[
                    ("DigNum", "*"),
                    ("ChangeNum", "Any"),
                    ("ChangeValid", "*"),
                    ("Tapped", "True"),
                    ("DestinationZone", "Battlefield"),
                    ("DestinationZone2", "Graveyard"),
                ],
            )],
        )?;
        // The second line looks at as many cards as the first one left.
        let taken = self
            .svars
            .get(next[0].trim())?
            .trim()
            .strip_prefix("SVar$")?
            .strip_prefix(seen[0].trim())?
            .strip_prefix("/Minus.")?
            .to_string();
        if !self.zones2_number_is(&taken, &["Remembered$Amount"])
            || !self.zones2_prints(&[
                "you may put one of them into your hand. then put any number of land cards from \
                 among them onto the battlefield tapped and the rest into your graveyard",
            ])
        {
            return None;
        }
        let count = self.zones2_amount(&seen[0])?;
        let kind = self.filter_expr_in_zone(&next[1], true)?;
        let kind = self
            .body
            .filter_static("PUT", &format!("Filter::And(&[{kind}, {LEFT}])"));
        Some(vec![Self::zones2_captured(
            turned_over("PlayerRel::You", &count, false),
            &[
                among(LEFT, "1", "ChooseMove::Hand", "ChooseMove::None"),
                among(
                    &kind,
                    "255",
                    "ChooseMove::Battlefield { tapped: true }",
                    "ChooseMove::None",
                ),
                among(LEFT, "0", "ChooseMove::None", "ChooseMove::Graveyard"),
            ],
        )])
    }

    /// "Reveal the top five cards of your library. Put one of them into your
    /// hand. Then choose an opponent. They put one on the bottom of your
    /// library. Then you put one into your hand. Then they put one on the
    /// bottom of your library. Put the other into your hand."
    fn zones2_takes_turns_with_an_opponent(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        const MINE: [(&str, &str); 7] = [
            ("Reveal", "True"),
            ("ChangeNum", "1"),
            ("ChangeValid", "Card"),
            ("DestinationZone", "Hand"),
            ("DestinationZone2", "Library"),
            ("LibraryPosition2", "0"),
            ("SkipReorder", "True"),
        ];
        const THEIRS: [(&str, &str); 3] = [
            ("Reveal", "True"),
            ("DestinationZone", "Library"),
            ("LibraryPosition", "-1"),
        ];
        let with = |count: &'static str, common: &[(&'static str, &'static str)]| {
            let mut all = vec![("DigNum", count)];
            all.extend_from_slice(common);
            all
        };
        Self::zones2_says(p, &with("5", &MINE))?;
        let mut first = with("4", &THEIRS);
        first.extend([
            ("Choser", "Opponent"),
            ("SetChosenPlayer", "True"),
            ("LibraryPosition2", "0"),
            ("SkipReorder", "True"),
        ]);
        let mut last = with("2", &THEIRS);
        last.extend([("Choser", "ChosenPlayer"), ("DestinationZone2", "Hand")]);
        self.zones2_goes_on(
            sub,
            &[
                ("Dig", first.as_slice()),
                ("Dig", with("3", &MINE).as_slice()),
                ("Dig", last.as_slice()),
            ],
        )?;
        if !self.zones2_prints(&[
            "put one of them into your hand. then choose an opponent. they put one on the bottom \
             of your library. then you put one into your hand. then they put one on the bottom of \
             your library. put the other into your hand",
        ]) {
            return None;
        }
        let (hand, bottom, stay) = (
            "ChooseMove::Hand",
            "ChooseMove::BottomOfLibrary",
            "ChooseMove::None",
        );
        let they_last = puts_one("Chosen", "Found", bottom, hand, "");
        let you_again = puts_one("You", "Found", hand, stay, &they_last);
        let they_first = puts_one("Chosen", "Found", bottom, stay, &you_again);
        let opponent = format!(
            "Effect::ChoosePlayerEx {{ chooser: PlayerRel::You, \
             filter: PlayerFilter::Among(PlayerRel::EachOpponent), random: false, \
             remember: false, if_none: &[], then: &[{they_first}] }}"
        );
        Some(vec![Self::zones2_captured(
            turned_over("PlayerRel::You", "Amount::Fixed(5)", true),
            &[puts_one("You", "Remembered", hand, stay, &opponent)],
        )])
    }

    /// "For each color pair, choose a card that's exactly those colors from
    /// among them. Put the chosen cards into your hand and the rest on the
    /// bottom of your library in a random order." No card is two pairs, so
    /// the choices do not depend on each other.
    pub(super) fn zones2_one_of_each_pair(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let count = Self::zones2_says(
            p,
            &[
                ("DigNum", "*"),
                ("Reveal", "True"),
                ("ForEachColorPair", "True"),
                ("RestRandomOrder", "True"),
            ],
        )?;
        if !self.zones2_prints(&[
            "for each color pair, choose a card that's exactly those colors from among them. put \
             the chosen cards into your hand and the rest on the bottom of your library in a \
             random order",
        ]) {
            return None;
        }
        let count = self.zones2_amount(&count[0])?;
        let mut then = Vec::new();
        for (at, one) in COLORS.iter().enumerate() {
            for other in &COLORS[at + 1..] {
                let pair = self.body.filter_static(
                    &format!("{one}_{other}").to_uppercase(),
                    &exactly([one, other]),
                );
                then.push(format!(
                    "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                     zone: ChooseZone::Remembered, filter: &{pair}, min: 1, \
                     max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::Hand, \
                     not_chosen_movement: ChooseMove::None, then: &[], for_unchosen: &[] }}"
                ));
            }
        }
        then.push(among(
            LEFT,
            "0",
            "ChooseMove::None",
            "ChooseMove::BottomOfLibraryRandom",
        ));
        Some(vec![Self::zones2_captured(
            turned_over("PlayerRel::You", &count, true),
            &then,
        )])
    }

    /// "Look at the top card of target player's library. If it's a nonland
    /// card, you may pay 2 life. If you do, put it into that player's
    /// graveyard."
    pub(super) fn zones2_pays_to_throw_it_away(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        Self::zones2_says(
            p,
            &[
                ("NoReveal", "True"),
                ("RememberPeeked", "True"),
                ("?PeekAmount", "1"),
            ],
        )?;
        let caught = self.zones2_goes_on(
            sub,
            &[(
                "Dig",
                &[
                    ("Defined", "Targeted"),
                    ("DestinationZone", "Graveyard"),
                    ("DigNum", "1"),
                    ("ChangeNum", "All"),
                    ("ConditionDefined", "Remembered"),
                    ("ConditionPresent", "*"),
                    ("ConditionCompare", "GE1"),
                    ("UnlessPayer", "You"),
                    ("UnlessCost", "*"),
                    ("UnlessSwitched", "True"),
                ],
            )],
        )?;
        let life: u32 = caught[1]
            .strip_prefix("PayLife<")?
            .strip_suffix('>')?
            .parse()
            .ok()?;
        if !self.zones2_prints(&[&format!(
            "you may pay {life} life. if you do, put it into that player's graveyard"
        )]) {
            return None;
        }
        let kind = self.filter_expr_in_zone(&caught[0], true)?;
        let kind = self.body.filter_static("THROWN", &kind);
        let gone = among(LEFT, "0", "ChooseMove::None", "ChooseMove::Graveyard");
        Some(vec![Self::zones2_captured(
            turned_over("PlayerRel::Chosen", "Amount::Fixed(1)", false),
            &[format!(
                "Effect::ForEachRemembered {{ filter: &{kind}, effects: \
                 &[Effect::PlayerMayPayLifeThen {{ player: PlayerRel::You, \
                 life: Amount::Fixed({life}), effects: &[{gone}] }}] }}"
            )],
        )])
    }
}
