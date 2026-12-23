//! Combat Celebrant — {2}{R} — Creature — Human Warrior
//! Oracle: If this creature hasn't been exerted this turn, you may exert it as it attacks. When you do, untap all other creatures you control and after this phase, there is an additional combat phase. (An exerted creature won't untap during your next untap step.)
//! Set: J25 #531 — Foundations Jumpstart | Scryfall ID: b943300e-e6af-4e7f-b936-62ef9c314916 | Oracle ID: 5e15ff93-99a0-4000-918e-4bd2c257188d
// GENERATED STUB — implement abilities + tests, see docs/card-dsl.md.

// Held back: Exert is chosen as the creature attacks (CR 508.1g, 701.43d) and the engine has no exert at declare attackers, so removing it in response to its attack trigger would stop the untap and the extra combat.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::COMBAT_CELEBRANT,
    oracle_id = "5e15ff93-99a0-4000-918e-4bd2c257188d",
    scryfall_id = "b943300e-e6af-4e7f-b936-62ef9c314916",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Combat Celebrant",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(4),
        toughness = Some(1),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
