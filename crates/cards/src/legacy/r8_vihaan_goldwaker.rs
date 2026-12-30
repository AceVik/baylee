//! Vihaan, Goldwaker before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANIMATE_ALL1: Filter = Filter::And(&[
    Filter::ARTIFACT,
    Filter::HasSubtype(subtypes::artifact::TREASURE),
    Filter::ControlledByYou,
]);

card!(
    index = index::VIHAAN_GOLDWAKER,
    oracle_id = "0613a0d8-f6bc-41ca-8070-b2506f756fc8",
    scryfall_id = "7b549690-72eb-4244-bb66-996a2bd1027e",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Vihaan, Goldwaker",
        mana_cost = mana!("{R}{W}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DWARF, subtypes::creature::WARLOCK],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::Or(&[
                    Filter::HasSubtype(subtypes::creature::ASSASSIN),
                    Filter::HasSubtype(subtypes::creature::MERCENARY),
                    Filter::HasSubtype(subtypes::creature::PIRATE),
                    Filter::HasSubtype(subtypes::creature::ROGUE),
                    Filter::HasSubtype(subtypes::creature::WARLOCK)
                ]),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::AddKeyword(KeywordSet::HASTE.union(KeywordSet::VIGILANCE))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[Effect::MayDo {
                effects: &[
                    Effect::continuous(
                        &ANIMATE_ALL1,
                        Modifier::AddType(TypeSet::ARTIFACT),
                        Duration::UntilEndOfTurn
                    ),
                    Effect::continuous(
                        &ANIMATE_ALL1,
                        Modifier::AddType(TypeSet::CREATURE),
                        Duration::UntilEndOfTurn
                    ),
                    Effect::continuous(
                        &ANIMATE_ALL1,
                        Modifier::AddSubtype(subtypes::creature::CONSTRUCT),
                        Duration::UntilEndOfTurn
                    ),
                    Effect::continuous(
                        &ANIMATE_ALL1,
                        Modifier::AddSubtype(subtypes::creature::ASSASSIN),
                        Duration::UntilEndOfTurn
                    ),
                    Effect::continuous(
                        &ANIMATE_ALL1,
                        Modifier::SetPT(3, 3),
                        Duration::UntilEndOfTurn
                    )
                ]
            }]
        ),
    ],
);
