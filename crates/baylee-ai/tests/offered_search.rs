//! "Its controller may search their library" at the house's chair, on a real
//! table: the search is asked for before it begins, and the house searches
//! its own library when it is asked, whoever controls the ability.

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use baylee_core::ids::PlayerId;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::choice::{Pending, PlayerAction, YesNoPrompt};
use baylee_gamehost::Session;
use common::{ME, THEM, first_main, preset};

/// A table at the current rules; below revision 6 the cards ask nothing.
fn table(me: (&[&str], &[&str]), them: (&[&str], &[&str])) -> Session {
    let mut preset = preset(me, them, 915);
    preset.house_rules.rules_revision = RULES_REVISION;
    let mut session = Session::new(&preset).expect("a table");
    session.take_over(ME);
    session.take_over(THEM);
    session
}

/// `ME` casts Boldwyr Heavyweights ("each opponent may search their library
/// for a creature card and put it onto the battlefield") and everything is
/// passed until somebody is asked something.
fn heavyweights_arrive() -> Session {
    let board = ["Mountain"; 4];
    let mut session = table((&["Boldwyr Heavyweights"], &board), (&[], &[]));
    first_main(&mut session);
    for _ in 0..64 {
        let asked = session.pending().asked().expect("someone is asked");
        let action = match session.pending() {
            Pending::Priority { .. } if asked == ME => house(&session, ME),
            Pending::Priority { .. } => PlayerAction::PassPriority,
            _ => return session,
        };
        session.act(asked, action).expect("an offered answer");
    }
    panic!("nothing was asked");
}

fn house(session: &Session, seat: PlayerId) -> PlayerAction {
    session.house_action(seat).expect("the house has an answer")
}

#[test]
fn the_house_searches_its_library_when_an_opponents_card_offers_it() {
    let mut session = heavyweights_arrive();
    assert!(matches!(
        session.pending(),
        Pending::YesNo {
            player: THEM,
            prompt: YesNoPrompt::MayDo,
            ..
        }
    ));
    let answer = house(&session, THEM);
    assert_eq!(answer, PlayerAction::YesNo(true));
    session.act(THEM, answer).expect("a yes");
    assert!(matches!(
        session.pending(),
        Pending::ChooseCards { player: THEM, .. }
    ));
}

/// Path to Exile has the same question in an effect of its own.
#[test]
fn the_house_takes_the_land_for_its_exiled_creature() {
    let mut session = table(
        (&["Path to Exile"], &["Plains"]),
        (&[], &["Grizzly Bears", "Forest"]),
    );
    first_main(&mut session);
    for _ in 0..64 {
        let asked = session.pending().asked().expect("someone is asked");
        let action = match session.pending() {
            Pending::YesNo { player: THEM, .. } => {
                assert_eq!(house(&session, THEM), PlayerAction::YesNo(true));
                return;
            }
            _ if asked == ME => house(&session, ME),
            _ => PlayerAction::PassPriority,
        };
        session.act(asked, action).expect("an offered answer");
    }
    panic!("nothing was asked");
}
