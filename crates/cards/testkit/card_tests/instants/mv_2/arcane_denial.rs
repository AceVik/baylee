//! `cards/instants/mv_2/arcane_denial.rs`, played.
//!
//! Oracle:
//! - "Counter target spell. Its controller may draw up to two cards at the
//!   beginning of the next turn's upkeep."
//! - "You draw a card at the beginning of the next turn's upkeep."
//!
//! Ruling (2007-09-16): the countered spell's controller chooses how many
//! cards, 0, 1 or 2, as the ability resolves, before drawing any.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::turn::Step;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn arcane_denial() -> CardIndex {
    card_index("ab1cc360-b9de-48d9-9983-4dfe4a7d2a37")
}

fn hand(engine: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

/// P0 casts `spell` off floating mana; P1 answers with Arcane Denial on it,
/// and both let the stack empty. Returns the spell's object.
fn deny(engine: &mut Engine<RegistryLookup>, spell: CardIndex, mana: &[(ManaColor, u32)]) {
    lk::float(engine, P0, mana);
    cast_with_floating(engine, P0, spell);
    let target = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .first()
        .expect("P0's spell is on the stack");
    lk::pass_once(engine);
    lk::float(
        engine,
        P1,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    cast_with_floating(engine, P1, arcane_denial());
    lk::aim(engine, &[target], &[]);
    lk::settle(engine);
}

/// Walks to P1's next upkeep and lets both delayed triggers resolve,
/// answering the number with `draw`; returns who was asked, and the most
/// they were offered.
fn upkeep(engine: &mut Engine<RegistryLookup>, draw: u32) -> Vec<(PlayerId, u32, u32)> {
    upkeep_of(engine, P1, draw)
}

/// [`upkeep`] at `seat`'s next upkeep.
fn upkeep_of(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    draw: u32,
) -> Vec<(PlayerId, u32, u32)> {
    lk::to_step(engine, seat, Step::Upkeep);
    let mut asked = Vec::new();
    for _ in 0..40 {
        if stack_is_empty(engine) && matches!(engine.pending(), Pending::Priority { .. }) {
            break;
        }
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseNumber {
                player, min, max, ..
            } => {
                asked.push((player, min, max));
                engine
                    .apply(player, PlayerAction::ChooseNumber(draw))
                    .unwrap();
            }
            other => panic!("unexpected question {other:?}"),
        }
    }
    assert_eq!(engine.state().turn.step, Step::Upkeep, "still the upkeep");
    asked
}

/// The spell is countered; at the next turn's upkeep (P1's), the Bears'
/// controller is asked for 0 to 2 and draws two, and Arcane Denial's
/// controller draws one. Nothing is drawn before that upkeep.
#[test]
fn arcane_denial_counters_and_both_players_draw_at_the_next_turns_upkeep() {
    let mut engine = lk::game_now(SEED, &[], &[], &[index::GRIZZLY_BEARS], &[arcane_denial()]);
    deny(&mut engine, index::GRIZZLY_BEARS, &[(ManaColor::Green, 2)]);
    assert!(in_graveyard(&engine, P0, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_none());

    let (p0_before, p1_before) = (hand(&engine, P0), hand(&engine, P1));
    lk::through_combat(&mut engine);
    assert_eq!(
        (hand(&engine, P0), hand(&engine, P1)),
        (p0_before, p1_before),
        "nothing is drawn in the turn Arcane Denial resolved"
    );

    let asked = upkeep(&mut engine, 2);
    assert_eq!(
        asked,
        vec![(P0, 0, 2)],
        "the countered spell's controller, not the active player nor Arcane \
         Denial's, chooses 0 to 2"
    );
    assert_eq!(
        hand(&engine, P0),
        p0_before + 2,
        "the Bears' controller drew two"
    );
    assert_eq!(
        hand(&engine, P1),
        p1_before + 1,
        "Arcane Denial's controller drew one"
    );
}

/// "May draw up to two": zero is an answer, and the other draw still happens.
#[test]
fn arcane_denial_lets_the_countered_spells_controller_draw_nothing() {
    let mut engine = lk::game_now(SEED, &[], &[], &[index::GRIZZLY_BEARS], &[arcane_denial()]);
    deny(&mut engine, index::GRIZZLY_BEARS, &[(ManaColor::Green, 2)]);
    let (p0_before, p1_before) = (hand(&engine, P0), hand(&engine, P1));

    let asked = upkeep(&mut engine, 0);
    assert_eq!(asked, vec![(P0, 0, 2)]);
    assert_eq!(
        hand(&engine, P0),
        p0_before,
        "zero cards chosen, none drawn"
    );
    assert_eq!(hand(&engine, P1), p1_before + 1);
}

/// A spell that can't be countered stays on the stack and resolves, but
/// Arcane Denial still resolved: both draws come all the same.
#[test]
fn arcane_denial_on_an_uncounterable_spell_still_gives_both_draws() {
    let mut engine = lk::game_now(
        SEED,
        &[],
        &[],
        &[index::THRUN_THE_LAST_TROLL],
        &[arcane_denial()],
    );
    deny(
        &mut engine,
        index::THRUN_THE_LAST_TROLL,
        &[(ManaColor::Green, 4)],
    );
    assert!(
        on_battlefield(&engine, P0, index::THRUN_THE_LAST_TROLL).is_some(),
        "Thrun can't be countered and resolves"
    );
    let (p0_before, p1_before) = (hand(&engine, P0), hand(&engine, P1));

    let asked = upkeep(&mut engine, 1);
    assert_eq!(asked, vec![(P0, 0, 2)]);
    assert_eq!(hand(&engine, P0), p0_before + 1);
    assert_eq!(hand(&engine, P1), p1_before + 1);
}

/// The two delayed triggers fire once: at the upkeep after the next
/// (P0's own) nobody is asked and nobody draws but in the draw step.
#[test]
fn arcane_denials_draws_come_once() {
    let mut engine = lk::game_now(SEED, &[], &[], &[index::GRIZZLY_BEARS], &[arcane_denial()]);
    deny(&mut engine, index::GRIZZLY_BEARS, &[(ManaColor::Green, 2)]);
    assert_eq!(upkeep(&mut engine, 2), vec![(P0, 0, 2)]);
    lk::through_combat(&mut engine);
    let (p0_before, p1_before) = (hand(&engine, P0), hand(&engine, P1));
    assert!(
        upkeep_of(&mut engine, P0, 2).is_empty(),
        "nothing triggers at the upkeep after"
    );
    assert_eq!(
        (hand(&engine, P0), hand(&engine, P1)),
        (p0_before, p1_before)
    );
}

/// A target gone before Arcane Denial resolves leaves it no legal target:
/// it does nothing at all (CR 608.2b), so neither draw comes. P0 counters
/// its own Lightning Bolt in response.
#[test]
fn arcane_denial_whose_target_is_gone_draws_nobody_anything() {
    let mut engine = lk::game_now(
        SEED,
        &[],
        &[],
        &[index::LIGHTNING_BOLT, index::COUNTERSPELL],
        &[arcane_denial()],
    );
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P0, index::LIGHTNING_BOLT);
    lk::aim(&mut engine, &[], &[P1]);
    let bolt = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .first()
        .unwrap();
    lk::pass_once(&mut engine);
    lk::float(
        &mut engine,
        P1,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    cast_with_floating(&mut engine, P1, arcane_denial());
    lk::aim(&mut engine, &[bolt], &[]);
    lk::pass_once(&mut engine);
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P0, index::COUNTERSPELL);
    lk::aim(&mut engine, &[bolt], &[]);
    let life = lk::life(&engine, P1);
    lk::settle(&mut engine);
    assert_eq!(lk::life(&engine, P1), life, "the Bolt was countered");
    assert!(in_graveyard(&engine, P1, arcane_denial()).is_some());

    let (p0_before, p1_before) = (hand(&engine, P0), hand(&engine, P1));
    assert!(upkeep(&mut engine, 2).is_empty(), "nobody is asked");
    assert_eq!(
        (hand(&engine, P0), hand(&engine, P1)),
        (p0_before, p1_before),
        "nobody draws"
    );
}

/// Cast in an upkeep, its draws wait for the next turn's upkeep, not this
/// one's: P1's Lightning Bolt in P1's upkeep, countered by P0; P1 chooses
/// and P0 draws at P0's upkeep.
#[test]
fn arcane_denial_cast_in_an_upkeep_waits_for_the_next_turns() {
    let mut engine = lk::game_now(SEED, &[], &[], &[arcane_denial()], &[index::LIGHTNING_BOLT]);
    lk::to_step(&mut engine, P1, Step::Upkeep);
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::LIGHTNING_BOLT);
    lk::aim(&mut engine, &[], &[P0]);
    let bolt = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .first()
        .unwrap();
    lk::pass_once(&mut engine);
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    cast_with_floating(&mut engine, P0, arcane_denial());
    lk::aim(&mut engine, &[bolt], &[]);
    lk::settle(&mut engine);
    assert_eq!(engine.state().turn.step, Step::Upkeep, "still P1's upkeep");
    assert_eq!(engine.state().turn.active, P1);

    lk::through_combat(&mut engine);
    let (p0_before, p1_before) = (hand(&engine, P0), hand(&engine, P1));
    let asked = upkeep_of(&mut engine, P0, 2);
    assert_eq!(
        asked,
        vec![(P1, 0, 2)],
        "the Bolt's controller, at P0's upkeep"
    );
    assert_eq!(hand(&engine, P1), p1_before + 2);
    assert_eq!(hand(&engine, P0), p0_before + 1);
}

/// A countered copy ceases to exist (CR 707.10a), yet "its controller" is
/// still the player who controlled it: P0 copies its own Lightning Bolt with
/// Twincast, P1 counters the copy, and P0 chooses at the next upkeep.
#[test]
fn arcane_denial_on_a_copy_asks_the_copys_controller() {
    let mut engine = lk::game_now(
        SEED,
        &[],
        &[],
        &[index::LIGHTNING_BOLT, index::TWINCAST],
        &[arcane_denial()],
    );
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P0, index::LIGHTNING_BOLT);
    lk::aim(&mut engine, &[], &[P1]);
    let bolt = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .first()
        .unwrap();
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P0, index::TWINCAST);
    lk::aim(&mut engine, &[bolt], &[]);
    // Twincast resolves and makes the copy; it keeps its target (CR 707.10c).
    lk::pass_once(&mut engine);
    lk::pass_once(&mut engine);
    for _ in 0..6 {
        match engine.pending().clone() {
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            Pending::ChooseTargets { player, .. } => {
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseTargets {
                            objects: vec![],
                            players: vec![],
                        },
                    )
                    .unwrap();
            }
            Pending::Priority { .. } => break,
            other => panic!("unexpected question {other:?}"),
        }
    }
    let stack = engine.state().zones.list(ZoneLocation::Stack).clone();
    assert_eq!(stack.len(), 2, "the Bolt and its copy");
    let copy = *stack.last().unwrap();
    assert_ne!(copy, bolt);
    while !matches!(engine.pending(), Pending::Priority { player, .. } if *player == P1) {
        lk::pass_once(&mut engine);
    }
    lk::float(
        &mut engine,
        P1,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    cast_with_floating(&mut engine, P1, arcane_denial());
    lk::aim(&mut engine, &[copy], &[]);
    lk::settle(&mut engine);
    assert!(
        engine
            .state()
            .object(copy)
            .is_none_or(|o| o.zone != Zone::Stack)
    );

    let (p0_before, p1_before) = (hand(&engine, P0), hand(&engine, P1));
    assert_eq!(upkeep(&mut engine, 2), vec![(P0, 0, 2)]);
    assert_eq!(hand(&engine, P0), p0_before + 2);
    assert_eq!(hand(&engine, P1), p1_before + 1);
}

/// `COMPAT(rules_revision 3)`: below it the card is the stub that revision
/// encoded for training (`crates/cards/src/legacy`), with no ability.
#[test]
fn below_revision_3_arcane_denial_is_its_stub() {
    let old = baylee_cards::by_index_at(index::ARCANE_DENIAL, 2).expect("a pool card");
    assert!(old.abilities.is_empty());
    let now = baylee_cards::by_index_at(index::ARCANE_DENIAL, baylee_core::preset::RULES_REVISION)
        .expect("a pool card");
    assert!(!now.abilities.is_empty());
    assert_eq!(arcane_denial(), index::ARCANE_DENIAL);
}
