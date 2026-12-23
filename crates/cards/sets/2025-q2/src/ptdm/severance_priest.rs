//! Severance Priest — {W}{B}{G} — Creature — Djinn Cleric
//! Oracle: Deathtouch
//! Oracle: When this creature enters, target opponent reveals their hand. You may choose a nonland card from it. If you do, exile that card.
//! Oracle: When this creature leaves the battlefield, the exiled card's owner creates an X/X white Spirit creature token, where X is the mana value of the exiled card.
//! Set: TDM #222 — Tarkir: Dragonstorm | Scryfall ID: bc779a1b-128c-4c74-bebd-bdb687867f68 | Oracle ID: 3a38bf69-511f-4851-870f-8a65641d832e
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SEVERANCE_PRIEST,
    oracle_id = "3a38bf69-511f-4851-870f-8a65641d832e",
    scryfall_id = "bc779a1b-128c-4c74-bebd-bdb687867f68",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black, Color::Green]),
    keywords = KeywordSet::DEATHTOUCH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Severance Priest",
        mana_cost = mana!("{W}{B}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DJINN, subtypes::creature::CLERIC],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[
                Effect::RevealHand {
                    who: PlayerRel::Chosen
                },
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Hand(PlayerRel::Chosen),
                    filter: &Filter::NONLAND,
                    min: 0,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::ExileLinked,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
        ),
        triggered!(
            Trigger::LeavesBattlefield(&Filter::This),
            &[Effect::CreateTokenFromLinked {
                token: &generated_tokens::SPIRIT_X_X_WHITE
            }]
        ),
    ],
);
