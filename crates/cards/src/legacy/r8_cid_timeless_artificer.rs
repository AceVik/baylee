//! Cid, Timeless Artificer before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::ARTIFICER),
    Filter::ControlledByYou,
]);

static COUNT2: Filter = Filter::HasSubtype(subtypes::creature::ARTIFICER);

card!(
    index = index::CID_TIMELESS_ARTIFICER,
    oracle_id = "87050537-99c9-4993-a770-4329b2e749e4",
    scryfall_id = "7fb99393-d2b6-40a6-8de7-317efdc4c50b",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    copies = CopyLimit::Any,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Cid, Timeless Artificer",
        mana_cost = mana!("{2}{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        activated!(
            cost!("{W}{U}", DiscardSelf),
            &[Effect::draw(1)],
            zone = ActivationZone::Hand
        ),
        static_ability!(
            Filter::Or(&[
                Filter::And(&[Filter::CREATURE, Filter::ARTIFACT, Filter::ControlledByYou]),
                Filter::And(&[
                    Filter::CREATURE,
                    Filter::HasSubtype(subtypes::creature::HERO),
                    Filter::ControlledByYou
                ])
            ]),
            Modifier::ModifyPTByAmount {
                power: Amount::Sum {
                    left: &Amount::CountOf {
                        filter: &COUNT1,
                        zone: ZoneSel::Battlefield
                    },
                    right: &Amount::CountOf {
                        filter: &COUNT2,
                        zone: ZoneSel::GraveyardOf(PlayerRel::You)
                    }
                },
                toughness: Amount::Sum {
                    left: &Amount::CountOf {
                        filter: &COUNT1,
                        zone: ZoneSel::Battlefield
                    },
                    right: &Amount::CountOf {
                        filter: &COUNT2,
                        zone: ZoneSel::GraveyardOf(PlayerRel::You)
                    }
                }
            }
        ),
    ],
);
