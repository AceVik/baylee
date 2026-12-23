//! Apprentice Necromancer as rules revision 5 holds it: "sacrifice it" was done
//! by whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::APPRENTICE_NECROMANCER,
    oracle_id = "d1a6aa5f-2ad6-4bc7-82f0-4262f66af730",
    scryfall_id = "18d86ad3-e0a1-43da-9dc1-a9028b719c99",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Apprentice Necromancer",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{B}", TapSelf, SacrificeSelf),
        &[
            Effect::reanimate(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::You,
            )),
            Effect::continuous(
                &Filter::This,
                Modifier::AddKeyword(KeywordSet::HASTE),
                Duration::Indefinitely,
            ),
            Effect::AtNextEndStep {
                effects: &[Effect::SacrificeEvent],
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::CREATURE,
            PlayerRel::You,
        ))),
    )],
);
