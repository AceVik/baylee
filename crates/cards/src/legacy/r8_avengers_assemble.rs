//! Avengers Assemble! before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::HasSubtype(subtypes::creature::HERO);

card!(
    index = index::AVENGERS_ASSEMBLE,
    oracle_id = "3477e1cc-46af-46f4-9ea2-bdf0bf1f880e",
    scryfall_id = "bf736399-af74-4f52-9159-67ea67d0cf83",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Avengers Assemble!",
        mana_cost = mana!("{4}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::HERO),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(2, 2)
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::draw(1)],
            condition = Some(Condition::AmountAtLeast(
                Amount::Sum {
                    left: &Amount::EnteredThisTurn {
                        filter: &COUNT1,
                        from: None,
                        to: ZoneRef::Battlefield,
                        owner_or_ctrl: PlayerRel::You,
                        exclude_source: false
                    },
                    right: &Amount::CreaturesAttackedThisTurn {
                        filter: &COUNT1,
                        controller: PlayerRel::You
                    }
                },
                1
            ))
        ),
    ],
);
