//! Vanish into Memory — {2}{W}{U} — Instant
//! Oracle: Exile target creature. You draw cards equal to that creature's power. At the beginning of your next upkeep, return that card to the battlefield under its owner's control. If you do, discard cards equal to that creature's toughness.
//! Set: AFC #196 — Forgotten Realms Commander | Scryfall ID: 60dd9f6e-c848-4670-8de1-06f328ea7f71 | Oracle ID: d3beb624-f589-4ed5-97a0-11ad61481250
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::VANISH_INTO_MEMORY,
    oracle_id = "d3beb624-f589-4ed5-97a0-11ad61481250",
    scryfall_id = "60dd9f6e-c848-4670-8de1-06f328ea7f71",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Vanish into Memory",
        mana_cost = mana!("{2}{W}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::exile(TargetSpec::Object(&Filter::CREATURE)),
            Effect::DrawCards {
                amount: Amount::TargetPower
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::Upkeep,
                    whose: Some(PlayerRel::You),
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EachExiledThisWay,
                effects: &[Effect::CaptureAffected {
                    first: &[Effect::MoveAndModify {
                        subject: MoveSubject::Target(TargetSpec::EventObject),
                        expected_origin: Some(ZoneRef::Exile),
                        blink: false,
                        owner_control: true,
                        tapped: false,
                        face: None,
                        counters: None,
                        modifiers: &[],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
                    }],
                    then: &[Effect::DiscardAmountForPlayers {
                        who: PlayerRel::You,
                        amount: Amount::GreatestToughnessAmong(&Filter::IsRemembered)
                    }]
                }]
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )],
);
