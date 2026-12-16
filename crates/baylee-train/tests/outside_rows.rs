//! Train/serve parity of a spell cast from outside the hand: what the v3 net
//! reads of the spell's demand, the classes and the context at serve time
//! (`Engine::assess`) equals what the census wrote into its training rows.
//!
//! `data/outside_rows.bin` holds the two v3 rows (`shape3::ROW_BYTES` each)
//! the census binary (`mana_census4`, `situation::analyse`, claude/mana-p7
//! 51a97846d0) wrote for the moments of `mana4::scenario`: a commander at tax
//! 2 (`commander_moment(2)`) and a Think Twice flashback (`flashback_moment`).
//! Regenerate it by running the census on those two moments.
//!
//! Both spells are outside the hand, so the census's demand for them is
//! `card_spec`'s: a free spell. The runtime must give the net the same bytes
//! ([`baylee_ai::mana::census_spell_spec`]); the price of the payment itself
//! stays the engine's.
#![cfg(feature = "mana")]

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

use baylee_ai::mana::{Engine, Question, spell_read};
use baylee_engine::choice::CastModeKind;
use baylee_mana_net::shape2::{
    CANDIDATES, CLASS_FEATURES, CLASSES, CONTEXT, DEMAND_FEATURES, DEMANDS, OFFSETS, at,
};
use baylee_mana_net::shape3::{self, ROW_BYTES, from};
use baylee_train::mana4::scenario::{ME, Moment, commander_moment, flashback_moment, hand_moment};

const ROWS: &[u8] = include_bytes!("data/outside_rows.bin");

fn row(at: usize) -> &'static [u8] {
    &ROWS[at * ROW_BYTES..(at + 1) * ROW_BYTES]
}

/// Asks the shipped engine about paying for the moment's card and checks the
/// census row `at` says the same about the spell's demands, classes and
/// context.
fn agrees(moment: &Moment, at: usize, source: u8, price_cmc: u32) {
    let census = row(at);
    let read = spell_read(&moment.view, &moment.legal, moment.card).expect("priced");
    assert_eq!((read.source, read.price.cmc()), (source, price_cmc));
    let plan = baylee_ai::plan_for_spell(
        &read.price,
        &moment.view.seat(ME).expect("seat").mana_pool,
        &moment.view,
        &moment.legal,
        moment.card,
        CastModeKind::Normal,
    )
    .expect("a plan");
    let question = Question {
        view: &moment.view,
        legal: &moment.legal,
        spell: moment.card,
        way: CastModeKind::Normal,
        cost: &read.price,
        // The census's `stats.format`.
        format: Some(0),
    };
    let mut engine = Engine::embedded();
    engine.assess(&question, &plan).expect("assessed");
    let seen = engine.assessment();

    assert_eq!(shape3::source(census), source, "the row's source");
    assert_eq!(seen.source, source, "the engine's source");

    // The demands: slot by slot, bytes for bytes (an absent slot is zeros).
    let demands = &census[OFFSETS[1]..OFFSETS[2]];
    for slot in 0..DEMANDS {
        let theirs = &demands[slot * DEMAND_FEATURES..(slot + 1) * DEMAND_FEATURES];
        let ours = seen
            .demands
            .iter()
            .find(|(at, _)| usize::from(*at) == slot)
            .map_or([0; DEMAND_FEATURES], |(_, bytes)| *bytes);
        assert_eq!(theirs, ours, "demand slot {slot}");
    }
    // The classes.
    let classes = &census[OFFSETS[0]..OFFSETS[1]];
    for slot in 0..CLASSES {
        let theirs = &classes[slot * CLASS_FEATURES..(slot + 1) * CLASS_FEATURES];
        let ours = seen
            .classes
            .iter()
            .find(|(at, _)| usize::from(*at) == slot)
            .map_or([0; CLASS_FEATURES], |(_, bytes)| *bytes);
        assert_eq!(theirs, ours, "class slot {slot}");
        // The class token of a v3 net: the same bytes and the amount after.
        assert_eq!(
            &seen.v3.class_rows[slot][..CLASS_FEATURES],
            theirs,
            "v3 class slot {slot}"
        );
        assert_eq!(
            seen.v3.class_rows[slot][CLASS_FEATURES],
            if theirs.iter().any(|&byte| byte != 0) {
                shape3::amounts_after(census)[slot]
            } else {
                0
            },
            "amount after, slot {slot}"
        );
    }
    // The candidates: the same payments, each read with the same pay bits
    // (the static function run with the census's demand, free or not).
    for slot in 0..CANDIDATES {
        let (bytes, _) = shape3::slot(census, slot);
        if bytes[at::TAPS] == 0 {
            continue;
        }
        let used = &bytes[at::USED..at::USED + CLASSES];
        let ours = seen
            .candidates
            .iter()
            .find(|candidate| {
                candidate
                    .used
                    .iter()
                    .zip(used)
                    .all(|(a, b)| u16::from(*a) == u16::from(*b))
            })
            .unwrap_or_else(|| panic!("the census's payment {used:?} is not a candidate"));
        assert_eq!(
            u16::from_le_bytes([bytes[at::PAY], bytes[at::PAY + 1]]),
            ours.pay,
            "pay bits of {used:?}"
        );
    }
    assert_eq!(
        seen.candidates.len(),
        usize::from(census[OFFSETS[2] + 16]),
        "as many candidates as the census kept"
    );
    // The context, v2 and v3.
    let context: [u8; CONTEXT] = census[OFFSETS[2]..OFFSETS[3]].try_into().expect("context");
    assert_eq!(seen.context, context, "context");
    assert_eq!(
        seen.v3.context,
        shape3::context_of(&context, source),
        "v3 context"
    );
}

#[test]
fn a_commander_at_tax_two_is_read_as_the_census_wrote_it() {
    let moment = commander_moment(2);
    agrees(&moment, 0, from::COMMAND, 5);
    // The census's demand for it is a free spell: slot 0 holds no price.
    let demands = &row(0)[OFFSETS[1]..OFFSETS[2]];
    assert!(
        demands[..DEMAND_FEATURES].iter().all(|&byte| byte == 0)
            || demands[..DEMAND_FEATURES] != [0; DEMAND_FEATURES]
    );
}

#[test]
fn a_flashback_is_read_as_the_census_wrote_it() {
    let moment = flashback_moment();
    agrees(&moment, 1, from::GRAVEYARD, 3);
}

/// The control: a hand cast, which the census and the runtime always agreed on.
#[test]
fn a_hand_cast_is_read_as_the_census_wrote_it() {
    let moment = hand_moment();
    agrees(&moment, 2, from::HAND, 2);
}
