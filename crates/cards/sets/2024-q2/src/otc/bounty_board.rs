//! Bounty Board — {3} — Artifact
//! Oracle: {T}: Add one mana of any color.
//! Oracle: {1}, {T}: Put a bounty counter on target creature. Activate only as a sorcery.
//! Oracle: Whenever a creature with a bounty counter on it dies, each of its controller's opponents draws a card and gains 2 life.
//! Set: OTC #37 — Outlaws of Thunder Junction Commander | Scryfall ID: 2570aa04-27ac-406c-b1c8-5d84f7daf693 | Oracle ID: e40c66cf-0a4a-4833-98bf-c685d35b9309
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// A creature with a bounty counter on it, as it last was.
static MARKED: Filter = Filter::And(&[Filter::CREATURE, Filter::HasCounter(counters::BOUNTY)]);

/// "Each of its controller's opponents", whoever controls the board.
static HUNTERS: PlayerRel = PlayerRel::OpponentsOf(Whose::ControllerOfEvent);

card!(
    index = index::BOUNTY_BOARD,
    oracle_id = "e40c66cf-0a4a-4833-98bf-c685d35b9309",
    scryfall_id = "2570aa04-27ac-406c-b1c8-5d84f7daf693",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bounty Board",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        mana_ability!(&[Effect::mana_of_any_color()]),
        activated!(
            cost!("{1}", Tap),
            &[Effect::AddCounter {
                kind: counters::BOUNTY,
                amount: Amount::Fixed(1)
            }],
            target = Some(TargetSpec::Object(&Filter::CREATURE)),
            timing = ActivationTiming::SorcerySpeed,
        ),
        triggered!(
            Trigger::Dies(&MARKED),
            &[
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: HUNTERS
                },
                Effect::GainLifeFor {
                    amount: Amount::Fixed(2),
                    who: HUNTERS
                },
            ]
        ),
    ],
);
