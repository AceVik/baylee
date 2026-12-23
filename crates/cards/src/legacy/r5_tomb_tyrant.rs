//! Tomb Tyrant as rules revision 5 holds it: it takes in objects with the type
//! that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ZOMBIE),
]);

static CHOOSE_CONSTRAINED2: Filter = Filter::HasSubtype(subtypes::creature::ZOMBIE);

card!(
    index = index::TOMB_TYRANT,
    oracle_id = "0fb2c61a-9e74-4ee2-810a-b77a3b45f446",
    scryfall_id = "73315f75-252e-4db2-b48c-a60eafaf25e3",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Tomb Tyrant",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE, subtypes::creature::NOBLE],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::ZOMBIE),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        activated!(
            cost!("{2}{B}", TapSelf, Sacrifice(&Filter::YOUR_CREATURE)),
            &[Effect::ChooseCardConstrained {
                chooser: PlayerRel::You,
                zone: ChooseZone::Graveyard(PlayerRel::You),
                filter: &CHOOSE_CONSTRAINED2,
                min: 0,
                max: Amount::Fixed(1),
                at_random: true,
                distinct_names: false,
                reveal_chosen: false,
                movement: ChooseMove::Battlefield { tapped: false },
                then: &[]
            }],
            condition = Some(Condition::All(&[
                Condition::YourTurn,
                Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &COUNT1,
                        zone: ZoneSel::GraveyardOf(PlayerRel::You)
                    },
                    3
                )
            ]))
        ),
    ],
);
