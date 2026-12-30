//! Flesh // Blood before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FLESH,
    oracle_id = "0741151a-fec0-4ed3-9295-0d0f56d24165",
    scryfall_id = "02b40fe4-901a-4832-8d52-a6bb5cc07b63",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::Red]),
    fuse = true,
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Flesh",
            mana_cost = mana!("{3}{B}{G}"),
            types = TypeSet::SORCERY,
            abilities = &[spell!(
                &[
                    Effect::exile(TargetSpec::CardInGraveyard(
                        &Filter::CREATURE,
                        PlayerRel::EachPlayer
                    )),
                    Effect::WithSecondTarget(&[Effect::AddCounter {
                        kind: CounterKind::P1P1,
                        amount: Amount::TargetPower
                    }])
                ],
                targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                    &Filter::CREATURE,
                    PlayerRel::EachPlayer
                ))),
                second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
            ),],
        ),
        face!(
            name = "Blood",
            mana_cost = mana!("{R}{G}"),
            types = TypeSet::SORCERY,
            abilities = &[spell!(
                &[Effect::ForEachTarget {
                    effects: &[Effect::WithSecondTarget(&[
                        Effect::EventObjectDealsDamageEqualToPower {
                            target: TargetSpec::AnyTarget
                        }
                    ])]
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
                second_targets = Some(TargetReq::one(TargetSpec::AnyTarget))
            ),],
        ),
    ],
);
