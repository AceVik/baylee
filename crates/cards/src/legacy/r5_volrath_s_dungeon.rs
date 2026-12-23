//! Volrath's Dungeon as rules revision 5 holds it: played in part, with a
//! printed sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

// NOT SUPPORTED: The discard-to-put-hand-card-on-top ability is unsupported and omitted; any player may pay 5 life to destroy this enchantment only during their own turn.
card!(
    index = index::VOLRATH_S_DUNGEON,
    oracle_id = "a8b968ea-76f3-4ee7-9d53-d251d8a9faf6",
    scryfall_id = "a4ab28e1-74e1-4c4e-920f-a658c6a44d75",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Partial(
        "The discard-to-put-hand-card-on-top ability is unsupported and omitted; any player may pay 5 life to destroy this enchantment only during their own turn."
    ),
    faces = &[face!(
        name = "Volrath's Dungeon",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[activated!(
        cost!(PayLife(5)),
        &[Effect::Destroy {
            target: TargetSpec::ThisObject,
            no_regen: false,
        }],
        zone = ActivationZone::BattlefieldAnyPlayer,
        condition = Some(Condition::YourTurn),
    )],
);
