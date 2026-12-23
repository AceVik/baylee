//! Kamahl's Druidic Vow as rules revision 5 holds it: it revealed every card
//! its player only looks at. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static DIG1: Filter = Filter::Or(&[
    Filter::LAND,
    Filter::And(&[
        Filter::HasType(
            TypeSet::ARTIFACT
                .union(TypeSet::BATTLE)
                .union(TypeSet::CREATURE)
                .union(TypeSet::ENCHANTMENT)
                .union(TypeSet::LAND)
                .union(TypeSet::PLANESWALKER),
        ),
        Filter::HasSupertype(SupertypeSet::LEGENDARY),
        Filter::CmcAtMostX,
    ]),
]);

card!(
    index = index::KAMAHL_S_DRUIDIC_VOW,
    oracle_id = "7d012731-f921-47bf-a2da-ce494650cd4f",
    scryfall_id = "bf95ef60-e67b-466d-a6cb-d487ffa88b72",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kamahl's Druidic Vow",
        mana_cost = mana!("{X}{G}{G}"),
        types = TypeSet::SORCERY,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[spell!(&[Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::X,
        reveal_all: true,
        reveal_chosen: false,
        filter: &DIG1,
        min_pick: 0,
        max_pick: u8::MAX,
        picked: PeekPickDest::Battlefield { tapped: false },
        rest: PeekRestDest::Graveyard,
        if_picked: &[]
    }]),],
);
