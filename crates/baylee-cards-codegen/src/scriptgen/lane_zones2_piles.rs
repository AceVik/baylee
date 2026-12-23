//! Two piles a card makes itself and somebody then chooses between
//! (`Effect::ChooseGivenPile`).
use super::{Params, Tx};

const HERE: &str = "Filter::InZone(ZoneRef::Exile)";

/// Every card of the pile the effects are about goes to `to`.
fn all_found(to: &str) -> String {
    moved("Found", "Filter::Any", to)
}

fn moved(zone: &str, filter: &str, to: &str) -> String {
    format!(
        "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::{zone}, \
         filter: &{filter}, min: 0, max: Amount::Fixed(0), reveal_chosen: false, \
         movement: ChooseMove::None, not_chosen_movement: ChooseMove::{to}, \
         then: &[], for_unchosen: &[] }}"
    )
}

/// The top `count` cards of your library go into exile face down.
fn face_down(count: &str, seen_by: &str) -> String {
    format!(
        "Effect::PeekAndReveal {{ library: PlayerRel::You, count: Amount::Fixed({count}), \
         reveal_all: false, reveal_chosen: false, filter: &Filter::Any, min_pick: u8::MAX, \
         max_pick: u8::MAX, picked: PeekPickDest::ExileFaceDown {{ seen_by: {seen_by} }}, \
         rest: PeekRestDest::StayInOrder, if_picked: &[] }}"
    )
}

impl Tx<'_> {
    /// "Exile the top four cards of your library in a face-down pile, then
    /// exile the top four cards of your library in a face-up pile", and what
    /// is done with the two.
    pub(super) fn zones2_makes_two_piles(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let first = Self::zones2_says(
            p,
            &[
                ("DigNum", "*"),
                ("ChangeNum", "All"),
                ("DestinationZone", "Exile"),
                ("RememberChanged", "True"),
                ("ExileFaceDown", "True"),
            ],
        )?;
        let second = self.zones2_goes_on(
            sub,
            &[(
                "Dig",
                &[
                    ("DigNum", "*"),
                    ("ChangeNum", "All"),
                    ("DestinationZone", "Exile"),
                    ("Imprint", "True"),
                    ("?ExileFaceDown", "True"),
                ],
            )],
        )?;
        let one = self.plain_num(&first[0])?;
        let two = self.plain_num(&second[0])?;
        match second[1].as_str() {
            "True" if self.zones2_prints(&["of your library in another face-down pile"]) => {
                self.zones2_turns_one_up(sub, one, two)
            }
            "" if self.zones2_prints(&["of your library in a face-up pile"]) => {
                self.zones2_buries_one_and_casts(sub, one, two)
            }
            _ => None,
        }
    }

    /// "Look at the cards in each pile, then turn a pile of your choice face
    /// up. An opponent chooses one of those piles. Put all cards in the
    /// chosen pile into your hand and the rest into your graveyard."
    fn zones2_turns_one_up(
        &self,
        sub: &mut Option<String>,
        one: u32,
        two: u32,
    ) -> Option<Vec<String>> {
        let named = self.zones2_goes_on(
            sub,
            &[
                (
                    "TwoPiles",
                    &[
                        ("Zone", "Exile"),
                        ("DefinedPiles", "Remembered,Imprinted"),
                        ("ChosenPile", "*"),
                        ("KeepRemembered", "True"),
                    ],
                ),
                (
                    "TwoPiles",
                    &[
                        ("Zone", "Exile"),
                        ("DefinedPiles", "Remembered,Imprinted"),
                        ("Chooser", "Opponent"),
                        ("ChosenPile", "*"),
                        ("UnchosenPile", "*"),
                    ],
                ),
            ],
        )?;
        let up = self.zones2_only_does(
            &named[0],
            "SetState",
            &[("Defined", "Remembered"), ("Mode", "TurnFaceUp")],
        );
        if !up
            || !self.zones2_moves_the_pile(&named[1], "Hand")
            || !self.zones2_moves_the_pile(&named[2], "Graveyard")
            || !self.zones2_prints(&[
                "look at the cards in each pile, then turn a pile of your choice face up. an \
                 opponent chooses one of those piles. put all cards in the chosen pile into your \
                 hand and the rest into your graveyard",
            ])
        {
            return None;
        }
        let both = one.checked_add(two)?;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{exiled}], then: &[\
             Effect::ChooseGivenPile {{ pile_chooser: PlayerRel::You, \
             first: GivenPile::First({one}), chosen_pile: &[Effect::SetState {{ \
             subject: StateSubject::Found, transition: StateTransition::TurnFaceUp, \
             if_cant: &[] }}], unchosen_pile: &[] }}, \
             Effect::ChooseGivenPile {{ pile_chooser: PlayerRel::EachOpponent, \
             first: GivenPile::FaceDown, chosen_pile: &[{hand}], unchosen_pile: &[{bury}] }}] }}",
            exiled = face_down(&both.to_string(), "Some(PlayerRel::You)"),
            hand = all_found("Hand"),
            bury = all_found("Graveyard"),
        )])
    }

    /// "An opponent chooses one of those piles. Put that pile into your
    /// graveyard. Look at the cards in the other pile. You may cast a spell
    /// from among them without paying its mana cost. Put the rest into your
    /// hand."
    fn zones2_buries_one_and_casts(
        &mut self,
        sub: &mut Option<String>,
        one: u32,
        two: u32,
    ) -> Option<Vec<String>> {
        let named = self.zones2_goes_on(
            sub,
            &[(
                "TwoPiles",
                &[
                    ("Zone", "Exile"),
                    ("DefinedPiles", "Remembered,Imprinted"),
                    ("Chooser", "Opponent"),
                    ("ChosenPile", "*"),
                    ("UnchosenPile", "*"),
                ],
            )],
        )?;
        let mut other = Some(named[1].clone());
        self.zones2_goes_on(
            &mut other,
            &[
                (
                    "Play",
                    &[
                        ("Defined", "Remembered"),
                        ("ValidSA", "Spell"),
                        ("WithoutManaCost", "True"),
                        ("Optional", "True"),
                        ("Amount", "1"),
                        ("ForgetPlayed", "True"),
                    ],
                ),
                (
                    "ChangeZoneAll",
                    &[
                        ("ChangeType", "Card.IsRemembered"),
                        ("Origin", "Exile"),
                        ("Destination", "Hand"),
                    ],
                ),
            ],
        )?;
        if other.is_some()
            || !self.zones2_moves_the_pile(&named[0], "Graveyard")
            || !self.zones2_prints(&[
                "an opponent chooses one of those piles. put that pile into your graveyard. look \
                 at the cards in the other pile. you may cast a spell from among them without \
                 paying its mana cost. put the rest into your hand",
            ])
        {
            return None;
        }
        let spells = self.body.filter_static(
            "SPELLS",
            &format!("Filter::And(&[Filter::NONLAND, {HERE}])"),
        );
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{hidden}, Effect::ExileTop {{ \
             who: PlayerRel::You, count: Amount::Fixed({two}) }}], then: &[\
             Effect::ChooseGivenPile {{ pile_chooser: PlayerRel::EachOpponent, \
             first: GivenPile::FaceDown, chosen_pile: &[{bury}], unchosen_pile: &[\
             Effect::SetState {{ subject: StateSubject::Found, \
             transition: StateTransition::LookedAt, if_cant: &[] }}, \
             Effect::Play {{ source: PlaySource::Remembered, filter: &{spells}, \
             controller: PlayerRel::You, count: PlayCount::One, \
             cost: PlayCostMode::WithoutPayingManaCost, cast_only: true, copy: false, \
             exile_instead_of_graveyard: false, optional: true }}, {rest}] }}] }}",
            hidden = face_down(&one.to_string(), "None"),
            bury = all_found("Graveyard"),
            rest = moved("Remembered", HERE, "Hand"),
        )])
    }

    /// Whether the step `name` is `api` with exactly these parameters.
    fn zones2_only_does(&self, name: &str, api: &str, wanted: &[(&str, &str)]) -> bool {
        let mut step = Some(name.to_string());
        self.zones2_goes_on(&mut step, &[(api, wanted)]).is_some() && step.is_none()
    }

    fn zones2_moves_the_pile(&self, name: &str, to: &str) -> bool {
        self.zones2_only_does(
            name,
            "ChangeZone",
            &[
                ("Defined", "Remembered"),
                ("Origin", "Exile"),
                ("Destination", to),
            ],
        )
    }
}
