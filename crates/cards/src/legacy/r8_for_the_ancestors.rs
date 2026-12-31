//! For the Ancestors before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

static DIG1: Filter = Filter::And(&[Filter::CREATURE, Filter::MatchesChosenTypeOfSource]);

card!(
    index = index::FOR_THE_ANCESTORS,
    oracle_id = "4caa3c55-41b3-48a3-b6a8-4d23aff7d00d",
    scryfall_id = "0da1b0a5-b6ca-41f8-be1c-05a56383c9a9",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "For the Ancestors",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::INSTANT,
        flashback = Some(mana!("{3}{G}")),
    ),],
    abilities = &[spell!(&[
        Effect::ChooseCreatureType { exclude: None },
        Effect::PeekAndReveal {
            library: PlayerRel::You,
            count: Amount::Fixed(6),
            reveal_all: false,
            reveal_chosen: true,
            filter: &DIG1,
            min_pick: 0,
            max_pick: u8::MAX,
            picked: PeekPickDest::Hand,
            rest: PeekRestDest::BottomOfLibrary { random: true },
            if_picked: &[]
        }
    ]),],
);
