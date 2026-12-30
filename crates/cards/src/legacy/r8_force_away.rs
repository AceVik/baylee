//! Force Away before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

static CHECK1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::PowerAtLeast(4),
]);

card!(
    index = index::FORCE_AWAY,
    oracle_id = "4770ec88-bc7b-457e-8f67-ae46e2cf4caa",
    scryfall_id = "dda70b3e-4b70-404e-a579-41dd126be084",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Force Away",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::bounce(TargetSpec::Object(&Filter::CREATURE)),
            Effect::MayDo {
                effects: &[
                    Effect::draw(1),
                    Effect::IfCondition {
                        condition: Condition::ControlCount(&CHECK1, 1),
                        then: &[Effect::DiscardForPlayers {
                            who: PlayerRel::You,
                            count: 1
                        }],
                        otherwise: &[]
                    }
                ]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
