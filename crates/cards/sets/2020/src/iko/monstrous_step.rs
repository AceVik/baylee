//! Monstrous Step — {4}{G} — Sorcery
//! Oracle: Target creature gets +7/+7 until end of turn. Up to one other target creature blocks it this turn if able.
//! Oracle: Cycling {2} ({2}, Discard this card: Draw a card.)
//! Set: IKO #166 — Ikoria: Lair of Behemoths | Scryfall ID: 893f300b-a823-4156-90f2-0636e9f499b0 | Oracle ID: af045109-ed00-469f-814b-c759c0c5357c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

// The blocker is the first group and the creature it blocks the second: the
// order `MustBlockIfAble` reads them in. The text chooses both at once.
static ANOTHER_TARGET_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::Reference)]);

card!(
    index = index::MONSTROUS_STEP,
    oracle_id = "af045109-ed00-469f-814b-c759c0c5357c",
    scryfall_id = "893f300b-a823-4156-90f2-0636e9f499b0",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Monstrous Step",
        mana_cost = mana!("{4}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[
        spell!(
            &[
                Effect::PumpTargetSlot {
                    slot: TargetSlot::Second,
                    power: Amount::Fixed(7),
                    toughness: Amount::Fixed(7),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::MustBlockIfAble {
                    blocker: TargetSpec::Object(&Filter::CREATURE),
                    attacker: TargetSpec::Object(&Filter::CREATURE),
                    this_combat_only: false
                },
            ],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE))),
            second_targets = Some(TargetReq::one(TargetSpec::Object(&ANOTHER_TARGET_CREATURE)))
        ),
        activated!(
            cost!("{2}", DiscardSelf),
            &[Effect::draw(1)],
            zone = ActivationZone::Hand
        ),
    ],
);
