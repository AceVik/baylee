//! `cards/instants/mv_4/summary_dismissal.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn summary_dismissal() -> CardIndex {
    card_index("f69d65e0-4d8a-4e27-b4dd-dd8c50acb8eb")
}

const BLUE: &[(ManaColor, u32)] = &[(ManaColor::Blue, 4)];

/// Casts `card` at player `at` and leaves it on the stack.
fn bolt(e: &mut Engine<RegistryLookup>, seat: PlayerId, at: PlayerId) -> ObjectId {
    let card = in_hand(e, seat, index::LIGHTNING_BOLT).unwrap();
    kit::float(e, seat, &[(ManaColor::Red, 1)]);
    cast_with_floating(e, seat, index::LIGHTNING_BOLT);
    kit::aim(e, &[], &[at]);
    card
}

/// Both players' spells, one that can't be countered and the copy of one are
/// exiled, an activated and a triggered ability are countered, and the
/// dismissal itself resolves. An ability activated later is none of its
/// business.
#[test]
fn everything_else_on_the_stack_is_gone() {
    let mut e = kit::game_now(
        SEED,
        &[
            index::PRODIGAL_SORCERER,
            index::PRODIGAL_SORCERER,
            index::GUTTERSNIPE,
        ],
        &[],
        &[index::LOXODON_SMITER, index::LIGHTNING_BOLT],
        &[
            index::REVERBERATE,
            index::LIGHTNING_BOLT,
            summary_dismissal(),
        ],
    );
    let smiter = in_hand(&e, P0, index::LOXODON_SMITER).unwrap();
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    cast_with_floating(&mut e, P0, index::LOXODON_SMITER);
    activate(&mut e, P0, index::PRODIGAL_SORCERER, 0);
    kit::aim(&mut e, &[], &[P1]);
    let mine = bolt(&mut e, P0, P1);
    // The goblin's trigger is above the bolt. They copy the bolt.
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Red, 2)]);
    let copier = in_hand(&e, P1, index::REVERBERATE).unwrap();
    cast_with_floating(&mut e, P1, index::REVERBERATE);
    kit::aim(&mut e, &[mine], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[], &[P0]);
    assert_eq!(kit::zone_of(&e, copier), Zone::Graveyard);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Stack).len(),
        5,
        "the Elephant, the ping, the bolt, the goblin's trigger and the copy"
    );
    kit::pass_once(&mut e);
    let theirs = bolt(&mut e, P1, P0);
    kit::float(&mut e, P1, BLUE);
    let dismissal = in_hand(&e, P1, summary_dismissal()).unwrap();
    cast_with_floating(&mut e, P1, summary_dismissal());
    pass_until(&mut e, |e| kit::zone_of(e, dismissal) != Zone::Stack);

    assert!(stack_is_empty(&e), "nothing is left to resolve");
    for (card, owner) in [(smiter, P0), (mine, P0), (theirs, P1)] {
        assert!(
            e.state()
                .zones
                .list(ZoneLocation::Exile(owner))
                .contains(&card),
            "an exiled spell lies in its owner's exile"
        );
    }
    let exiled = |seat| e.state().zones.list(ZoneLocation::Exile(seat)).len();
    assert_eq!((exiled(P0), exiled(P1)), (2, 1), "a copy leaves no card");
    assert_eq!(kit::zone_of(&e, dismissal), Zone::Graveyard);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 20));

    kit::use_ability(&mut e, P0, index::PRODIGAL_SORCERER, 0, &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 19);
}

/// It names no target, so it may be cast with nothing to answer, and a
/// permanent's static ability is not on the stack to be countered.
#[test]
fn it_needs_no_target_and_leaves_static_abilities_alone() {
    let mut e = kit::game_now(
        SEED,
        &[index::GLORIOUS_ANTHEM, index::GRIZZLY_BEARS],
        &[],
        &[summary_dismissal()],
        &[],
    );
    kit::float(&mut e, P0, BLUE);
    let dismissal = in_hand(&e, P0, summary_dismissal()).unwrap();
    cast_with_floating(&mut e, P0, summary_dismissal());
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, dismissal), Zone::Graveyard);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    assert_eq!(pt(&e, bears), (3, 3));
}

/// A commander exiled from the stack may go to the command zone
/// (CR 903.9a).
#[test]
fn an_exiled_commander_may_go_home() {
    let commander = index::ISAMARU_HOUND_OF_KONDA;
    let mut e = Duel::new(SEED, plains())
        .commander(0, &[commander])
        .hand(1, &[summary_dismissal()])
        .at_revision(baylee_core::preset::RULES_REVISION)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let dog = e.state().zones.list(ZoneLocation::Command(P0))[0];
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    e.apply(P0, PlayerAction::CastSpell { card: dog }).unwrap();
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, BLUE);
    cast_with_floating(&mut e, P1, summary_dismissal());
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == P0),
    );
    assert_eq!(kit::zone_of(&e, dog), Zone::Exile);
    kit::yes_no(&mut e, true);
    assert_eq!(kit::zone_of(&e, dog), Zone::Command);
}

/// "Other" is asked of the one that resolves: a copy exiles the original and
/// stays to counter the abilities.
#[test]
fn a_copy_exiles_the_original() {
    let mut e = kit::game_now(
        SEED,
        &[index::PRODIGAL_SORCERER],
        &[],
        &[summary_dismissal(), index::TWINCAST],
        &[],
    );
    activate(&mut e, P0, index::PRODIGAL_SORCERER, 0);
    kit::aim(&mut e, &[], &[P1]);
    let original = in_hand(&e, P0, summary_dismissal()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
    cast_with_floating(&mut e, P0, summary_dismissal());
    cast_with_floating(&mut e, P0, index::TWINCAST);
    kit::aim(&mut e, &[original], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, original), Zone::Exile);
    assert_eq!(kit::life(&e, P1), 20, "the ability is countered");
}
