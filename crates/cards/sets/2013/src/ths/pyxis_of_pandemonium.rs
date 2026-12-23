//! Pyxis of Pandemonium — {1} — Artifact
//! Oracle: {T}: Each player exiles the top card of their library face down.
//! Oracle: {7}, {T}, Sacrifice this artifact: Each player turns face up all cards they own exiled with this artifact, then puts all permanent cards among them onto the battlefield.
//! Set: THS #220 — Theros | Scryfall ID: dbc6a246-f32a-4dc0-9785-4038804f372f | Oracle ID: 4b746fe1-4c11-4dfd-bdc9-edd394478861
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PYXIS_OF_PANDEMONIUM,
    oracle_id = "4b746fe1-4c11-4dfd-bdc9-edd394478861",
    scryfall_id = "dbc6a246-f32a-4dc0-9785-4038804f372f",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Pyxis of Pandemonium",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        activated!(
            cost!(TapSelf),
            &[Effect::ExileFaceDown {
                cards: HiddenCards::Top {
                    library: PlayerRel::EachPlayer,
                    count: Amount::Fixed(1)
                },
                seen_by: HiddenSight::Nobody
            }]
        ),
        activated!(
            cost!("{7}", TapSelf, SacrificeSelf),
            &[
                Effect::SetState {
                    subject: StateSubject::LinkedExile,
                    transition: StateTransition::TurnFaceUp,
                    if_cant: &[]
                },
                Effect::MoveAndModify {
                    subject: MoveSubject::AllInZone {
                        zone: ZoneSel::LinkedExile,
                        filter: &Filter::HasType(
                            TypeSet::ARTIFACT
                                .union(TypeSet::BATTLE)
                                .union(TypeSet::CREATURE)
                                .union(TypeSet::ENCHANTMENT)
                                .union(TypeSet::LAND)
                                .union(TypeSet::PLANESWALKER)
                        )
                    },
                    expected_origin: Some(ZoneRef::Exile),
                    blink: false,
                    owner_control: true,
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
