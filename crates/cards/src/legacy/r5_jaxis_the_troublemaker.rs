//! Jaxis, the Troublemaker as rules revision 5 holds it: a gain or a change
//! without a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);

card!(
    index = index::JAXIS_THE_TROUBLEMAKER,
    oracle_id = "764121bf-535d-40d0-ab9d-65486da31734",
    scryfall_id = "78127c0c-672f-4e4b-9c23-6a5f237228fd",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Jaxis, the Troublemaker",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(2),
        toughness = Some(3),
        blitz = Some(cost!("{1}{R}")),
    ),],
    abilities = &[activated!(
        cost!("{R}", TapSelf, Discard(&Filter::Any)),
        &[Effect::CaptureAffected {
            first: &[Effect::CreateTokenCopy {
                target: TargetSpec::Object(&TARGET1),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: true,
                cleanup: CopyCleanup::SacrificeAtNextEndStep
            }],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::ModifyEvent {
                    modifier: Modifier::GrantTriggered {
                        trigger: Trigger::Dies(&Filter::This),
                        effects: &[Effect::draw(1)],
                        target: None
                    },
                    duration: Duration::UntilEndOfTurn
                }]
            }]
        }],
        timing = ActivationTiming::SorcerySpeed,
        target = Some(TargetSpec::Object(&TARGET1))
    ),],
);
