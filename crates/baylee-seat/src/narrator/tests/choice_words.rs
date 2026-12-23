//! A choice made while something resolves or enters, as the seat reads it
//! off a real engine: the menu says what each option does, and never by the
//! number it stands at.

use super::carbon_b4::{asked_with_note, told};
use super::*;
use crate::wake::tests::played::position;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;

/// Answers everything on the way to the next question asked as modes.
fn until_the_choice(session: &mut Session) {
    for _ in 0..200 {
        let pending = session.pending().clone();
        let player = pending.asked().expect("someone is asked");
        let action = match pending {
            Pending::ChooseCastMode { .. } => return,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::YesNo { .. } => PlayerAction::YesNo(true),
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers { attackers: vec![] },
            Pending::ChooseTargets { options, .. } => PlayerAction::ChooseTargets {
                objects: vec![options[0]],
                players: Vec::new(),
            },
            other => panic!("unexpected question on the way: {other:?}"),
        };
        session
            .act_slice(player, action, 0)
            .expect("an offered answer");
    }
    panic!("the choice was never asked");
}

fn menu_lines(session: &Session) -> Vec<String> {
    let request = asked_with_note(session);
    Narrator::new(&request.context)
        .menu(&request)
        .offered()
        .iter()
        .map(|option| option.text.clone())
        .collect()
}

/// Golem Artisan's second ability: "Target artifact creature gains your
/// choice of flying, trample, or haste until end of turn." It was offered as
/// "Cast it with mode 1 for no mana".
#[test]
fn golem_artisans_choice_is_offered_as_the_three_keywords() {
    let (mut session, view, _) =
        position(&["Golem Artisan", "Mountain", "Mountain"], &["Shock"], &[]);
    let id = |name: &str| {
        view.battlefield
            .iter()
            .filter(|o| o.name == name)
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    for source in id("Mountain") {
        session
            .act_slice(ME, PlayerAction::ActivateManaAbility { source }, 0)
            .expect("a Mountain");
    }
    session
        .act_slice(
            ME,
            PlayerAction::ActivateAbility {
                source: id("Golem Artisan")[0],
                ability_index: 1,
            },
            0,
        )
        .expect("{2}: your choice of flying, trample, or haste");
    until_the_choice(&mut session);
    let offered = menu_lines(&session);
    for word in ["Flying", "Trample", "Haste"] {
        assert!(
            offered.iter().any(|line| line == word),
            "{word} is an option: {offered:#?}"
        );
    }
    let text = told(&asked_with_note(&session));
    assert!(!text.contains("mode 1"), "{text}");
    assert!(!text.contains("How do you cast"), "{text}");
}

/// Primal Clay is still a spell when it asks which creature it enters as, and
/// the question was how to cast it.
#[test]
fn primal_clays_shapes_are_offered_as_bodies() {
    let (mut session, view, _) = position(&["Mountain"; 4], &["Primal Clay"], &[]);
    for land in view.battlefield.iter().filter(|o| o.controller == ME) {
        session
            .act_slice(ME, PlayerAction::ActivateManaAbility { source: land.id }, 0)
            .expect("a Mountain");
    }
    let clay = view.hand[0].id;
    session
        .act_slice(ME, PlayerAction::CastSpell { card: clay }, 0)
        .expect("Primal Clay is paid for");
    until_the_choice(&mut session);
    let offered = menu_lines(&session);
    for word in ["3/3", "2/2, flying", "1/6, Wall, defender"] {
        assert!(
            offered.iter().any(|line| line == word),
            "{word} is an option: {offered:#?}"
        );
    }
    let text = told(&asked_with_note(&session));
    assert!(text.contains("QUESTION: Choose one for"), "{text}");
}

/// The Toymaker's Trap: at its upkeep the seat chooses a number in secret for
/// an opponent to guess. The option for 3 is `m3` and reads "3"; counted from
/// one like a card's modes it was `m4`, and `m3` chose 2.
#[test]
fn a_secret_number_is_its_own_option_id() {
    let (mut session, view, _) = position(&["Swamp"; 3], &["The Toymaker's Trap"], &[]);
    for land in view.battlefield.iter().filter(|o| o.controller == ME) {
        session
            .act_slice(ME, PlayerAction::ActivateManaAbility { source: land.id }, 0)
            .expect("a Swamp");
    }
    let trap = view.hand[0].id;
    session
        .act_slice(ME, PlayerAction::CastSpell { card: trap }, 0)
        .expect("the Trap is paid for");
    until_the_choice(&mut session);
    assert_eq!(
        session.pending().asked(),
        Some(ME),
        "its controller chooses"
    );
    let request = asked_with_note(&session);
    let menu = Narrator::new(&request.context).menu(&request);
    let numbers: Vec<(&str, &str)> = menu
        .offered()
        .iter()
        .filter(|option| option.id.starts_with('m'))
        .map(|option| (option.id.as_str(), option.text.as_str()))
        .collect();
    assert_eq!(
        numbers,
        [
            ("m1", "1"),
            ("m2", "2"),
            ("m3", "3"),
            ("m4", "4"),
            ("m5", "5")
        ]
    );
}

/// Every such question of the pool, as the seat's menu offers it: an option
/// says what it does and never "Mode 1". The words are the client's, read
/// through the one function, so a card needs no row written for the seat.
#[test]
fn no_question_of_the_pool_is_offered_by_number() {
    let mut numbered = Vec::new();
    let questions = baylee_client_core::choicewords::pool::pool_questions();
    for asked in &questions {
        let Pending::ChooseCastMode { options, .. } = &asked.pending else {
            unreachable!("asked as modes are")
        };
        let mut request = request(
            asked.view.clone(),
            asked.pending.clone(),
            LogTail::default(),
        );
        request.note = Some(asked.note.clone());
        let menu = Narrator::new(&request.context).menu(&request);
        let said: Vec<&str> = menu
            .offered()
            .iter()
            .map(|option| option.text.as_str())
            .collect();
        if said.len() != options.len()
            || said
                .iter()
                .any(|line| line.is_empty() || line.starts_with("Mode ") || line.contains(" mode "))
        {
            numbered.push(format!("{}: {said:?}", asked.name));
        }
    }
    assert!(numbered.is_empty(), "{numbered:#?}");
    assert!(questions.len() > 60, "only {} questions", questions.len());
}

/// Both questions of "you may reselect which player or permanent that
/// creature is attacking" (CR 508.7), for every card of the pool that says
/// it: the one says which creature, the other what it attacks instead, and
/// the model is told what choosing nothing means.
#[test]
fn a_reselecting_ability_of_the_pool_asks_both_questions_in_words() {
    use baylee_client_core::interaction::Reselect;
    for (asked, about) in baylee_client_core::choicewords::pool::reselect_questions() {
        let mut request = request(asked.view, asked.pending, LogTail::default());
        request.note = Some(asked.note);
        let text = told(&request);
        let words = match about {
            Reselect::Creature => "choose none to leave the rest as they are",
            Reselect::Attacked => "choose none to have it attack the player",
        };
        assert!(text.contains(words), "{}: {text}", asked.name);
    }
}

/// Every card of the pool that chooses cards for a hand tells the model that
/// the others go to the graveyard, if they do ("put it into your hand or
/// graveyard", Dark Tutor).
#[test]
fn a_choice_for_the_hand_tells_what_becomes_of_the_rest() {
    let mut told_of = Vec::new();
    for (asked, buried) in baylee_client_core::choicewords::pool::hand_questions() {
        let mut request = request(asked.view, asked.pending, LogTail::default());
        request.note = Some(asked.note);
        let text = told(&request);
        let words = "Choose the cards to put into your hand; what is not chosen goes to your \
                     graveyard.";
        assert_eq!(text.contains(words), buried, "{}: {text}", asked.name);
        assert!(text.contains("Choose the cards to put into your hand"));
        if buried {
            told_of.push(asked.name);
        }
    }
    assert!(told_of.contains(&"Dark Tutor"), "{told_of:?}");
}

/// Both questions about two piles (CR 700.3) of every card of the pool: which
/// pile is chosen is told with what becomes of it, and a pile that lies face
/// down is a number of cards and no name.
#[test]
fn the_piles_of_the_pool_say_what_becomes_of_them() {
    let mut lost = Vec::new();
    for [made, chosen] in baylee_client_core::choicewords::pool::pile_questions() {
        let hidden = matches!(&chosen.pending, Pending::ChoosePile { piles, .. }
            if piles[0].iter().any(|id| id.is_face_down_in_pile()));
        let name = chosen.name;
        let menu = |asked: baylee_client_core::choicewords::pool::PoolQuestion| {
            let mut request = request(asked.view, asked.pending, LogTail::default());
            request.note = Some(asked.note);
            told(&request)
        };
        let (made, chosen) = (menu(made), menu(chosen));
        assert_eq!(
            made.contains("the cards of the face-down pile"),
            hidden,
            "{name}: {made}"
        );
        let row = "the face-down pile, 1 card that only the player who made it saw";
        assert_eq!(chosen.contains(row), hidden, "{name}: {chosen}");
        if !chosen.contains("it goes into your hand, and the other pile") {
            lost.push(name);
        }
    }
    lost.sort_unstable();
    assert_eq!(
        lost,
        [
            "Brilliant Ultimatum",
            "Death or Glory",
            "Do or Die",
            "Liliana of the Veil",
            "Truth or Tale"
        ]
    );
}

/// Do or Die, aimed at the seat itself: the creatures it separates are its
/// own and the pile it then chooses is destroyed. "It goes into your hand" was
/// said of it. The spell is read where the engine leaves it while it resolves.
#[test]
fn do_or_die_says_that_the_chosen_pile_is_destroyed() {
    let (mut session, view, _) = position(
        &["Swamp", "Swamp", "Golem Artisan", "Grizzly Bears"],
        &["Do or Die"],
        &[],
    );
    for land in view.battlefield.iter().filter(|o| o.name == "Swamp") {
        session
            .act_slice(ME, PlayerAction::ActivateManaAbility { source: land.id }, 0)
            .expect("a Swamp");
    }
    let card = view.hand[0].id;
    session
        .act_slice(ME, PlayerAction::CastSpell { card }, 0)
        .expect("Do or Die is paid for");
    for _ in 0..50 {
        let pending = session.pending().clone();
        let player = pending.asked().expect("someone is asked");
        let action = match pending {
            Pending::ChoosePile { .. } => break,
            Pending::ChooseTargets { .. } => PlayerAction::ChooseTargets {
                objects: Vec::new(),
                players: vec![ME],
            },
            Pending::ChoosePlayer { .. } => PlayerAction::ChoosePlayer(ME),
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseCards { options, .. } => PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
            other => panic!("unexpected question on the way: {other:?}"),
        };
        session
            .act_slice(player, action, 0)
            .expect("an offered answer");
    }
    let text = told(&asked_with_note(&session));
    assert!(
        text.contains("QUESTION: Choose one pile: its permanents are destroyed."),
        "{text}"
    );
}
