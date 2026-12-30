//! Codie, Vociferous Codex as rules revision 8 holds it: The prohibition also
//! stops instants and sorceries. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static REVEAL_UNTIL1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::HasType(TypeSet::INSTANT),
        Filter::And(&[
            Filter::CmcAtMostAmount(&Amount::EventManaValue),
            Filter::Not(&Filter::CmcEqualsAmount(&Amount::EventManaValue)),
        ]),
    ]),
    Filter::And(&[
        Filter::HasType(TypeSet::SORCERY),
        Filter::And(&[
            Filter::CmcAtMostAmount(&Amount::EventManaValue),
            Filter::Not(&Filter::CmcEqualsAmount(&Amount::EventManaValue)),
        ]),
    ]),
]);

card!(
    index = index::CODIE_VOCIFEROUS_CODEX,
    oracle_id = "67a9357c-4713-4e01-a60d-532bf0dd80b6",
    scryfall_id = "ea476ee1-67d9-4dd8-a5ac-f68a155eb18b",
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
        name = "Codie, Vociferous Codex",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::BOOK, subtypes::creature::CONSTRUCT],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::Any,
            Modifier::PlayersCantCast {
                who: PlayerRel::You,
                filter: &Filter::Any
            }
        ),
        mana_ability!(
            cost!("{4}", TapSelf),
            &[
                Effect::mana(ManaColor::White, 1),
                Effect::mana(ManaColor::Blue, 1),
                Effect::mana(ManaColor::Black, 1),
                Effect::mana(ManaColor::Red, 1),
                Effect::mana(ManaColor::Green, 1),
                Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::OnTrigger {
                        trigger: &Trigger::SpellCast(&Filter::ControlledByYou),
                        watch: TriggerRemember::None,
                        duration: DelayedDuration::OneShotThisTurn
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::None,
                    effects: &[Effect::RevealUntilThen {
                        library: PlayerRel::You,
                        filter: &REVEAL_UNTIL1,
                        count: Amount::Fixed(1),
                        max_revealed: None,
                        exile_while_revealing: true,
                        found: RevealUntilFound::Exile,
                        rest: RevealUntilRest::BottomRandom,
                        then: &[Effect::ExileWithPermission {
                            target: TargetSpec::EventObject,
                            until: None,
                            permission: ExilePermission::cast(PlayWindow::ThisTurn)
                                .without_paying_mana_cost()
                        }]
                    }]
                }
            ]
        ),
    ],
);
