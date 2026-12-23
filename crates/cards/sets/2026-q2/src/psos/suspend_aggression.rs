//! Suspend Aggression — {1}{R}{W} — Instant
//! Oracle: Exile target nonland permanent and the top card of your library. For each of those cards, its owner may play it until the end of their next turn.
//! Set: SOS #236 — Secrets of Strixhaven | Scryfall ID: 135c0696-d86d-4e48-988c-5c218de451fc | Oracle ID: 883267f0-be7e-43c3-b7f8-82981f6d8c23
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SUSPEND_AGGRESSION,
    oracle_id = "883267f0-be7e-43c3-b7f8-82981f6d8c23",
    scryfall_id = "135c0696-d86d-4e48-988c-5c218de451fc",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Suspend Aggression",
        mana_cost = mana!("{1}{R}{W}"),
        types = TypeSet::INSTANT
    )],
    abilities = &[spell!(
        &[
            Effect::ExileWithPermission {
                target: TargetSpec::Object(&Filter::NONLAND),
                until: None,
                permission: ExilePermission::play(PlayWindow::ThroughYourNextTurn)
                    .for_player(PlayerRel::OwnerOfTarget)
            },
            Effect::ExileTopWithPermission {
                who: PlayerRel::You,
                count: Amount::Fixed(1),
                permission: ExilePermission::play(PlayWindow::ThroughYourNextTurn)
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::NONLAND)))
    )],
);
