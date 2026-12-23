//! Glorious Gale — {1}{U} — Instant
//! Oracle: Counter target creature spell. If it was a legendary spell, the Ring tempts you.
//! Set: LTR #51 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: 6e1057de-5710-415c-9a51-1d8bd86021a3 | Oracle ID: 858265c2-6415-4938-a6ec-734d53046100
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static LEGENDARY: Filter = Filter::HasSupertype(SupertypeSet::LEGENDARY);

card!(
    index = index::GLORIOUS_GALE,
    oracle_id = "858265c2-6415-4938-a6ec-734d53046100",
    scryfall_id = "6e1057de-5710-415c-9a51-1d8bd86021a3",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Glorious Gale",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::IfTargetMatchesElse {
            filter: &LEGENDARY,
            then: &[Effect::CounterTargetSpell, Effect::RingTemptsYou],
            otherwise: &[Effect::CounterTargetSpell]
        }],
        targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::CREATURE)))
    ),],
);
