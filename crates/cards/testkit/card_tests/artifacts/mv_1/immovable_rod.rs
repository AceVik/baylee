//! `cards/artifacts/mv_1/immovable_rod.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

/// The Rod's ability is paid for and asks for its target: the engine, what it
/// offers, the Rod and the opponent's Serra Angel.
fn aimed(revision: u16) -> (Engine<RegistryLookup>, Vec<ObjectId>, [ObjectId; 2]) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[index::IMMOVABLE_ROD],
        &[index::SERRA_ANGEL],
        &[],
        &[],
    );
    let both = [
        lk::obj(&e, lk::P0, index::IMMOVABLE_ROD),
        lk::obj(&e, lk::P1, index::SERRA_ANGEL),
    ];
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 4)]);
    activate(&mut e, lk::P0, index::IMMOVABLE_ROD, 2);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is asked, got {:?}", e.pending());
    };
    (e, options, both)
}

/// On to the question which permanents stay tapped, in player 0's untap step.
fn untap_question(e: &mut Engine<RegistryLookup>, rod: ObjectId) {
    pass_until(e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::LeaveTapped,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!(options, &[rod]);
}

/// "{3}{W}, {T}: For as long as this artifact remains tapped, another target
/// permanent loses all abilities and can't attack or block." The Rod is no
/// target of its own; the Angel is held as long as the Rod stays tapped, and
/// "whenever this artifact becomes untapped, venture into the dungeon".
#[test]
fn immovable_rod_holds_another_permanent_while_it_stays_tapped() {
    let (mut e, options, [rod, angel]) = aimed(RULES_REVISION);
    assert!(options.contains(&angel) && !options.contains(&rod));
    lk::aim(&mut e, &[angel], &[]);
    lk::settle(&mut e);
    let held = KeywordSet::CANT_ATTACK.union(KeywordSet::CANT_BLOCK);
    assert!(!keywords(&e, angel).contains(KeywordSet::FLYING));
    assert!(keywords(&e, angel).contains(held));

    // "You may choose not to untap this artifact": it stays tapped once.
    untap_question(&mut e, rod);
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![rod] })
        .unwrap();
    assert!(lk::tapped(&e, rod));
    assert!(keywords(&e, angel).contains(held));

    // Untapped at the next chance, it lets the Angel go and ventures.
    lk::to_step(&mut e, lk::P0, Step::Main);
    untap_question(&mut e, rod);
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    assert!(!lk::tapped(&e, rod));
    assert!(keywords(&e, angel).contains(KeywordSet::FLYING));
    assert!(!keywords(&e, angel).contains(KeywordSet::CANT_ATTACK));
    e.apply(lk::P0, PlayerAction::ChooseMode(0)).unwrap();
    assert_eq!(e.state().players[0].dungeon_room, 1);
}

/// Below rules revision 6 the Rod could hold itself.
#[test]
fn immovable_rod_was_its_own_target_below_revision_6() {
    let (_, options, [rod, angel]) = aimed(5);
    assert!(options.contains(&rod) && options.contains(&angel));
}
