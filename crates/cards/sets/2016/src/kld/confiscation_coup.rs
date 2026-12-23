//! Confiscation Coup — {3}{U}{U} — Sorcery
//! Oracle: Choose target artifact or creature. You get {E}{E}{E}{E} (four energy counters), then you may pay an amount of {E} equal to that permanent's mana value. If you do, gain control of it.
//! Set: KLD #41 — Kaladesh | Scryfall ID: 6daf453f-54be-4346-831d-a0434aa086fe | Oracle ID: c246cdb4-2fd8-487e-944e-3e52fbd1bbaa
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CONFISCATION_COUP,
    oracle_id = "c246cdb4-2fd8-487e-944e-3e52fbd1bbaa",
    scryfall_id = "6daf453f-54be-4346-831d-a0434aa086fe",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Confiscation Coup",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::Energy {
                who: PlayerRel::You,
                amount: Amount::Fixed(4)
            },
            Effect::MayPayEnergyEqualToTargetCmcThen {
                then: &[Effect::GainControlEx {
                    target: TargetSpec::Object(&Filter::ARTIFACT_OR_CREATURE),
                    to: PlayerRel::You,
                    duration: Duration::Indefinitely,
                    untap: false,
                    haste_until_eot: false
                }]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::ARTIFACT_OR_CREATURE
        )))
    ),],
);
