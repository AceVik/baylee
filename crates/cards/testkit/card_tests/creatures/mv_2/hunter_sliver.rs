//! `cards/creatures/mv_2/hunter_sliver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn hunter_sliver() -> CardIndex {
    card_index("f28b2ebe-49ef-4585-9bf2-7340abf3f0d3")
}

/// Player 0's Hunter Sliver, Metallic Sliver and Bears face player 1's
/// Metallic Sliver and a tapped Llanowar Elves, at the rules of `revision`,
/// at the attackers question.
fn board(revision: u16) -> (Engine<RegistryLookup>, [ObjectId; 5]) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[hunter_sliver(), index::METALLIC_SLIVER, grizzly_bears()],
        &[index::METALLIC_SLIVER, index::LLANOWAR_ELVES],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let all = [
        lk::obj(&e, lk::P0, hunter_sliver()),
        lk::obj(&e, lk::P0, index::METALLIC_SLIVER),
        lk::obj(&e, lk::P0, grizzly_bears()),
        lk::obj(&e, lk::P1, index::METALLIC_SLIVER),
        lk::obj(&e, lk::P1, index::LLANOWAR_ELVES),
    ];
    lk::pass_once(&mut e);
    tap_all_mana(&mut e, lk::P1);
    assert!(lk::tapped(&e, all[4]));
    (e, all)
}

/// Which of the board's creatures have provoke.
fn provokers(e: &Engine<RegistryLookup>, all: &[ObjectId]) -> Vec<bool> {
    all.iter()
        .map(|id| keywords(e, *id).contains(KeywordSet::PROVOKE))
        .collect()
}

/// "All Sliver creatures have provoke": Hunter Sliver, the Sliver beside it
/// and the opponent's Sliver have it, the Bears and the Elves do not. The
/// Metallic Sliver attacks beside the Bears; one creature is provoked, and it
/// untaps and must block the Sliver.
#[test]
fn hunter_sliver_gives_every_sliver_provoke_and_nothing_else() {
    let (mut e, all) = board(RULES_REVISION);
    let [_, metallic, bears, _, elves] = all;
    assert_eq!(provokers(&e, &all), [true, true, false, true, false]);

    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (metallic, Defender::Player(lk::P1)),
                (bears, Defender::Player(lk::P1)),
            ],
        },
    )
    .unwrap();
    lk::aim(&mut e, &[elves], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    assert!(!lk::tapped(&e, elves), "the provoked creature untaps");

    // The next question is the blocks: the Bears provoke nobody.
    while !matches!(e.pending(), Pending::ChooseBlockers { .. }) {
        lk::pass_once(&mut e);
    }
    for refused in [vec![], vec![(elves, bears)]] {
        assert!(
            e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: refused })
                .is_err(),
            "the Elves block the Sliver that provoked them"
        );
    }
    lk::block(&mut e, &[(elves, metallic)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18, "the Bears were not blocked");
}

/// The other Slivers have provoke only while Hunter Sliver is there.
#[test]
fn hunter_slivers_provoke_leaves_with_it() {
    let mut e = lk::game_now(
        SEED,
        &[hunter_sliver(), index::METALLIC_SLIVER],
        &[],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let hunter = lk::obj(&e, lk::P0, hunter_sliver());
    let metallic = lk::obj(&e, lk::P0, index::METALLIC_SLIVER);
    assert!(keywords(&e, metallic).contains(KeywordSet::PROVOKE));
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[hunter], &[]);
    assert_eq!(lk::zone_of(&e, hunter), Zone::Graveyard);
    assert!(!keywords(&e, metallic).contains(KeywordSet::PROVOKE));
}

/// Below rules revision 6 the card was a stub: nobody has provoke, and the
/// attack asks for no target.
#[test]
fn hunter_sliver_did_nothing_below_revision_6() {
    let (mut e, all) = board(5);
    assert_eq!(provokers(&e, &all), [false; 5]);
    let blocks = lk::attack(&mut e, &[all[0], all[1]]);
    assert!(!lk::may_block(&blocks, all[4], all[1]), "still tapped");
}
