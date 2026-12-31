//! Ian the Reckless before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::Modified,
]);

card!(
    index = index::IAN_THE_RECKLESS,
    oracle_id = "0727ce6a-aae2-4ddc-9e6c-b18011c5bd37",
    scryfall_id = "4cd46b6a-eb20-4ffa-94e0-47d1d2d46087",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ian the Reckless",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::MayDo {
            effects: &[
                Effect::DealDamage {
                    amount: Amount::SourcePower,
                    target: TargetSpec::Player(PlayerRel::You)
                },
                Effect::DealDamage {
                    amount: Amount::SourcePower,
                    target: TargetSpec::Player(PlayerRel::You)
                }
            ]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyTarget)),
        condition = Some(Condition::SourceMatches(&CHECK1))
    ),],
);
