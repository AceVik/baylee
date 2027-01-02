//! Gornog, the Red Reaper as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::COWARD),
]);

static TRIGGER2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::WARRIOR),
    Filter::ControlledByYou,
]);

static COUNT3: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::COWARD),
    Filter::ControlledByOpponent,
]);

card!(
    index = index::GORNOG_THE_RED_REAPER,
    oracle_id = "adfd6c2d-a7f8-4f5c-bc31-d65c8150ed49",
    scryfall_id = "c80a88ae-f2f2-426a-88f3-76b5d598c25f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Gornog, the Red Reaper",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::MINOTAUR, subtypes::creature::WARRIOR],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::WARRIOR)
            ]),
            Modifier::CantBeBlockedBy(&BLOCKER1)
        ),
        triggered!(
            Trigger::AttackersDeclaredAtTarget {
                attackers: &TRIGGER2,
                attacked: AttackedTargetKind::Player,
                exact_count: None
            },
            &[Effect::ModifyTargets {
                modifier: Modifier::ReplaceCreatureTypes(subtypes::creature::COWARD),
                duration: Duration::Indefinitely
            }],
            targets = Some(TargetReq::one(TargetSpec::ObjectOfEventPlayer(
                &Filter::CREATURE
            )))
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::WARRIOR),
                Filter::Attacking,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPTByAmount {
                power: Amount::CountOf {
                    filter: &COUNT3,
                    zone: ZoneSel::Battlefield
                },
                toughness: Amount::Fixed(0)
            }
        ),
    ],
);
