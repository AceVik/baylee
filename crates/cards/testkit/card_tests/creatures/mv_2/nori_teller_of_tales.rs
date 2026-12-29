//! `cards/creatures/mv_2/nori_teller_of_tales.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn nori() -> CardIndex {
    card_index("03253076-9add-4efb-9227-b0a062c86534")
}

/// "Whenever Nori attacks, target attacking creature gains first strike until
/// end of turn": Nori or one that attacks beside it, not one that stays back.
#[test]
fn nori_gives_an_attacking_creature_first_strike_for_the_turn() {
    let own = [nori(), index::GRIZZLY_BEARS, index::GRAY_OGRE];
    let mut e = lk::game_at(RULES_REVISION, SEED, &own, &[index::HILL_GIANT], &[], &[]);
    let nori = lk::obj(&e, lk::P0, nori());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&nori) && able.contains(&bears));
    let attackers = [nori, bears].map(|id| (id, Defender::Player(lk::P1)));
    let attack = PlayerAction::DeclareAttackers {
        attackers: attackers.to_vec(),
    };
    e.apply(lk::P0, attack).unwrap();
    let menu = aim_at(&mut e, lk::P0, bears);
    assert_eq!(menu.len(), 2, "{menu:?}");
    assert!(menu.contains(&nori) && menu.contains(&bears));
    lk::settle(&mut e);
    assert!(keywords(&e, bears).contains(KeywordSet::FIRST_STRIKE));
    assert!(!keywords(&e, nori).contains(KeywordSet::FIRST_STRIKE));
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    assert!(!keywords(&e, bears).contains(KeywordSet::FIRST_STRIKE));
}

/// A team attacks together (CR 805.10a): the teammate's Bears are an attacking
/// creature too.
///
/// `COMPAT(rules_revision 8)`: below it only the player's own were offered.
#[test]
fn nori_reaches_a_teammates_attacker_from_revision_8() {
    for revision in [7, RULES_REVISION] {
        let mut e = lk::team_game_at(revision, SEED, &[nori()], &[index::GRIZZLY_BEARS]);
        let nori = lk::obj(&e, lk::P0, nori());
        let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
        lk::team_attack(&mut e, &[nori, bears]);
        let taken = e.apply(
            lk::P0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        );
        assert_eq!(taken.is_ok(), revision >= 8, "revision {revision}");
        if revision < 8 {
            assert_eq!(aim_at(&mut e, lk::P0, nori), [nori]);
        }
        lk::settle(&mut e);
        let fast = [nori, bears].map(|id| keywords(&e, id).contains(KeywordSet::FIRST_STRIKE));
        assert_eq!(fast, [revision < 8, revision >= 8], "revision {revision}");
    }
}
