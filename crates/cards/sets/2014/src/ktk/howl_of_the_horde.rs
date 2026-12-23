//! Howl of the Horde — {2}{R} — Sorcery
//! Oracle: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
//! Oracle: Raid — If you attacked this turn, when you next cast an instant or sorcery spell this turn, copy that spell an additional time. You may choose new targets for the copy.
//! Set: KTK #112 — Khans of Tarkir | Scryfall ID: 5db4baf3-f0dc-4b27-8323-a76764332590 | Oracle ID: 76d9c310-9d06-43e8-87a9-fb03318a6cb8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static YOUR_INSTANT_OR_SORCERY: Filter =
    Filter::And(&[Filter::INSTANT_OR_SORCERY, Filter::ControlledByYou]);

/// "When you next cast an instant or sorcery spell this turn, copy that spell."
static COPY_THE_NEXT: Effect = Effect::RegisterDelayedTrigger {
    when: DelayedTriggerWhen::OnTrigger {
        trigger: &Trigger::SpellCast(&YOUR_INSTANT_OR_SORCERY),
        watch: TriggerRemember::None,
        duration: DelayedDuration::OneShotThisTurn,
    },
    condition: None,
    targets: None,
    remember: TriggerRemember::None,
    effects: &[Effect::CopyEventSpellOrAbility],
};

card!(
    index = index::HOWL_OF_THE_HORDE,
    oracle_id = "76d9c310-9d06-43e8-87a9-fb03318a6cb8",
    scryfall_id = "5db4baf3-f0dc-4b27-8323-a76764332590",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Howl of the Horde",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        COPY_THE_NEXT,
        Effect::IfCondition {
            condition: Condition::AttackedWithAtLeast(1),
            then: &[COPY_THE_NEXT],
            otherwise: &[]
        }
    ]),],
);
