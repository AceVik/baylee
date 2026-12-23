//! Shifting Grift — {U}{U} — Sorcery
//! Oracle: Spree (Choose one or more additional costs.)
//! Oracle: + {2} — Exchange control of two target creatures.
//! Oracle: + {1} — Exchange control of two target artifacts.
//! Oracle: + {1} — Exchange control of two target enchantments.
//! Set: OTJ #66 — Outlaws of Thunder Junction | Scryfall ID: 20b8313b-a680-4dca-959a-1a7fa5cb4b1b | Oracle ID: 763d60ea-a0ad-4f13-b8a7-aa1515283266
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "Exchange control of two target …": one instance of the word "target", so
/// both are one group and another mode may name the same permanent again
/// (CR 601.2c). The step for the first of them asks for an exchange with
/// itself, which is nothing; the step for the second is the exchange, and
/// with one of the two gone there is no second step (CR 701.12a).
static EXCHANGE_THE_TWO: &[Effect] = &[Effect::RememberTargetsThen {
    then: &[Effect::ForEachRemembered {
        filter: &Filter::Any,
        effects: &[Effect::ExchangeControlOfEventAndTarget],
    }],
}];

card!(
    index = index::SHIFTING_GRIFT,
    oracle_id = "763d60ea-a0ad-4f13-b8a7-aa1515283266",
    scryfall_id = "20b8313b-a680-4dca-959a-1a7fa5cb4b1b",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::SPREE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Shifting Grift",
        mana_cost = mana!("{U}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount { min: 1, max: 3 },
        modes: &[
            mode!(
                EXCHANGE_THE_TWO,
                targets = Some(TargetReq::exactly(TargetSpec::Object(&Filter::CREATURE), 2)),
                additional_cost = Some(mana!("{2}"))
            ),
            mode!(
                EXCHANGE_THE_TWO,
                targets = Some(TargetReq::exactly(TargetSpec::Object(&Filter::ARTIFACT), 2)),
                additional_cost = Some(mana!("{1}"))
            ),
            mode!(
                EXCHANGE_THE_TWO,
                targets = Some(TargetReq::exactly(
                    TargetSpec::Object(&Filter::ENCHANTMENT),
                    2
                )),
                additional_cost = Some(mana!("{1}"))
            )
        ]
    },],
);
