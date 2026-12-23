//! Sorin, Lord of Innistrad — {2}{W}{B} — Legendary Planeswalker — Sorin
//! Oracle: +1: Create a 1/1 black Vampire creature token with lifelink.
//! Oracle: −2: You get an emblem with "Creatures you control get +1/+0."
//! Oracle: −6: Destroy up to three target creatures and/or other planeswalkers. Return each card put into a graveyard this way to the battlefield under your control.
//! Set: LCC #289 — The Lost Caverns of Ixalan Commander | Scryfall ID: ab98caf7-cc24-4027-ad8a-026150b61858 | Oracle ID: 5c780dda-ee76-482a-a610-53c321c4fdec
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CREATURE_OR_OTHER_PLANESWALKER: Filter = Filter::Or(&[
    Filter::CREATURE,
    Filter::And(&[Filter::PLANESWALKER, Filter::Another]),
]);

card!(
    index = index::SORIN_LORD_OF_INNISTRAD,
    oracle_id = "5c780dda-ee76-482a-a610-53c321c4fdec",
    scryfall_id = "ab98caf7-cc24-4027-ad8a-026150b61858",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sorin, Lord of Innistrad",
        mana_cost = mana!("{2}{W}{B}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::SORIN],
        loyalty = Some(3)
    )],
    abilities = &[
        loyalty!(
            1,
            &[Effect::CreateToken {
                token: &generated_tokens::VAMPIRE_1_1_BLACK_LIFELINK_OF_SORIN
            }]
        ),
        loyalty!(
            -2,
            &[Effect::CreateEmblem {
                abilities: &[static_ability!(
                    Filter::YOUR_CREATURE,
                    Modifier::ModifyPT(1, 0)
                )]
            }]
        ),
        loyalty!(
            -6,
            &[Effect::CaptureAffected {
                first: &[Effect::destroy(TargetSpec::Object(
                    &CREATURE_OR_OTHER_PLANESWALKER
                ))],
                then: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Remembered,
                    filter: &Filter::InZone(ZoneRef::Graveyard),
                    min: 0,
                    max: Amount::Fixed(0),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::Battlefield { tapped: false },
                    then: &[],
                    for_unchosen: &[]
                }]
            }],
            targets = Some(TargetReq::up_to(
                TargetSpec::Object(&CREATURE_OR_OTHER_PLANESWALKER),
                3
            ))
        )
    ],
);
