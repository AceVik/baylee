//! Every answer somebody can give to Windows, and what the firewall says afterwards.

use crate::played::{Answer, HOME, Windows, program};
use crate::{Firewall, Rule, Unchanged};
use baylee_party_wire::limits::PORT;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;

fn wall(windows: &Windows) -> Firewall {
    Firewall::with(program(), Arc::new(windows.clone()))
}

/// What it answers to these answers, what it says then, and how often Windows asked.
fn asked(windows: &Windows) -> (Result<(), Unchanged>, Rule, usize) {
    let firewall = wall(windows);
    let before = windows.questions();
    let came = firewall.allow();
    let rule = firewall.rule(Some(HOME));
    assert_eq!(
        came.is_ok(),
        rule == Rule::Present,
        "{came:?}, but {rule:?}"
    );
    (came, rule, windows.questions() - before)
}

#[test]
fn a_yes_lets_guests_in_and_a_second_one_is_not_needed() {
    let windows = Windows::new([Answer::Yes, Answer::Yes]);
    assert_eq!(wall(&windows).rule(None), Rule::Missing);
    assert!(!wall(&windows).allowed());
    assert_eq!(asked(&windows), (Ok(()), Rule::Present, 1));
    // The rule is there already: nobody is asked, and it does not become two.
    assert_eq!(asked(&windows), (Ok(()), Rule::Present, 0));
    assert_eq!(wall(&windows).lines().len(), 1);
    // Another build has another folder, and the same rule lets its guests in.
    let next = std::env::temp_dir().join("next").join("baylee-party.exe");
    let next = Firewall::with(next, Arc::new(windows.clone()));
    assert_eq!(next.rule(Some(HOME)), Rule::Present);
    // Until it is taken away.
    assert!(next.allowed());
    assert_eq!(next.forget(), Ok(()));
    assert!(!next.allowed() && wall(&windows).rule(None) == Rule::Missing);
    assert_eq!((next.forget(), windows.questions()), (Ok(()), 2));
}

#[test]
fn two_rules_of_two_yeses_count_as_one_and_go_together() {
    // Two windows of the client were open, and both asked.
    let windows = Windows::new([Answer::Yes, Answer::Yes]);
    let one = wall(&windows);
    assert_eq!(one.allow(), Ok(()));
    let twice = windows
        .state()
        .rules
        .as_ref()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    windows.state().rules.as_mut().unwrap().push(twice);
    assert_eq!(asked(&windows), (Ok(()), Rule::Present, 0));
    assert_eq!((one.forget(), one.allowed()), (Ok(()), false));
}

#[test]
fn without_a_yes_that_works_nobody_is_said_to_come_through() {
    for (answer, why) in [
        (Answer::No, Unchanged::Refused),
        (Answer::NeverStarts, Unchanged::Failed),
        (Answer::Fails, Unchanged::Failed),
        (Answer::Hangs, Unchanged::Failed),
        (Answer::ChangesNothing, Unchanged::Failed),
    ] {
        let windows = Windows::new([answer, Answer::Yes]);
        assert_eq!(asked(&windows), (Err(why), Rule::Missing, 1), "{answer:?}");
        // And the next yes repairs it.
        assert_eq!(asked(&windows), (Ok(()), Rule::Present, 1), "{answer:?}");
        // Taking it away needs a yes that works too, and says so without one.
        windows.state().answers = [answer].into();
        assert_eq!(wall(&windows).forget(), Err(why), "{answer:?}");
        assert!(wall(&windows).allowed());
    }
}

#[test]
fn windows_own_question_closed_needs_two_yeses() {
    let windows = Windows::new([Answer::No, Answer::Yes, Answer::No, Answer::Yes]);
    windows.own_question_closed(&program());
    assert_eq!(wall(&windows).rule(None), Rule::Blocked);
    let refused = Err(Unchanged::Refused);
    assert_eq!(asked(&windows), (refused, Rule::Blocked, 1));
    // The first yes takes the rule against us away, the no keeps ours out.
    assert_eq!(asked(&windows), (refused, Rule::Missing, 2));
    assert_eq!(asked(&windows), (Ok(()), Rule::Present, 1));
    // It wins over ours, and then one yes is enough.
    windows.own_question_closed(&program());
    assert_eq!(wall(&windows).rule(Some(HOME)), Rule::Blocked);
    windows.state().answers = [Answer::Yes].into();
    assert_eq!(asked(&windows), (Ok(()), Rule::Present, 1));
}

#[test]
fn our_rule_changed_by_hand_is_made_anew() {
    let windows = Windows::new([Answer::Yes; 3]);
    wall(&windows).allow().unwrap();
    for rule in windows.state().rules.as_mut().unwrap() {
        *rule = rule.replace("Action=Allow", "Action=Block");
    }
    // It is switched to block and has our name: it does not count as ours, and it
    // keeps everybody from the port.
    assert_eq!(wall(&windows).rule(None), Rule::Barred);
    for rule in windows.state().rules.as_mut().unwrap() {
        *rule = rule.replace("Action=Block", "Action=Allow");
        *rule = rule.replace("Active=TRUE", "Active=FALSE");
    }
    assert_eq!(wall(&windows).rule(None), Rule::Missing);
    assert_eq!(asked(&windows), (Ok(()), Rule::Present, 2));
}

#[test]
fn what_a_person_set_up_is_not_asked_about() {
    let windows = Windows::new([Answer::Yes; 4]);
    wall(&windows).allow().unwrap();
    let bar = format!("v2.32|Action=Block|Active=TRUE|Dir=In|Protocol=6|LPort={PORT}|Name=Mine|");
    windows.state().rules.as_mut().unwrap().push(bar);
    assert_eq!(asked(&windows), (Err(Unchanged::Failed), Rule::Barred, 0));
    windows.state().rules.as_mut().unwrap().pop();
    windows.state().shut = true;
    assert_eq!(wall(&windows).rule(Some(HOME)), Rule::Shut);
    windows.state().shut = false;
    assert_eq!(wall(&windows).rule(Some(HOME)), Rule::Present);
}

#[test]
fn only_a_private_network_is_said_to_let_guests_in() {
    let windows = Windows::new([Answer::Yes]);
    let cafe = Ipv4Addr::new(10, 0, 0, 7);
    let firewall = wall(&windows);
    firewall.allow().unwrap();
    windows.state().networks = Some(vec![(HOME, true), (cafe, false)]);
    assert_eq!(firewall.rule(None), Rule::Present);
    assert_eq!(firewall.rule(Some(HOME)), Rule::Present);
    assert_eq!(firewall.rule(Some(cafe)), Rule::NotPrivate);
    // One that Windows does not name is none that it counts as private.
    assert_eq!(firewall.rule(Some(Ipv4Addr::LOCALHOST)), Rule::NotPrivate);
    windows.state().networks = Some(vec![(cafe, false)]);
    assert_eq!(firewall.rule(None), Rule::NotPrivate);
    // Without any network the firewall is not what is wrong.
    windows.state().networks = Some(Vec::new());
    assert_eq!(firewall.rule(None), Rule::Present);
}

#[test]
fn what_windows_does_not_say_is_not_taken_for_a_yes() {
    let windows = Windows::new([Answer::Yes, Answer::Yes]);
    let firewall = wall(&windows);
    firewall.allow().unwrap();
    windows.state().networks = None;
    assert_eq!(firewall.rule(None), Rule::Unknown);
    windows.state().networks = Some(vec![(HOME, true)]);
    windows.state().rules = None;
    assert_eq!(firewall.rule(Some(HOME)), Rule::Unknown);
    // Nor is the player asked for something that nobody could check.
    assert_eq!(firewall.allow(), Err(Unchanged::Failed));
    assert_eq!(firewall.forget(), Err(Unchanged::Failed));
    assert_eq!((firewall.allowed(), windows.questions()), (true, 1));
}

#[test]
fn a_folder_that_does_not_fit_between_quotes_asks_nothing() {
    let windows = Windows::new([Answer::Yes]);
    for path in ["baylee-party.exe", "/a\" dir=out/baylee-party.exe"] {
        let firewall = Firewall::with(PathBuf::from(path), Arc::new(windows.clone()));
        assert_eq!(firewall.allow(), Err(Unchanged::Failed));
    }
    assert_eq!(windows.questions(), 0);
}

#[test]
fn another_system_asks_nothing() {
    if cfg!(not(windows)) {
        let firewall = Firewall::of(program());
        assert_eq!(firewall.rule(None), Rule::NotNeeded);
        assert_eq!((firewall.allow(), firewall.forget()), (Ok(()), Ok(())));
        assert!(!firewall.allowed() && firewall.lines().is_empty());
    }
}
