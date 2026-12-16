//! `cards/instants/mv_3/wear.rs` (Wear // Tear), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn wear_tear() -> CardIndex {
    card_index("9842734c-1eac-4509-a731-4c22017ae586")
}

/// The board every half is cast at: their artifact and enchantment, and a
/// creature that is neither.
fn board() -> Engine<RegistryLookup> {
    lk::game(
        SEED,
        &[],
        &[
            index::BONESPLITTER,
            index::GLORIOUS_ANTHEM,
            index::GRIZZLY_BEARS,
        ],
        &[wear_tear()],
        &[],
    )
}

fn cast_as(e: &mut Engine<RegistryLookup>, kind: CastModeKind) -> Vec<ObjectId> {
    cast_with_floating(e, lk::P0, wear_tear());
    let slot = choose_cast_kind(e, kind);
    e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a half targets, got {:?}", e.pending())
    };
    options
}

/// Wear {1}{R}: "Destroy target artifact."
#[test]
fn wear_destroys_target_artifact_and_nothing_else() {
    let mut e = board();
    let blade = lk::obj(&e, lk::P1, index::BONESPLITTER);
    let anthem = lk::obj(&e, lk::P1, index::GLORIOUS_ANTHEM);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::White, 1)],
    );
    let options = cast_as(&mut e, CastModeKind::Normal);
    assert!(options.contains(&blade), "{options:?}");
    assert!(
        !options.contains(&anthem) && !options.contains(&bears),
        "{options:?}"
    );
    lk::aim(&mut e, &[blade], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, blade), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, anthem), Zone::Battlefield);
    assert_eq!(lk::pool_total(&e, lk::P0), 1, "Wear costs {{1}}{{R}}");
}

/// Tear {W}: "Destroy target enchantment."
#[test]
fn tear_destroys_target_enchantment_and_nothing_else() {
    let mut e = board();
    let blade = lk::obj(&e, lk::P1, index::BONESPLITTER);
    let anthem = lk::obj(&e, lk::P1, index::GLORIOUS_ANTHEM);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::White, 1)],
    );
    let options = cast_as(&mut e, CastModeKind::Face(1));
    assert!(options.contains(&anthem), "{options:?}");
    assert!(!options.contains(&blade), "{options:?}");
    lk::aim(&mut e, &[anthem], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, anthem), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, blade), Zone::Battlefield);
    assert_eq!(lk::pool_total(&e, lk::P0), 2, "Tear costs {{W}}");
}

/// "Fuse (You may cast one or both halves of this card from your hand.)"
/// Both halves for {1}{R}{W}: the artifact and the enchantment go.
#[test]
fn wear_tear_fused_destroys_both() {
    let mut e = board();
    let blade = lk::obj(&e, lk::P1, index::BONESPLITTER);
    let anthem = lk::obj(&e, lk::P1, index::GLORIOUS_ANTHEM);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::White, 1)],
    );
    cast_as(&mut e, CastModeKind::Fused);
    lk::aim(&mut e, &[blade], &[]);
    lk::aim(&mut e, &[anthem], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, blade), Zone::Graveyard, "Wear's half");
    assert_eq!(lk::zone_of(&e, anthem), Zone::Graveyard, "Tear's half");
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "{{1}}{{R}} + {{W}}");
}
