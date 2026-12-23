//! Inalla, Archmage Ritualist as rules revision 5 holds it: a gain or a change
//! without a printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::WIZARD),
    Filter::ControlledByYou,
    Filter::Not(&Filter::IsToken),
    Filter::Another,
]);

static COST2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::WIZARD),
    Filter::ControlledByYou,
]);

card!(
    index = index::INALLA_ARCHMAGE_RITUALIST,
    oracle_id = "21bdba6e-3f9d-4ead-8212-0cbb0ce7f8cc",
    scryfall_id = "7c6e803a-451c-4aa6-97a2-400077f32c47",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Inalla, Archmage Ritualist",
        mana_cost = mana!("{2}{U}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(4),
        toughness = Some(5),
    ),],
    abilities = &[
        triggered!(
            Trigger::EntersBattlefield(&TRIGGER1),
            &[Effect::PlayerMayPayThen {
                player: PlayerRel::You,
                mana: Amount::Fixed(1),
                effects: &[Effect::CreateTokenCopy {
                    target: TargetSpec::EventObject,
                    controller: PlayerRel::You,
                    amount: Amount::Fixed(1),
                    mods: &[],
                    tapped: false,
                    attacking: false,
                    haste_until_eot: true,
                    cleanup: CopyCleanup::ExileAtNextEndStep
                }]
            }],
            zone = TriggerZone::Command,
            condition = Some(Condition::SourceInZone(ZoneRef::Command))
        ),
        triggered!(
            Trigger::EntersBattlefield(&TRIGGER1),
            &[Effect::PlayerMayPayThen {
                player: PlayerRel::You,
                mana: Amount::Fixed(1),
                effects: &[Effect::CreateTokenCopy {
                    target: TargetSpec::EventObject,
                    controller: PlayerRel::You,
                    amount: Amount::Fixed(1),
                    mods: &[],
                    tapped: false,
                    attacking: false,
                    haste_until_eot: true,
                    cleanup: CopyCleanup::ExileAtNextEndStep
                }]
            }],
            condition = Some(Condition::SourceInZone(ZoneRef::Battlefield))
        ),
        activated!(
            cost!(TapN {
                filter: &COST2,
                count: 5
            }),
            &[Effect::LoseLife {
                amount: Amount::Fixed(7),
                target: PlayerRel::Chosen
            }],
            target = Some(TargetSpec::AnyPlayer)
        ),
    ],
);
