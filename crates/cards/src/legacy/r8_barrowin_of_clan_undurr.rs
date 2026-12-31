//! Barrowin of Clan Undurr before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GRAVE_CHOICE1: Filter = Filter::And(&[Filter::CREATURE, Filter::CmcAtMost(3)]);

card!(
    index = index::BARROWIN_OF_CLAN_UNDURR,
    oracle_id = "c16d5daf-4995-4342-815c-a6b29d594f26",
    scryfall_id = "6896c311-5593-4437-b945-43ade9665e43",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Barrowin of Clan Undurr",
        mana_cost = mana!("{2}{W}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DWARF, subtypes::creature::CLERIC],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(Trigger::ETB, &[Effect::VentureIntoTheDungeon]),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::ChooseFromYourGraveyard {
                filter: &GRAVE_CHOICE1,
                destination: SearchDest::Battlefield,
                tapped: false,
                optional: true
            }],
            condition = Some(Condition::CompletedADungeon(PlayerRel::You))
        ),
    ],
);
