//! Will of the Jeskai as rules revision 9 holds it: a player who can't draw
//! that many cards may still choose to. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static CHECK1: Filter = Filter::And(&[Filter::IsCommander, Filter::ControlledByYou]);

static FLASHBACK2: Filter = Filter::And(&[
    Filter::Or(&[
        Filter::And(&[Filter::HasType(TypeSet::INSTANT), Filter::OwnedByYou]),
        Filter::And(&[Filter::HasType(TypeSet::SORCERY), Filter::OwnedByYou]),
    ]),
    Filter::InZone(ZoneRef::Graveyard),
]);

card!(
    index = index::WILL_OF_THE_JESKAI,
    oracle_id = "2c3e6377-d09c-46b6-8a83-ada4a2930b14",
    scryfall_id = "d05bac1f-d455-4528-93b2-a94c29b5dc2c",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Will of the Jeskai",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::SORCERY,
        modes_instead = Some(ModesInstead {
            condition: Condition::ControlCount(&CHECK1, 1),
            choose: ModeCount { min: 1, max: 2 }
        }),
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(&[Effect::CaptureAffected {
                first: &[Effect::AskPlayers {
                    players: PlayerRel::EachPlayer,
                    needs: AskNeeds::Nothing
                }],
                then: &[
                    Effect::DiscardHand {
                        who: PlayerRel::RememberedPlayer
                    },
                    Effect::DrawCardsFor {
                        amount: Amount::Fixed(5),
                        who: PlayerRel::RememberedPlayer
                    }
                ]
            }]),
            mode!(&[Effect::continuous(
                &FLASHBACK2,
                Modifier::GrantsFlashback,
                Duration::UntilEndOfTurn
            )])
        ]
    },],
);
