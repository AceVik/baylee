//! `cards/creatures/promo_w4/jedit_ojanen_of_efrava.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn jedit_ojanen_of_efrava() -> CardIndex {
    card_index("c065a7c0-272b-4b7e-a41c-7164352cd189")
}

/// Jedit Ojanen of Efrava ({3}{G}{G}{G} 5/5 Legendary Cat Warrior):
/// "Forestwalk"
/// "Whenever Jedit Ojanen attacks or blocks, create a 2/2 green Cat Warrior
/// creature token with forestwalk."
#[test]
fn jedit_ojanen_has_forestwalk_and_creates_cat_warrior_token_on_attack_and_block() {
    // Attack with opponent controlling a Forest -> forestwalk + token created.
    let mut e = lk::game(
        SEED,
        &[jedit_ojanen_of_efrava()],
        &[forest(), grizzly_bears()],
        &[],
        &[],
    );
    let jedit = lk::obj(&e, lk::P0, jedit_ojanen_of_efrava());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, jedit), (5, 5));
    assert!(keywords(&e, jedit).contains(KeywordSet::FORESTWALK));

    let offer = lk::attack(&mut e, &[jedit]);
    assert!(
        !lk::may_block(&offer, opp_bear, jedit),
        "forestwalk prevents blocking while defender controls a Forest"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);

    let tokens = tokens_of(&e, lk::P0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&e, tokens[0]), (2, 2));
    assert!(keywords(&e, tokens[0]).contains(KeywordSet::FORESTWALK));
    let printed = e.state().object(tokens[0]).unwrap().token.unwrap();
    assert_eq!(printed.name, "Cat Warrior");
    assert!(printed.colors.contains(baylee_core::color::Color::Green));

    // Blocking also creates a 2/2 green Cat Warrior token with forestwalk.
    let mut e2 = lk::game(
        SEED,
        &[jedit_ojanen_of_efrava()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let jedit2 = lk::obj(&e2, lk::P0, jedit_ojanen_of_efrava());
    let opp_bear2 = lk::obj(&e2, lk::P1, grizzly_bears());
    reach_their_main_phase(&mut e2, lk::P1);
    let _offer2 = lk::attack(&mut e2, &[opp_bear2]);
    lk::block(&mut e2, &[(jedit2, opp_bear2)]);
    lk::through_combat(&mut e2);
    assert_eq!(tokens_of(&e2, lk::P0).len(), 1);
    assert_eq!(lk::zone_of(&e2, opp_bear2), Zone::Graveyard);
}
