//! Furious Rise — {2}{R} — Enchantment
//! Oracle: At the beginning of your end step, if you control a creature with power 4 or greater, exile the top card of your library. You may play that card until you exile another card with this enchantment.
//! Set: CMM #225 — Commander Masters | Scryfall ID: 1f5da1ab-d720-4140-8121-89de760d020c | Oracle ID: 52b3a979-3b93-4441-9237-0c8a754e5523
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static POWER_4: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::PowerAtLeast(4),
]);

card!(
    index = index::FURIOUS_RISE,
    oracle_id = "52b3a979-3b93-4441-9237-0c8a754e5523",
    scryfall_id = "1f5da1ab-d720-4140-8121-89de760d020c",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Furious Rise",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::You
        },
        &[Effect::ExileTopWithPermission {
            who: PlayerRel::You,
            count: Amount::Fixed(1),
            permission: ExilePermission::play(PlayWindow::UntilAnotherExiledWithSource),
        }],
        condition = Some(Condition::ControlCount(&POWER_4, 1))
    ),],
);
