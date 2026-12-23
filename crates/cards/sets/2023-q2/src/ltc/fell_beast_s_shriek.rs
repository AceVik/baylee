//! Fell Beast's Shriek — {U}{R} — Sorcery
//! Oracle: Each opponent chooses a creature they control. Tap and goad the chosen creatures. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
//! Oracle: Splice onto instant or sorcery {2}{U}{R} (As you cast an instant or sorcery spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
//! Set: LTC #508 — Tales of Middle-earth Commander | Scryfall ID: 50970601-519b-485a-81ba-280458f27d6a | Oracle ID: d660f6a0-3642-4445-b877-fda2a2950680
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static CREATURE_THEY_CONTROL: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByChooser]);

card!(
    index = index::FELL_BEAST_S_SHRIEK,
    oracle_id = "d660f6a0-3642-4445-b877-fda2a2950680",
    scryfall_id = "50970601-519b-485a-81ba-280458f27d6a",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    keywords = KeywordSet::SPLICE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fell Beast's Shriek",
        mana_cost = mana!("{U}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[
        AbilityDef::splice_mana(&Filter::INSTANT_OR_SORCERY, mana!("{2}{U}{R}")),
        spell!(&[Effect::CaptureAffected {
            first: &[Effect::RepeatEach {
                domain: RepeatDomain::EachOpponent,
                effects: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::EventPlayer,
                    zone: ChooseZone::Battlefield,
                    filter: &CREATURE_THEY_CONTROL,
                    min: 1,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }]
            }],
            then: &[
                Effect::TapAll {
                    filter: &Filter::IsRemembered
                },
                Effect::GoadAll {
                    filter: &Filter::IsRemembered,
                    controlled_by: None
                }
            ]
        }]),
    ],
);
