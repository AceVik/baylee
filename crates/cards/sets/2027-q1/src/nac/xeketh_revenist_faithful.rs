//! Xeketh, Revenist Faithful — {1}{B}{G}{U} — Legendary Creature — Squid Warlock
//! Oracle: Each sea monster spell you cast has emerge. The emerge cost is equal to its mana cost. (You may cast a Kraken, Leviathan, Octopus, Serpent, or Whale spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
//! Oracle: Whenever a creature you control enters, if it emerged, draw two cards, then discard a card.
//! Set: NAC #8 — Nauctis: The Sunken Realm Commander | Scryfall ID: 7edeeae9-26d8-4e9f-8647-93a8f8cfd265 | Oracle ID: b08dc5e4-04fc-48ae-a5f8-7d6cbad00a74
// IMPLEMENTED — its index constant keeps the name the card was previewed under.

use crate::filters::SEA_MONSTER;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_SEA_MONSTER_SPELL: Filter = Filter::And(&[
    SEA_MONSTER,
    Filter::ControlledByYou,
    Filter::InZone(ZoneRef::Stack),
]);

static YOUR_CREATURE_THAT_EMERGED: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Emerged]);

card!(
    index = index::ZEKES_ACID_ROCK_FAN,
    oracle_id = "b08dc5e4-04fc-48ae-a5f8-7d6cbad00a74",
    scryfall_id = "7edeeae9-26d8-4e9f-8647-93a8f8cfd265",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Xeketh, Revenist Faithful",
        mana_cost = mana!("{1}{B}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SQUID, subtypes::creature::WARLOCK],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(YOUR_SEA_MONSTER_SPELL, Modifier::GrantEmergeCardManaCost),
        // The filter is the whole of "if it emerged": how a creature was cast
        // never changes, so asking again on resolution (CR 603.4) could not
        // answer otherwise.
        triggered!(
            Trigger::EntersBattlefield(&YOUR_CREATURE_THAT_EMERGED),
            &[
                Effect::draw(2),
                Effect::DiscardForPlayers {
                    who: PlayerRel::You,
                    count: 1
                }
            ]
        ),
    ],
);
