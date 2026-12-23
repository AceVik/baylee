//! Rionya, Fire Dancer as rules revision 5 holds it: a gain or a change without
//! a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Another]);

card!(
    index = index::RIONYA_FIRE_DANCER,
    oracle_id = "be4f47e9-1bd2-4aa9-bc85-3f203ad21639",
    scryfall_id = "086e68b5-0f89-46d0-9a04-7f8658a9ab53",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Rionya, Fire Dancer",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::CombatBegin,
            whose: PlayerRel::You
        },
        &[Effect::CreateTokenCopy {
            target: TargetSpec::Object(&TARGET1),
            controller: PlayerRel::You,
            amount: Amount::Plus {
                base: &Amount::SpellsCastMatchingThisTurn {
                    filter: &Filter::INSTANT_OR_SORCERY,
                    caster: PlayerRel::You
                },
                offset: 1
            },
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: true,
            cleanup: CopyCleanup::ExileAtNextEndStep
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
