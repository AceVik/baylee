//! Esper Origins // Summon: Esper Maduin — {1}{G} — Sorcery // Enchantment Creature — Saga Elemental
//! Oracle: Surveil 2. You gain 2 life. If this spell was cast from a graveyard, exile it, then put it onto the battlefield transformed under its owner's control with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
//! Oracle: Flashback {3}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! Oracle: I — Reveal the top card of your library. If it's a permanent card, put it into your hand.
//! Oracle: II — Add {G}{G}.
//! Oracle: III — Other creatures you control get +2/+2 and gain trample until end of turn.
//! Set: FIN #185 — Final Fantasy | Scryfall ID: 0f503360-216a-4629-89b2-d32072850aef | Oracle ID: 947b40a2-e272-4ef6-85fb-3d767a21bc7a
//! Face: Esper Origins — {1}{G} — Sorcery
//! Face: Summon: Esper Maduin —  — Enchantment Creature — Saga Elemental
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PERMANENT_CARD: Filter = Filter::HasType(
    TypeSet::ARTIFACT
        .union(TypeSet::BATTLE)
        .union(TypeSet::CREATURE)
        .union(TypeSet::ENCHANTMENT)
        .union(TypeSet::LAND)
        .union(TypeSet::PLANESWALKER),
);

card!(
    index = index::ESPER_ORIGINS,
    oracle_id = "947b40a2-e272-4ef6-85fb-3d767a21bc7a",
    scryfall_id = "0f503360-216a-4629-89b2-d32072850aef",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Esper Origins",
            mana_cost = mana!("{1}{G}"),
            types = TypeSet::SORCERY,
            flashback = Some(mana!("{3}{G}")),
            abilities = &[spell!(&[
                Effect::Surveil {
                    amount: Amount::Fixed(2)
                },
                Effect::gain_life(2),
                Effect::IfCastFromGraveyard {
                    effects: &[Effect::CaptureAffected {
                        first: &[Effect::ExileSource],
                        then: &[Effect::MoveAndModify {
                            subject: MoveSubject::AllInZone {
                                zone: ZoneSel::ExileAll,
                                filter: &Filter::IsRemembered
                            },
                            expected_origin: Some(ZoneRef::Exile),
                            blink: false,
                            owner_control: true,
                            tapped: false,
                            face: Some(1),
                            counters: Some((CounterKind::Finality, Amount::Fixed(1))),
                            modifiers: &[],
                            duration: Duration::Indefinitely,
                            attach_source: false,
                            when_source_leaves: None
                        }]
                    }]
                }
            ]),],
        ),
        face!(
            name = "Summon: Esper Maduin",
            types = TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
            subtypes = &[subtypes::enchantment::SAGA, subtypes::creature::ELEMENTAL],
            power = Some(4),
            toughness = Some(4),
            castable_from_hand = false,
            abilities = &[
                chapter!(
                    1,
                    &[Effect::RevealTopIf {
                        filter: &PERMANENT_CARD,
                        find: Find::HAND
                    }]
                ),
                chapter!(2, &[Effect::mana(ManaColor::Green, 2)]),
                chapter!(
                    3,
                    &[Effect::PumpFilter {
                        filter: &Filter::ANOTHER_CREATURE_YOU_CONTROL,
                        controlled_by: None,
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(2),
                        keywords: KeywordSet::TRAMPLE,
                        duration: Duration::UntilEndOfTurn
                    }]
                ),
            ],
        ),
    ],
);
