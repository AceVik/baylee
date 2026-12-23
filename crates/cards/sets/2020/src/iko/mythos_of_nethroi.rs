//! Mythos of Nethroi — {2}{B} — Instant
//! Oracle: Destroy target nonland permanent if it's a creature or if {G}{W} was spent to cast this spell.
//! Set: IKO #97 — Ikoria: Lair of Behemoths | Scryfall ID: 6abc24e1-e721-471a-9efd-547f320675b0 | Oracle ID: 16da72a3-d980-4dd8-99f2-8191cce00978
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static GREEN_AND_WHITE_SPENT: Condition = Condition::All(&[
    Condition::AmountAtLeast(Amount::ManaColorSpentToCast(ManaColor::Green), 1),
    Condition::AmountAtLeast(Amount::ManaColorSpentToCast(ManaColor::White), 1),
]);

card!(
    index = index::MYTHOS_OF_NETHROI,
    oracle_id = "16da72a3-d980-4dd8-99f2-8191cce00978",
    scryfall_id = "6abc24e1-e721-471a-9efd-547f320675b0",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mythos of Nethroi",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::IfCondition {
            condition: Condition::Any(&[
                Condition::ObjectMatches {
                    what: &TargetSpec::Object(&Filter::NONLAND),
                    filter: &Filter::CREATURE
                },
                GREEN_AND_WHITE_SPENT,
            ]),
            then: &[Effect::destroy(TargetSpec::Object(&Filter::NONLAND))],
            otherwise: &[]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::NONLAND)))
    ),],
);
