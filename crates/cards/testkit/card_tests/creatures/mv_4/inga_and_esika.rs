//! `cards/creatures/mv_4/inga_and_esika.rs`, played.
//!
//! Oracle:
//! - "Creatures you control have vigilance and "{T}: Add one mana of any
//!   color. Spend this mana only to cast a creature spell.""
//! - "Whenever you cast a creature spell, if three or more mana from
//!   creatures was spent to cast it, draw a card."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn inga_and_esika() -> CardIndex {
    card_index("3431ee42-c34a-4972-9488-41b83ba5f943")
}

fn hand(engine: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

/// Taps `creature` for the mana ability Inga and Esika grants it, choosing
/// `color`.
fn tap_for(
    engine: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    creature: ObjectId,
    color: ManaColor,
) {
    let grant = baylee_engine::effects::granted_activated(engine.state(), creature)
        .next()
        .expect("the creature has the granted ability")
        .id;
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority, got {:?}", engine.pending());
    };
    assert!(
        legal.abilities.contains(&(creature, grant)),
        "the granted {{T}} ability is offered"
    );
    engine
        .apply(
            seat,
            PlayerAction::ActivateAbility {
                source: creature,
                ability_index: grant,
            },
        )
        .unwrap();
    if let Pending::ChooseColor { player, .. } = engine.pending().clone() {
        engine
            .apply(player, PlayerAction::ChooseColor(color))
            .unwrap();
    }
}

/// Inga and Esika and three Grizzly Bears on P0's side, `spell` in hand;
/// `from_creatures` Bears tap for red and the harness floats the rest of
/// Hill Giant's {3}{R}.
fn giant_with(revision: u16, from_creatures: usize) -> (Engine<RegistryLookup>, usize) {
    let mut engine = lk::game_at_with(
        revision,
        SEED,
        &[
            inga_and_esika(),
            index::GRIZZLY_BEARS,
            index::GRIZZLY_BEARS,
            index::GRIZZLY_BEARS,
        ],
        &[],
        &[index::HILL_GIANT],
        &[],
        |e| {
            panic!(
                "nothing was expected before the main phase, got {:?}",
                e.pending()
            )
        },
    );
    let bears = all_on_battlefield(&engine, P0, index::GRIZZLY_BEARS);
    for &bear in bears.iter().take(from_creatures) {
        tap_for(&mut engine, P0, bear, ManaColor::Red);
    }
    let rest = u32::try_from(4 - from_creatures).unwrap();
    lk::float(&mut engine, P0, &[(ManaColor::Colorless, rest)]);
    let before = hand(&engine, P0);
    cast_with_floating(&mut engine, P0, index::HILL_GIANT);
    lk::settle(&mut engine);
    assert!(
        on_battlefield(&engine, P0, index::HILL_GIANT).is_some(),
        "the Giant resolved"
    );
    (engine, before)
}

/// Three of the Giant's four mana came from creatures, through the granted
/// ability: P0 draws a card. At revision 0, as training plays, and at the
/// current revision.
#[test]
fn inga_and_esika_draws_when_three_mana_from_creatures_cast_a_creature_spell() {
    for revision in [0, baylee_core::preset::RULES_REVISION] {
        let (engine, before) = giant_with(revision, 3);
        assert_eq!(
            hand(&engine, P0),
            before,
            "revision {revision}: the Giant left the hand and a card was drawn"
        );
    }
}

/// Two from creatures and two from elsewhere: no card.
#[test]
fn inga_and_esika_does_not_draw_for_two_mana_from_creatures() {
    let (engine, before) = giant_with(baylee_core::preset::RULES_REVISION, 2);
    assert_eq!(
        hand(&engine, P0),
        before - 1,
        "only the Giant left the hand"
    );
}

/// "Spend this mana only to cast a creature spell": the granted mana pays
/// for no instant.
#[test]
fn inga_and_esikas_mana_casts_only_creature_spells() {
    let mut engine = lk::game_now(
        SEED,
        &[inga_and_esika(), index::GRIZZLY_BEARS],
        &[],
        &[index::LIGHTNING_BOLT, index::GRIZZLY_BEARS],
        &[],
    );
    let bear = on_battlefield(&engine, P0, index::GRIZZLY_BEARS).unwrap();
    tap_for(&mut engine, P0, bear, ManaColor::Red);
    assert!(
        !lk::castable(&engine, P0, index::LIGHTNING_BOLT),
        "red mana for creature spells only pays for no Bolt"
    );
    lk::float(&mut engine, P0, &[(ManaColor::Green, 1)]);
    assert!(
        lk::castable(&engine, P0, index::GRIZZLY_BEARS),
        "it pays for a creature spell"
    );
}

/// "Creatures you control have vigilance": P0's Bears attack and stay
/// untapped; P1's Bears get nothing, neither vigilance nor the ability.
#[test]
fn inga_and_esika_gives_only_your_creatures_vigilance_and_the_ability() {
    let mut engine = lk::game_now(
        SEED,
        &[inga_and_esika(), index::GRIZZLY_BEARS],
        &[index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let mine = on_battlefield(&engine, P0, index::GRIZZLY_BEARS).unwrap();
    let theirs = on_battlefield(&engine, P1, index::GRIZZLY_BEARS).unwrap();
    let keywords = |e: &Engine<RegistryLookup>, id| {
        e.state()
            .object(id)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::VIGILANCE)
    };
    assert!(keywords(&engine, mine));
    assert!(!keywords(&engine, theirs));
    assert!(
        baylee_engine::effects::granted_activated(engine.state(), theirs)
            .next()
            .is_none(),
        "the opponent's creature has no granted ability"
    );

    lk::attack(&mut engine, &[mine]);
    assert!(
        !lk::tapped(&engine, mine),
        "vigilance: attacking didn't tap it"
    );
}

/// "Whenever you cast": the opponent's creature spell, paid with three
/// Llanowar Elves, draws P0 nothing.
#[test]
fn inga_and_esika_ignores_an_opponents_creature_spell() {
    let mut engine = lk::game_now(
        SEED,
        &[inga_and_esika()],
        &[
            index::LLANOWAR_ELVES,
            index::LLANOWAR_ELVES,
            index::LLANOWAR_ELVES,
        ],
        &[],
        &[index::TRAINED_ARMODON],
    );
    reach_their_main_phase(&mut engine, P1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    let (p0_before, p1_before) = (hand(&engine, P0), hand(&engine, P1));
    for elf in all_on_battlefield(&engine, P1, index::LLANOWAR_ELVES) {
        let Pending::Priority { legal, .. } = engine.pending().clone() else {
            panic!("expected priority");
        };
        let (_, index) = *legal
            .abilities
            .iter()
            .find(|(source, _)| *source == elf)
            .expect("an Elf's own mana ability");
        engine
            .apply(
                P1,
                PlayerAction::ActivateAbility {
                    source: elf,
                    ability_index: index,
                },
            )
            .unwrap();
    }
    cast_with_floating(&mut engine, P1, index::TRAINED_ARMODON);
    lk::settle(&mut engine);
    assert!(on_battlefield(&engine, P1, index::TRAINED_ARMODON).is_some());
    assert_eq!(hand(&engine, P0), p0_before, "P0 draws nothing");
    assert_eq!(hand(&engine, P1), p1_before - 1, "nor does P1");
}

/// The "if" is about how the spell was cast, which no later event changes:
/// the opponent counters the Giant while the trigger waits above it, and P0
/// still draws (CR 603.4).
#[test]
fn inga_and_esika_draws_though_the_creature_spell_is_countered() {
    let mut engine = lk::game_now(
        SEED,
        &[
            inga_and_esika(),
            index::GRIZZLY_BEARS,
            index::GRIZZLY_BEARS,
            index::GRIZZLY_BEARS,
        ],
        &[],
        &[index::HILL_GIANT],
        &[index::COUNTERSPELL],
    );
    for bear in all_on_battlefield(&engine, P0, index::GRIZZLY_BEARS) {
        tap_for(&mut engine, P0, bear, ManaColor::Red);
    }
    lk::float(&mut engine, P0, &[(ManaColor::Colorless, 1)]);
    let before = hand(&engine, P0);
    cast_with_floating(&mut engine, P0, index::HILL_GIANT);
    let giant = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .first()
        .unwrap();
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Stack).len(),
        2,
        "the Giant and Inga and Esika's trigger"
    );
    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P1, index::COUNTERSPELL);
    lk::aim(&mut engine, &[giant], &[]);
    lk::settle(&mut engine);
    assert!(
        in_graveyard(&engine, P0, index::HILL_GIANT).is_some(),
        "countered"
    );
    assert_eq!(
        hand(&engine, P0),
        before,
        "the Giant left the hand, and the trigger drew a card all the same"
    );
}
