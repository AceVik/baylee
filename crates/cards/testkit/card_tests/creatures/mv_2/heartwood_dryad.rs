//! Heartwood Dryad's body remains playable without an unprinted actual shadow ability.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
fn heartwood_dryad() -> CardIndex {
    card_index("976968c5-7ef4-4451-86ff-03a011bbcca7")
}

#[test]
fn heartwood_dryad_casts_and_never_gains_unprinted_shadow() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[heartwood_dryad()],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut e, lk::P0, heartwood_dryad(), &[], &[]);
    let dryad = lk::obj(&e, lk::P0, heartwood_dryad());
    assert_eq!(pt(&e, dryad), (2, 1));
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, dryad).contains(KeywordSet::SHADOW));
    reach_their_main_phase(&mut e, lk::P0);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let menu = lk::attack(&mut e, &[dryad]);
    assert!(lk::may_block(&menu, bears, dryad));
    lk::block(&mut e, &[(bears, dryad)]);
    lk::settle(&mut e);
}
/// "This creature can block creatures with shadow as though it had shadow."
/// Played from rules revision 6: it is offered as a blocker for the Soldier,
/// and the Ogre beside it is not.
#[test]
fn heartwood_dryad_blocks_a_creature_with_shadow() {
    use baylee_card_testkit::card_tests::partials_w1b_kit as kit;
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[heartwood_dryad(), gray_ogre()],
            &[index::SOLTARI_FOOT_SOLDIER],
            &[],
            &[],
        );
        let blocker = lk::obj(&e, lk::P0, heartwood_dryad());
        let ogre = lk::obj(&e, lk::P0, gray_ogre());
        let soldier = lk::obj(&e, lk::P1, index::SOLTARI_FOOT_SOLDIER);
        kit::attack_on_their_turn(&mut e, lk::P1, &[soldier], lk::P0);
        pass_until(&mut e, |e| {
            matches!(
                e.pending(),
                Pending::ChooseBlockers { .. } | Pending::ChooseAttackers { .. }
            )
        });
        let offer = match e.pending() {
            Pending::ChooseBlockers { blockers, .. } => blockers.clone(),
            _ => vec![],
        };
        assert_eq!(
            lk::may_block(&offer, blocker, soldier),
            revision > 5,
            "revision {revision}"
        );
        assert!(!lk::may_block(&offer, ogre, soldier));
    }
}
