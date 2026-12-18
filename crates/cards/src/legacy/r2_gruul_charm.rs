//! Gruul Charm as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static EFFECT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasKeyword(KeywordSet::FLYING)),
]);

static EACH2: Filter = Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::FLYING)]);

card!(
    index = index::GRUUL_CHARM,
    oracle_id = "e552cab2-cee0-4420-9419-4bada4b2f241",
    scryfall_id = "9235afe5-0a6b-43c2-921c-18524cf032f1",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Gruul Charm",
        mana_cost = mana!("{R}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(&[Effect::continuous(
                &EFFECT1,
                Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
                Duration::UntilEndOfTurn
            )]),
            mode!(&[Effect::GainControlAll {
                filter: &Filter::OwnedByYou,
                to: PlayerRel::You
            }]),
            mode!(&[Effect::DealDamageEach {
                amount: Amount::Fixed(3),
                filter: &EACH2
            }])
        ]
    },],
);
