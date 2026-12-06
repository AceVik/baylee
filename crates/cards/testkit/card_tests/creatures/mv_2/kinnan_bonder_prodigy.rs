//! `cards/creatures/mv_2/kinnan_bonder_prodigy.rs`, played (reports 01a23c32
//! and 01a23ce5).
//!
//! Kinnan, Bonder Prodigy: "Whenever you tap a nonland permanent for mana,
//! add one mana of any type that permanent produced."

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn kinnan_bonder_prodigy() -> CardIndex {
    card_index("8d11aa49-d4cd-48b1-aa0f-8548fa733416")
}

fn dryad_arbor() -> CardIndex {
    card_index("e996cd67-739c-40f4-b276-0042acf26c71")
}

fn bloom_tender() -> CardIndex {
    card_index("0c23fefe-9891-4dd8-9bb1-eebdb3274e31")
}

/// Dryad Arbor is a land creature: Kinnan only reads *nonland* permanents, so
/// tapping it adds one {G} and nothing more.
#[test]
fn kinnan_does_not_trigger_on_dryad_arbor() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[kinnan_bonder_prodigy(), dryad_arbor()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    let arbor = on_battlefield(&engine, p0, dryad_arbor()).expect("Dryad Arbor");

    tap_mana_where(&mut engine, p0, |id| id == arbor);
    assert!(stack_is_empty(&engine), "Kinnan did not trigger");
    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(pool.available(ManaColor::Green), 1, "exactly one {{G}}");
    assert_eq!(pool.total(), 1, "and nothing else");
}

/// Elvish Mystic is a nonland permanent: {G} from it, {G} more from Kinnan.
#[test]
fn kinnan_doubles_elvish_mystic() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[kinnan_bonder_prodigy(), elvish_mystic()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    let mystic = on_battlefield(&engine, p0, elvish_mystic()).expect("Elvish Mystic");

    tap_mana_where(&mut engine, p0, |id| id == mystic);
    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(pool.available(ManaColor::Green), 2, "{{G}}{{G}}");
    assert_eq!(pool.total(), 2);
}

/// Bloom Tender beside Kinnan (green and blue) makes {G} and {U} and asks for
/// no colour; Kinnan then asks one question, which of those two types to add
/// again, and the pool ends with exactly three mana.
#[test]
fn kinnan_with_bloom_tender_asks_one_colour_and_adds_one_mana() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[kinnan_bonder_prodigy(), bloom_tender()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    let tender = on_battlefield(&engine, p0, bloom_tender()).expect("Bloom Tender");

    activate(&mut engine, p0, bloom_tender(), 0);
    assert!(is_tapped(&engine, tender), "Bloom Tender tapped for mana");

    let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
        panic!("expected one ChooseColor, got {:?}", engine.pending());
    };
    let mut sorted = options.clone();
    sorted.sort_by_key(|c| *c as u8);
    let mut want = vec![ManaColor::Blue, ManaColor::Green];
    want.sort_by_key(|c| *c as u8);
    assert_eq!(sorted, want, "the choice is between {{U}} and {{G}}");

    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Green))
        .expect("Green is on the menu");
    assert!(
        matches!(engine.pending(), Pending::Priority { .. }),
        "no second question: {:?}",
        engine.pending()
    );
    assert!(stack_is_empty(&engine));
    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(
        pool.total(),
        3,
        "{{G}}{{U}} from Bloom Tender plus one more"
    );
    assert_eq!(pool.available(ManaColor::Green), 2);
    assert_eq!(pool.available(ManaColor::Blue), 1);
}
