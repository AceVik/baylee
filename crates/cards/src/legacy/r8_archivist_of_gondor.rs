//! Archivist of Gondor before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[Filter::IsCommander, Filter::OwnedByYou]);

card!(
    index = index::ARCHIVIST_OF_GONDOR,
    oracle_id = "a086f7a5-1319-4c5d-b23f-41bec2f81027",
    scryfall_id = "ec691418-1075-477f-b0df-f0d064588baf",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Archivist of Gondor",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ADVISOR],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&TRIGGER1),
            &[Effect::BecomeMonarch(PlayerRel::You)],
            condition = Some(Condition::Not(&Condition::IsMonarch(PlayerRel::EachPlayer)))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::ActivePlayer
            }],
            condition = Some(Condition::IsMonarch(PlayerRel::ActivePlayer))
        ),
    ],
);
