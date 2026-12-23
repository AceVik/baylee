//! Parapet as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PARAPET,
    oracle_id = "4e73634a-9df8-4c36-b1d2-f366eae902fc",
    scryfall_id = "a7bbcaa9-edbf-48ad-bcd2-65e8fb9bb938",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Partial(
        "creatures you control get +0/+1, cast at sorcery speed only; casting it as though it had flash, with the sacrifice at the next cleanup step when it is cast at a time a sorcery couldn't have been cast, is not supported (flash is left off, since without the sacrifice it would be stronger than printed)"
    ),
    faces = &[face!(
        name = "Parapet",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::ModifyPT(0, 1)
    )],
);
