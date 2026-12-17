//! `cards/creatures/enchantments/mv_2/fear_of_missing_out.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::event::Cause;
use baylee_engine::zone::ZonePosition;

fn fear_of_missing_out() -> CardIndex {
    card_index("236ce592-1321-4a7c-b695-fd84496f8924")
}

fn hand_size(e: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    e.state().zones.list(ZoneLocation::Hand(seat)).len()
}

/// "When this creature enters, discard a card, then draw a card."
#[test]
fn fear_of_missing_out_discards_then_draws_as_it_enters() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[fear_of_missing_out(), index::GRIZZLY_BEARS],
        &[index::SAVANNAH_LIONS],
    );
    let bears = in_hand(&e, lk::P0, index::GRIZZLY_BEARS).unwrap();
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, fear_of_missing_out());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0, "we discard, not they");
    assert_eq!(options, vec![bears], "a card from our hand");
    assert_eq!(hand_size(&e, lk::P0), 1, "nothing drawn before the discard");
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P0, index::GRIZZLY_BEARS).is_some());
    assert_eq!(hand_size(&e, lk::P0), 1, "then a card drawn");
    assert_eq!(hand_size(&e, lk::P1), 1, "their hand untouched");
}

/// "Delirium — Whenever this creature attacks for the first time each
/// turn, if there are four or more card types among cards in your
/// graveyard, untap target creature. After this phase, there is an
/// additional combat phase." Three types: nothing. Four: untap and one more
/// combat, whose attack is not the first.
#[test]
fn fear_of_missing_out_untaps_and_adds_a_combat_with_delirium_on_its_first_attack() {
    let mut e = lk::game(
        SEED,
        &[
            fear_of_missing_out(),
            forest(),
            index::GRIZZLY_BEARS,
            index::MILLSTONE,
            index::GLORIOUS_ANTHEM,
        ],
        &[index::GOBLIN_PIKER],
        &[],
        &[],
    );
    let fomo = lk::obj(&e, lk::P0, fear_of_missing_out());
    let theirs = lk::obj(&e, lk::P1, index::GOBLIN_PIKER);
    let three = [
        lk::obj(&e, lk::P0, forest()),
        lk::obj(&e, lk::P0, index::GRIZZLY_BEARS),
        lk::obj(&e, lk::P0, index::MILLSTONE),
    ];
    bury(&mut e, &three);
    e.refresh_offer();

    // Land, creature, artifact: no delirium, so no target is asked for.
    lk::attack(&mut e, &[fomo]);
    assert!(lk::tapped(&e, fomo));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(e.state().per_turn.combat_phases.begun, 1, "no extra combat");

    // An enchantment makes four.
    let anthem = lk::obj(&e, lk::P0, index::GLORIOUS_ANTHEM);
    bury(&mut e, &[anthem]);
    e.refresh_offer();
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    e.dev_state_mut(lk::P0).unwrap().set_tapped(theirs, true);
    e.refresh_offer();
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(fomo, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(
        options.contains(&fomo) && options.contains(&theirs),
        "target creature, any of them: {options:?}"
    );
    lk::aim(&mut e, &[fomo], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(!lk::tapped(&e, fomo), "untapped");
    assert!(lk::tapped(&e, theirs), "the one not targeted stays tapped");
    lk::block(&mut e, &[]);

    // The additional combat: its second attack this turn asks nothing.
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&fomo));
    lk::declare(&mut e, &[fomo]);
    assert!(lk::tapped(&e, fomo), "not its first attack this turn");
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(e.state().per_turn.combat_phases.begun, 2, "one more combat");
    // The first attack was made under Glorious Anthem, as a 3/4.
    assert_eq!(lk::life(&e, lk::P1), 20 - 3 - 2 - 2);

    // The next turn it triggers again, and the graveyard drops to three
    // types before it resolves: the "if" is asked again (CR 603.4), and
    // nothing happens.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(fomo, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[fomo], &[]);
    let anthem = in_graveyard(&e, lk::P0, index::GLORIOUS_ANTHEM).unwrap();
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            anthem,
            ZoneLocation::Exile(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e.refresh_offer();
    assert!(
        in_graveyard(&e, lk::P0, index::GLORIOUS_ANTHEM).is_none(),
        "the graveyard holds a land, a creature and an artifact: three types"
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        3
    );
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(lk::tapped(&e, fomo), "no delirium on resolution: no untap");
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(
        e.state().per_turn.combat_phases.begun,
        1,
        "and no extra combat"
    );
}
