//! Jabari's Influence — {3}{W}{W} — Instant
//! Oracle: Cast this spell only after combat.
//! Oracle: Gain control of target nonartifact, nonblack creature that attacked you this turn and put a -1/-0 counter on it.
//! Set: MIR #24 — Mirage | Scryfall ID: c9f764d7-4c18-40ef-8373-ef1e2a88007e | Oracle ID: 8930b1ce-80ac-48b6-a368-ccff9fd01d38
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static ATTACKED_YOU: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::ARTIFACT),
    Filter::Not(&Filter::HasColor(ColorSet::of(Color::Black))),
    Filter::Did(
        Deed::Attacked(DefenderIs::Player(PlayerRel::You)),
        Since::ThisTurn,
    ),
]);

card!(
    index = index::JABARI_S_INFLUENCE,
    oracle_id = "8930b1ce-80ac-48b6-a368-ccff9fd01d38",
    scryfall_id = "c9f764d7-4c18-40ef-8373-ef1e2a88007e",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Jabari's Influence",
        mana_cost = mana!("{3}{W}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::GainControlEx {
                target: TargetSpec::Object(&ATTACKED_YOU),
                to: PlayerRel::You,
                duration: Duration::Indefinitely,
                untap: false,
                haste_until_eot: false
            },
            Effect::AddCounter {
                kind: CounterKind::Minus {
                    power: 1,
                    toughness: 0
                },
                amount: Amount::Fixed(1)
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&ATTACKED_YOU))),
        condition = Some(Condition::AfterCombat)
    ),],
);
