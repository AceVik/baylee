//! Perplex — {1}{U}{B} — Instant
//! Oracle: Counter target spell unless its controller discards their hand.
//! Oracle: Transmute {1}{U}{B} ({1}{U}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
//! Set: RAV #217 — Ravnica: City of Guilds | Scryfall ID: 0db57459-29f0-4ef6-b256-56955036c0ef | Oracle ID: 904f9e0c-cb7f-4611-8bf7-2e408e8ab237
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PERPLEX,
    oracle_id = "904f9e0c-cb7f-4611-8bf7-2e408e8ab237",
    scryfall_id = "0db57459-29f0-4ef6-b256-56955036c0ef",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::TRANSMUTE,
    faces = &[face!(
        name = "Perplex",
        mana_cost = mana!("{1}{U}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[
        AbilityDef::transmute(mana!("{1}{U}{B}")),
        spell!(
            &[Effect::PlayerMayPayTogether(&PriceTogether {
                player: PlayerRel::ControllerOfTarget,
                objects: None,
                life: 0,
                paid: &[Effect::DiscardHand {
                    who: PlayerRel::ControllerOfTarget
                }],
                unpaid: &[Effect::CounterTargetSpell],
            })],
            targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
        ),
    ],
);
