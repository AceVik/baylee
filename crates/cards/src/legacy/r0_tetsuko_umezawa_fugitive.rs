//! Tetsuko Umezawa, Fugitive as rules revision 0 plays it: "can't be
//! blocked" is a keyword granted in layer 6, so a creature's power and
//! toughness are read before its counters and a 0/0 Army with three +1/+1
//! counters stays unblockable (report 01a23c74; fixed in revision 1). A
//! verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::TETSUKO_UMEZAWA_FUGITIVE,
    oracle_id = "ceeeacbc-01b0-4421-aaca-2ce6cdbe45d7",
    scryfall_id = "3983d71e-3c23-4b36-b331-08e0707d8245",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Tetsuko Umezawa, Fugitive",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ROGUE],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[static_ability!(
        Filter::Or(&[
            Filter::And(&[
                Filter::CREATURE,
                Filter::ControlledByYou,
                Filter::PowerAtMost(1)
            ]),
            Filter::And(&[
                Filter::CREATURE,
                Filter::ControlledByYou,
                Filter::ToughnessAtMost(1)
            ])
        ]),
        Modifier::AddKeyword(KeywordSet::UNBLOCKABLE)
    ),],
);
