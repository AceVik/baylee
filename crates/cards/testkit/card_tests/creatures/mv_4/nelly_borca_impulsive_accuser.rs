//! Nelly Borca, Impulsive Accuser, played: everybody under suspicion is goaded, and who fights the others is paid.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7ef5b2b6-86da-4e4a-9456-dcbb878936c4")
}

#[test]
fn every_suspect_is_goaded_not_only_the_new_one() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[gray_ogre(), grizzly_bears(), index::CENTAUR_COURSER],
        &[],
        &[],
    );
    let nelly = kit::obj(&e, P0, card());
    let [ogre, bears, courser] =
        [gray_ogre(), grizzly_bears(), index::CENTAUR_COURSER].map(|c| kit::obj(&e, P1, c));
    kit::attack(&mut e, &[nelly]);
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    let menace = baylee_cards_dsl::KeywordSet::MENACE;
    assert!(
        keywords(&e, ogre).contains(menace),
        "a suspected creature has menace"
    );
    let goaded = |e: &Engine<RegistryLookup>, id| {
        baylee_engine::eval::matches(
            &baylee_cards_dsl::Filter::Goaded,
            e.state(),
            e.state().object(id).unwrap(),
            P0,
            nelly,
        )
    };
    assert!(goaded(&e, ogre) && !goaded(&e, bears));
    kit::next_main(&mut e, P0);
    kit::attack(&mut e, &[nelly]);
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    assert!(
        goaded(&e, ogre) && goaded(&e, bears),
        "the older suspect again"
    );
    assert!(!goaded(&e, courser));
}

#[test]
fn an_opponent_who_hits_another_opponent_draws_with_you() {
    let p2 = PlayerId::new(2);
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[card()])
        .battlefield(1, &[gray_ogre(), grizzly_bears()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let [ogre, bears] = [gray_ogre(), grizzly_bears()].map(|c| kit::obj(&e, P1, c));
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    let hands = [P0, P1, p2].map(|p| kit::cards_in_hand(&e, p));
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ogre, Defender::Player(p2)), (bears, Defender::Player(p2))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(kit::life(&e, p2), 16);
    let after = [P0, P1, p2].map(|p| kit::cards_in_hand(&e, p));
    assert_eq!(
        after,
        [hands[0] + 1, hands[1] + 1, hands[2]],
        "two creatures of one player, one card each"
    );
}
