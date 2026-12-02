//! Vivien Reid — {3}{G}{G} — Legendary Planeswalker — Vivien
//! Oracle: +1: Look at the top four cards of your library. You may reveal a creature or land card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
//! Oracle: −3: Destroy target artifact, enchantment, or creature with flying.
//! Oracle: −8: You get an emblem with "Creatures you control get +2/+2 and have vigilance, trample, and indestructible."
//! Set: FDN #234 — Foundations | Scryfall ID: 38769247-42a1-4571-9071-6d59fe28650a | Oracle ID: b5f20a6d-8c3e-452f-9d98-4886f0fa052a
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static DIG1: Filter = Filter::Or(&[Filter::CREATURE, Filter::LAND]);

static TARGET2: Filter = Filter::Or(&[
    Filter::ARTIFACT,
    Filter::ENCHANTMENT,
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::FLYING)]),
]);

card!(
    index = index::VIVIEN_REID,
    oracle_id = "b5f20a6d-8c3e-452f-9d98-4886f0fa052a",
    scryfall_id = "38769247-42a1-4571-9071-6d59fe28650a",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Vivien Reid",
        mana_cost = mana!("{3}{G}{G}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::VIVIEN],
        loyalty = Some(5),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[Effect::LookAtTopFind {
                found: Find::HAND,
                count: 4,
                filter: &DIG1,
                random: true
            }]
        ),
        loyalty!(
            -3,
            &[Effect::destroy(TargetSpec::Object(&TARGET2))],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET2)))
        ),
        loyalty!(
            -8,
            &[Effect::CreateEmblem {
                abilities: &[
                    static_ability!(Filter::YOUR_CREATURE, Modifier::ModifyPT(2, 2)),
                    static_ability!(
                        Filter::YOUR_CREATURE,
                        Modifier::AddKeyword(
                            KeywordSet::VIGILANCE
                                .union(KeywordSet::TRAMPLE)
                                .union(KeywordSet::INDESTRUCTIBLE)
                        )
                    )
                ]
            }]
        ),
    ],
);
