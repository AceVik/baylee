//! Pale Wayfarer — {5}{W}{W} — Creature — Spirit Giant
//! Oracle: {2}{W}{W}, {Q}: Target creature gains protection from the color of its controller's choice until end of turn. ({Q} is the untap symbol.)
//! Set: SHM #17 — Shadowmoor | Scryfall ID: f852508e-7087-42e1-ad9b-c84708e92de7 | Oracle ID: 06b8acf2-3f2f-4e8f-9584-8d2ffa18a496
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::PALE_WAYFARER,
    oracle_id = "06b8acf2-3f2f-4e8f-9584-8d2ffa18a496",
    scryfall_id = "f852508e-7087-42e1-ad9b-c84708e92de7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Pale Wayfarer",
        mana_cost = mana!("{5}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT, subtypes::creature::GIANT],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[activated!(
        cost!("{2}{W}{W}", UntapSelf),
        &[Effect::AsPlayer {
            who: PlayerRel::ControllerOfTarget,
            effects: &[Effect::ProtectionFromChosenColor {
                duration: Duration::UntilEndOfTurn
            }]
        }],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),],
);
