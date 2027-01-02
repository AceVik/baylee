//! `cards/enchantments/mv_2/glorious_purpose.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters::PLAN;
use baylee_core::generated::index;
use kit::{P0, P1};

fn glorious_purpose() -> CardIndex {
    card_index("182baad0-ec6e-4e93-9dfc-7c80b37005de")
}

/// Discards that many Forests to the conniving being asked about, so that the
/// conniving itself adds no counter.
fn discard(e: &mut Engine<RegistryLookup>) {
    let Pending::ChooseCards {
        player,
        options,
        min,
        prompt: ChoicePrompt::Discard,
        ..
    } = e.pending().clone()
    else {
        panic!("a discard was expected, got {:?}", e.pending());
    };
    let lands: Vec<ObjectId> = options
        .into_iter()
        .filter(|id| {
            let card = e.state().object(*id).and_then(|o| o.card);
            card.is_some_and(|c| c.index == forest())
        })
        .take(usize::from(min))
        .collect();
    e.apply(player, PlayerAction::ChooseObjects { objects: lands })
        .expect("Forests enough to discard");
}

fn discards(e: &Engine<RegistryLookup>) -> bool {
    matches!(
        e.pending(),
        Pending::ChooseCards {
            prompt: ChoicePrompt::Discard,
            ..
        }
    )
}

/// On to the next question that is no discard to a conniving, or to an empty
/// stack.
fn on(e: &mut Engine<RegistryLookup>) {
    loop {
        kit::go_on(e);
        if !discards(e) {
            return;
        }
        discard(e);
    }
}

/// On until the plan has this many counters, with what put them there
/// resolved and no more.
fn on_to(e: &mut Engine<RegistryLookup>, plan: ObjectId, counters: u16) {
    for _ in 0..20 {
        if plans(e, plan) == counters {
            return;
        }
        if discards(e) {
            discard(e);
        } else {
            kit::pass_once(e);
        }
    }
    panic!("never reached: {:?}", e.pending());
}

/// `seat`'s Hypnotic Grifter connives, announced only.
fn start_conniving(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    kit::float(e, seat, &[(ManaColor::Colorless, 3)]);
    activate(e, seat, index::HYPNOTIC_GRIFTER, 0);
}

fn plans(e: &Engine<RegistryLookup>, plan: ObjectId) -> u16 {
    e.state().object(plan).unwrap().counters.get(PLAN)
}

fn free_casts(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let Pending::ChooseCards {
        player: P0,
        options,
        min: 0,
        prompt: ChoicePrompt::PlayFromExile,
        ..
    } = e.pending().clone()
    else {
        panic!("an optional free cast was expected, got {:?}", e.pending());
    };
    options
}

/// A plan on `before` counters beside a Hypnotic Grifter and `others`; the
/// library holds `exiled` in this order under a Forest for the conniving.
fn plotted(
    before: u16,
    others: &[CardIndex],
    exiled: &[CardIndex],
    theirs: &[CardIndex],
) -> (Engine<RegistryLookup>, ObjectId, Vec<ObjectId>) {
    let mut board = vec![glorious_purpose(), index::HYPNOTIC_GRIFTER];
    board.extend(others);
    let mut hand = exiled.to_vec();
    hand.extend([forest(), index::CLOUDSHIFT]);
    let mut e = kit::game_now(SEED, &board, &[index::HYPNOTIC_GRIFTER], &hand, theirs);
    let mut cards: Vec<ObjectId> = exiled
        .iter()
        .rev()
        .map(|card| kit::put_on_top(&mut e, P0, *card))
        .collect();
    cards.reverse();
    kit::put_on_top(&mut e, P0, forest());
    let plan = kit::obj(&e, P0, glorious_purpose());
    kit::set_counters(&mut e, plan, PLAN, before);
    (e, plan, cards)
}

/// One counter on the creature that connived and one on the enchantment; an
/// opponent's conniving is none of its business.
#[test]
fn your_creatures_conniving_adds_both_counters() {
    let (mut e, plan, _) = plotted(0, &[index::GRIZZLY_BEARS], &[], &[]);
    let grifter = kit::obj(&e, P0, index::HYPNOTIC_GRIFTER);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    start_conniving(&mut e, P0);
    on(&mut e);
    assert_eq!(plans(&e, plan), 1);
    assert_eq!(counters_on(&e, grifter, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 0);
    kit::pass_once(&mut e);
    start_conniving(&mut e, P1);
    on(&mut e);
    let theirs = kit::obj(&e, P1, index::HYPNOTIC_GRIFTER);
    assert_eq!(counters_on(&e, theirs, CounterKind::P1P1), 0);
    assert_eq!(plans(&e, plan), 1);
}

/// "Connives X" is one conniving, whatever X is (CR 701.50e).
#[test]
fn conniving_two_is_one_event() {
    let (mut e, plan, _) = plotted(0, &[index::RAFFINE_SCHEMING_SEER], &[], &[]);
    let raffine = kit::obj(&e, P0, index::RAFFINE_SCHEMING_SEER);
    let grifter = kit::obj(&e, P0, index::HYPNOTIC_GRIFTER);
    assert!(kit::attackers_offered(&mut e).contains(&raffine));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (raffine, Defender::Player(P1)),
                (grifter, Defender::Player(P1)),
            ],
        },
    )
    .unwrap();
    kit::aim(&mut e, &[grifter], &[]);
    kit::go_on(&mut e);
    assert!(
        matches!(e.pending(), Pending::ChooseCards { min: 2, .. }),
        "two cards are discarded, got {:?}",
        e.pending()
    );
    on(&mut e);
    assert_eq!(plans(&e, plan), 1);
    assert_eq!(counters_on(&e, grifter, CounterKind::P1P1), 1);
}

/// A creature that left first still connives (CR 701.50c): the plan moves on
/// without it.
#[test]
fn a_creature_that_left_still_connived() {
    let (mut e, plan, _) = plotted(0, &[], &[], &[index::MURDER]);
    let grifter = kit::obj(&e, P0, index::HYPNOTIC_GRIFTER);
    start_conniving(&mut e, P0);
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P1, index::MURDER);
    kit::aim(&mut e, &[grifter], &[]);
    on(&mut e);
    assert_eq!(kit::zone_of(&e, grifter), Zone::Graveyard);
    assert_eq!(plans(&e, plan), 1);
}

/// The counter is for that creature, not for the one the same card becomes
/// (CR 400.7).
#[test]
fn a_creature_that_came_back_is_another_one() {
    let (mut e, plan, _) = plotted(0, &[], &[], &[]);
    let grifter = kit::obj(&e, P0, index::HYPNOTIC_GRIFTER);
    start_conniving(&mut e, P0);
    kit::go_on(&mut e);
    discard(&mut e);
    assert!(!stack_is_empty(&e), "the plan's trigger waits");
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, P0, index::CLOUDSHIFT);
    kit::aim(&mut e, &[grifter], &[]);
    on(&mut e);
    let back = kit::obj(&e, P0, index::HYPNOTIC_GRIFTER);
    assert_eq!(counters_on(&e, back, CounterKind::P1P1), 0);
    assert_eq!(plans(&e, plan), 1);
}

/// The sixth counter: the plan is sacrificed, four cards are exiled and cast
/// one after the other for nothing, as many as you like, and what is left,
/// the land among it, goes to the hand.
#[test]
fn the_sixth_counter_plays_the_top_four() {
    let (mut e, plan, cards) = plotted(
        5,
        &[],
        &[
            index::LIGHTNING_BOLT,
            index::GRIZZLY_BEARS,
            index::COUNTERSPELL,
            forest(),
        ],
        &[],
    );
    let [bolt, bears, counter, land] = cards[..] else {
        unreachable!()
    };
    let before = kit::cards_in_hand(&e, P0);
    start_conniving(&mut e, P0);
    on(&mut e);
    assert_eq!(kit::zone_of(&e, plan), Zone::Graveyard);
    for card in &cards {
        assert_eq!(kit::zone_of(&e, *card), Zone::Exile);
    }
    let offer = free_casts(&e);
    assert!(offer.contains(&bolt) && offer.contains(&bears));
    assert!(!offer.contains(&land), "a land is played, never cast");
    assert!(!offer.contains(&counter), "no spell to counter yet");
    kit::choose(&mut e, &[bolt]);
    kit::aim(&mut e, &[], &[P1]);
    let offer = free_casts(&e);
    assert!(offer.contains(&bears) && offer.contains(&counter));
    kit::choose(&mut e, &[bears]);
    kit::choose(&mut e, &[]);
    assert_eq!(kit::zone_of(&e, counter), Zone::Hand);
    assert_eq!(kit::zone_of(&e, land), Zone::Hand);
    assert_eq!(kit::life(&e, P1), 20, "both wait on the stack");
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(kit::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(kit::cards_in_hand(&e, P0), before + 2);
    assert_eq!(kit::pool_total(&e, P0), 0);
}

/// Every one may stay uncast: then all four are in the hand.
#[test]
fn none_has_to_be_cast() {
    let (mut e, _, cards) = plotted(5, &[], &[index::SHOCK, index::GRIZZLY_BEARS], &[]);
    let before = kit::cards_in_hand(&e, P0);
    start_conniving(&mut e, P0);
    on(&mut e);
    kit::choose(&mut e, &[]);
    assert!(cards.iter().all(|c| kit::zone_of(&e, *c) == Zone::Hand));
    assert_eq!(kit::cards_in_hand(&e, P0), before + 4);
    assert!(stack_is_empty(&e));
}

/// The sixth counter is put on it when fewer than six become six or more
/// (CR 122.7), so two at once may carry it past six, and counters after that
/// are no sixth.
#[test]
fn a_doubled_counter_passes_six_once() {
    for (before, after) in [(3, 5), (4, 6), (5, 7), (6, 8)] {
        let (mut e, plan, _) = plotted(before, &[index::DOUBLING_SEASON], &[index::SHOCK], &[]);
        start_conniving(&mut e, P0);
        on_to(&mut e, plan, after);
        on(&mut e);
        let sixth = before < 6 && after >= 6;
        assert_eq!(
            kit::zone_of(&e, plan) == Zone::Graveyard,
            sixth,
            "from {before}"
        );
        if sixth {
            assert_eq!(free_casts(&e).len(), 1);
            kit::choose(&mut e, &[]);
        }
        assert!(stack_is_empty(&e), "from {before}: once and no more");
    }
}

/// "If you do": with the plan gone, or an opponent's by then, nothing is
/// sacrificed and nothing exiled.
#[test]
fn without_the_sacrifice_there_is_no_finale() {
    for (answer, mana) in [
        (index::DISENCHANT, ManaColor::White),
        (index::WORD_OF_SEIZING, ManaColor::Red),
    ] {
        let (mut e, plan, cards) = plotted(5, &[], &[index::SHOCK], &[answer]);
        start_conniving(&mut e, P0);
        on_to(&mut e, plan, 6);
        kit::pass_once(&mut e);
        kit::float(&mut e, P1, &[(mana, 5)]);
        cast_with_floating(&mut e, P1, answer);
        kit::aim(&mut e, &[plan], &[]);
        on(&mut e);
        assert!(stack_is_empty(&e), "{:?}", e.pending());
        assert_eq!(kit::zone_of(&e, cards[0]), Zone::Library);
        assert!(
            e.state().zones.list(ZoneLocation::Exile(P0)).is_empty(),
            "no card is exiled"
        );
    }
}
