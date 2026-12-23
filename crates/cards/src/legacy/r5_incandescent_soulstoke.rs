//! Incandescent Soulstoke as rules revision 5 holds it: "sacrifice it" was done
//! by whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUT_CHOICE1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ELEMENTAL),
]);

card!(
    index = index::INCANDESCENT_SOULSTOKE,
    oracle_id = "934bd9f9-937b-4c6b-a849-012ae6bd3321",
    scryfall_id = "c1597a95-3175-42f7-abce-2f6f969c5faa",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Incandescent Soulstoke",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::SHAMAN],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::ELEMENTAL),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        activated!(
            cost!("{1}{R}", TapSelf),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Hand(PlayerRel::You),
                filter: &PUT_CHOICE1,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Battlefield { tapped: false },
                not_chosen_movement: ChooseMove::None,
                then: &[
                    Effect::ModifyEvent {
                        modifier: Modifier::AddKeyword(KeywordSet::HASTE),
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::RegisterDelayedTrigger {
                        when: DelayedTriggerWhen::AtStep {
                            step: DelayedStep::EndStep,
                            whose: None,
                            this_turn_only: false,
                            recurring: false
                        },
                        condition: None,
                        targets: None,
                        remember: TriggerRemember::EventObject,
                        effects: &[Effect::SacrificeEvent]
                    }
                ],
                for_unchosen: &[]
            }]
        ),
    ],
);
