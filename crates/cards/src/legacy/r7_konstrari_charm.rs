//! Konstrari Charm as rules revision 7 holds it: its target had to be the
//! player's own, though the card does not say whose. Fixed in revision 8
//! (`COMPAT(rules_revision 8)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::FLYING)]);

card!(
    index = index::KONSTRARI_CHARM,
    oracle_id = "40961b23-b153-434a-aeb9-b9c2ff613dcb",
    scryfall_id = "7d29dfa1-9582-47bc-8f42-62b611bdcc4e",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Konstrari Charm",
        mana_cost = mana!("{R}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(
                &[Effect::DealDamage {
                    amount: Amount::Fixed(6),
                    target: TargetSpec::Object(&TARGET1)
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
            ),
            mode!(
                &[
                    Effect::AddCounter {
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(2)
                    },
                    Effect::PumpTarget {
                        power: Amount::Fixed(0),
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::TRAMPLE,
                        duration: Duration::UntilEndOfTurn
                    }
                ],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
            ),
            mode!(&[Effect::mana(ManaColor::Colorless, 3)])
        ]
    },],
);
