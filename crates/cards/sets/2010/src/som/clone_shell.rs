//! Clone Shell — {5} — Artifact Creature — Shapeshifter
//! Oracle: Imprint — When this creature enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom of your library in any order.
//! Oracle: When this creature dies, turn the exiled card face up. If it's a creature card, put it onto the battlefield under your control.
//! Set: 2XM #241 — Double Masters | Scryfall ID: 6c627ec9-f75c-4a9d-8a4f-1f632a67e17b | Oracle ID: 94ab7d13-bcd7-419f-9e68-bd8e7ef66d42
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CLONE_SHELL,
    oracle_id = "94ab7d13-bcd7-419f-9e68-bd8e7ef66d42",
    scryfall_id = "6c627ec9-f75c-4a9d-8a4f-1f632a67e17b",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Clone Shell",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::SHAPESHIFTER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(4),
                reveal_all: false,
                reveal_chosen: false,
                filter: &Filter::Any,
                min_pick: 1,
                max_pick: 1,
                picked: PeekPickDest::ExileFaceDown {
                    seen_by: Some(PlayerRel::You)
                },
                rest: PeekRestDest::BottomOfLibrary { random: false },
                if_picked: &[]
            }]
        ),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[
                Effect::SetState {
                    subject: StateSubject::LinkedExile,
                    transition: StateTransition::TurnFaceUp,
                    if_cant: &[]
                },
                Effect::MoveAndModify {
                    subject: MoveSubject::AllInZone {
                        zone: ZoneSel::LinkedExile,
                        filter: &Filter::HasType(TypeSet::CREATURE)
                    },
                    expected_origin: Some(ZoneRef::Exile),
                    blink: false,
                    owner_control: false,
                    tapped: false,
                    face: None,
                    counters: None,
                    modifiers: &[],
                    duration: Duration::Indefinitely,
                    attach_source: false,
                    when_source_leaves: None
                }
            ]
        ),
    ],
);
