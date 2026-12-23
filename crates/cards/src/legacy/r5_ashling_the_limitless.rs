//! Ashling, the Limitless as rules revision 5 holds it: "sacrifice it" was done
//! by whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::ELEMENTAL),
    Filter::Not(&Filter::IsToken),
]);

card!(
    index = index::ASHLING_THE_LIMITLESS,
    oracle_id = "77a9e7cf-76e9-4323-8504-a5b831de00be",
    scryfall_id = "5924c01f-2815-4e37-b700-3ba6cc81e0e4",
    color_identity = ColorSet::from_slice(&[
        Color::Black,
        Color::Green,
        Color::Red,
        Color::Blue,
        Color::White
    ]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ashling, the Limitless",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::SORCERER],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::HasType(
                    TypeSet::ARTIFACT
                        .union(TypeSet::BATTLE)
                        .union(TypeSet::CREATURE)
                        .union(TypeSet::ENCHANTMENT)
                        .union(TypeSet::LAND)
                        .union(TypeSet::PLANESWALKER)
                ),
                Filter::HasSubtype(subtypes::creature::ELEMENTAL),
                Filter::OwnedByYou
            ]),
            Modifier::GrantEvoke(cost!("{4}"))
        ),
        triggered!(
            Trigger::Sacrificed {
                who: PlayerRel::You,
                filter: &TRIGGER1
            },
            &[
                Effect::CreateTokenCopy {
                    target: TargetSpec::EventObject,
                    controller: PlayerRel::You,
                    amount: Amount::Fixed(1),
                    mods: &[],
                    tapped: false,
                    attacking: false,
                    haste_until_eot: true,
                    cleanup: CopyCleanup::None
                },
                Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::AtStep {
                        step: DelayedStep::EndStep,
                        whose: Some(PlayerRel::You),
                        this_turn_only: false,
                        recurring: false
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::EachCreatedToken,
                    effects: &[Effect::PlayerMayPayManaOr {
                        player: PlayerRel::You,
                        cost: mana!("{W}{U}{B}{R}{G}"),
                        effect: &Effect::SacrificeEvent
                    }]
                }
            ]
        ),
    ],
);
