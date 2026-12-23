//! `cards/creatures/mv_5/cloud_ex_soldier.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::{HouseRules, RULES_REVISION};

const ALLY: PlayerId = PlayerId::new(2);

/// How many cards Cloud draws when it attacks with a Bonesplitter beside a
/// teammate's Grizzly Bears that carry one too (Two-Headed Giant, where a
/// team attacks together, CR 805.10), at the rules of `revision`.
fn drawn_beside_an_equipped_teammate(revision: u16) -> usize {
    let mut e = Duel::table(SEED, forest(), 4)
        .team(0, 1)
        .team(1, 2)
        .team(2, 1)
        .team(3, 2)
        .battlefield(0, &[index::CLOUD_EX_SOLDIER, index::BONESPLITTER])
        .battlefield(2, &[grizzly_bears(), index::BONESPLITTER])
        .house_rules(HouseRules {
            two_headed_giant: true,
            rules_revision: revision,
            ..HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);
    let cloud = lk::obj(&e, lk::P0, index::CLOUD_EX_SOLDIER);
    let bears = lk::obj(&e, ALLY, grizzly_bears());
    for (seat, creature) in [(lk::P0, cloud), (ALLY, bears)] {
        pass_until(
            &mut e,
            |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
        );
        lk::float(&mut e, seat, &[(ManaColor::Colorless, 1)]);
        lk::use_ability(&mut e, seat, index::BONESPLITTER, 0, &[creature], &[]);
    }
    let hand = lk::cards_in_hand(&e, lk::P0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let attackers = [cloud, bears]
        .map(|id| (id, Defender::Player(lk::P1)))
        .to_vec();
    e.apply(lk::P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    lk::settle(&mut e);
    lk::cards_in_hand(&e, lk::P0) - hand
}

/// "Draw a card for each equipped attacking creature **you control**." Below
/// rules revision 6 a teammate's counted too.
#[test]
fn cloud_counts_the_equipped_attackers_of_its_controller_only() {
    assert_eq!(drawn_beside_an_equipped_teammate(RULES_REVISION), 1);
    assert_eq!(drawn_beside_an_equipped_teammate(5), 2);
}
