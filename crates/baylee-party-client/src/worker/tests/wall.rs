//! A host on Windows, whose answers to Windows the test plays: a party opens after a yes
//! that worked and never without one, and its host reads what keeps guests out.

use super::{Evening, behind, code, come_in, inside, until};
use crate::page::{Firewall, InTheWay, Page, Question, Standing, Way};
use crate::worker::rule_of;
use crate::worker::wall::Watch;
use crate::{Lan, Permission, Permitted, Press};
use baylee_party_firewall::played::{Answer, HOME, Windows, program};
use baylee_party_firewall::{self as wall, Rule};
use baylee_party_wire::host::Order;
use std::net::Ipv4Addr;
use std::sync::Arc;

fn firewall(windows: &Windows) -> wall::Firewall {
    wall::Firewall::with(program(), Arc::new(windows.clone()))
}

fn hosted(windows: &Windows) -> Evening {
    behind(Some(firewall(windows)))
}

/// Waits for this sentence.
async fn reads(host: &mut Lan, rule: InTheWay, question: Question) {
    let page = Page::Firewall(Firewall { rule, question });
    until(host, &format!("{page:?}"), |now| *now == page).await;
}

/// Waits until the open party says that this keeps guests out.
async fn says(host: &mut Lan, wall: Option<InTheWay>) {
    let door = |page: &Page| inside(page)?.door.clone();
    let so = |page: &Page| door(page).is_some_and(|door| door.wall == wall);
    until(host, &format!("{wall:?}"), so).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_party_opens_after_a_yes_that_worked_and_never_without_one() {
    use {InTheWay::Missing, Question::No};
    let bad = [
        Answer::No,
        Answer::NeverStarts,
        Answer::Fails,
        Answer::Hangs,
        Answer::ChangesNothing,
    ];
    let windows = Windows::new(bad);
    let mut evening = hosted(&windows);
    reads(&mut evening.host, Missing, Question::NotYet).await;
    // Nothing else presses it.
    evening.host.press(Press::Again);
    for (asked, answer) in bad.iter().enumerate() {
        assert_eq!(windows.questions(), asked);
        evening.host.press(Press::Allow);
        let host = &mut evening.host;
        // The same page comes before and after: first the question has to be asked.
        while windows.questions() == asked {
            tokio::task::yield_now().await;
        }
        host.poll();
        reads(host, Missing, No).await;
        // The program was not even started.
        assert!(evening.told.try_recv().is_err(), "open after {answer:?}");
    }
    windows.state().answers = [Answer::Yes].into();
    evening.host.press(Press::Allow);
    evening.opens().await;
    says(&mut evening.host, None).await;
    assert_eq!(windows.questions(), bad.len() + 1);
    evening.ends().await;

    // The next party finds the rule and asks nothing.
    let mut evening = hosted(&windows);
    evening.opens().await;
    assert_eq!(windows.questions(), bad.len() + 1);
    evening.ends().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn windows_own_question_closed_is_said_and_two_yeses_repair_it() {
    let windows = Windows::new([Answer::Yes, Answer::No, Answer::Yes]);
    windows.own_question_closed(&program());
    let mut evening = hosted(&windows);
    reads(&mut evening.host, InTheWay::Blocked, Question::NotYet).await;
    // Yes to the first, no to the second: the rule against us is gone, ours not there.
    evening.host.press(Press::Allow);
    reads(&mut evening.host, InTheWay::Missing, Question::No).await;
    assert!(evening.told.try_recv().is_err());
    evening.host.press(Press::Allow);
    evening.opens().await;
    assert_eq!(windows.questions(), 3);
    evening.ends().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_player_changes_elsewhere_is_looked_at_again_without_a_question() {
    let windows = Windows::new([Answer::Yes]);
    firewall(&windows).allow().unwrap();
    windows.state().networks = Some(vec![(HOME, false)]);
    let mut evening = hosted(&windows);
    let host = &mut evening.host;
    reads(host, InTheWay::NotPrivate, Question::NotYet).await;
    // There is nothing to allow, and pressing it asks nothing.
    host.press(Press::Allow);
    windows.state().shut = true;
    host.press(Press::Again);
    reads(host, InTheWay::Shut, Question::NotYet).await;
    windows.state().networks = None;
    host.press(Press::Again);
    reads(host, InTheWay::Unknown, Question::NotYet).await;
    assert!(evening.told.try_recv().is_err());
    windows.state().shut = false;
    windows.state().networks = Some(vec![(HOME, true)]);
    evening.host.press(Press::Again);
    evening.opens().await;
    assert_eq!(windows.questions(), 1);
    evening.ends().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_reads_what_keeps_guests_out_while_the_party_is_open() {
    let windows = Windows::new([Answer::Yes, Answer::Yes]);
    let firewall = firewall(&windows);
    firewall.allow().unwrap();
    let mut evening = hosted(&windows);
    evening.opens().await;
    let host = &mut evening.host;
    says(host, None).await;
    // Somebody takes our rule away.
    firewall.forget().unwrap();
    says(host, Some(InTheWay::Missing)).await;
    windows.own_question_closed(&program());
    says(host, Some(InTheWay::Blocked)).await;
    windows.state().networks = Some(vec![(HOME, false)]);
    says(host, Some(InTheWay::NotPrivate)).await;
    windows.state().networks = Some(vec![(HOME, true)]);
    windows.state().answers = [Answer::Yes, Answer::Yes].into();
    firewall.allow().unwrap();
    says(host, None).await;
    evening.ends().await;
}

fn way(page: &Page) -> Option<Way> {
    Some(inside(page)?.door.as_ref()?.way.clone())
}

/// Opens this table, after which the program has done all it was told before.
async fn with_table(host: &mut Lan, number: usize) {
    host.press(Press::Order(Order::OpenTable { chairs: 2 }));
    until(host, "the table", |page| {
        inside(page).is_some_and(|now| now.party.tables.len() == number && !now.waiting)
    })
    .await;
}

/// What a guest who asks finds, whatever the host's page says.
fn finds(standing: Standing) -> impl Fn(&Page) -> bool {
    move |page| matches!(page, Page::Answered(now) if now.standing == standing)
}

/// The guests of these tests are on this computer, where no firewall stands. So they do
/// what one would who gets past it: by a rule for the program, or with the firewall off.
#[tokio::test(flavor = "multi_thread")]
async fn nobody_gets_past_a_wall_the_host_reads_of() {
    let windows = Windows::new([Answer::Yes]);
    firewall(&windows).allow().unwrap();
    let mut evening = hosted(&windows);
    evening.opens().await;
    let before = code(evening.host.page()).unwrap();
    let mut mira = Lan::knock(evening.address.to_string());
    until(&mut mira, "an open door", finds(Standing::Open)).await;

    windows.state().networks = Some(vec![(HOME, false)]);
    says(&mut evening.host, Some(InTheWay::NotPrivate)).await;
    assert_eq!(way(evening.host.page()), Some(Way::Locked));
    mira.press(come_in("Mira", &before));
    until(&mut mira, "a locked door", finds(Standing::Locked)).await;
    assert!(inside(mira.page()).is_none());

    // It opens again by itself, with another code.
    windows.state().networks = Some(vec![(HOME, true)]);
    says(&mut evening.host, None).await;
    until(&mut evening.host, "a new code", |page| {
        code(page).is_some_and(|new| new != before)
    })
    .await;
    mira.press(Press::Again);
    until(&mut mira, "an open door", finds(Standing::Open)).await;
    mira.press(come_in("Mira", &code(evening.host.page()).unwrap()));
    until(&mut mira, "the room", |page| inside(page).is_some()).await;
    evening.ends().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_door_the_host_locked_stays_locked_when_the_wall_is_gone() {
    let windows = Windows::new([Answer::Yes]);
    firewall(&windows).allow().unwrap();
    let mut evening = hosted(&windows);
    evening.opens().await;
    let host = &mut evening.host;
    let wall = |there: bool| windows.state().networks = Some(vec![(HOME, !there)]);
    let locked = Some(Way::Locked);
    let mut tables = 0;
    // They lock it before the wall is there, and behind it.
    for before in [true, false] {
        if before {
            host.press(Press::Order(Order::Lock));
            until(host, "the lock", |page| way(page) == locked).await;
        }
        wall(true);
        says(host, Some(InTheWay::NotPrivate)).await;
        assert_eq!(way(host.page()), locked);
        if !before {
            host.press(Press::Order(Order::Lock));
        }
        tables += 1;
        with_table(host, tables).await;
        wall(false);
        says(host, None).await;
        tables += 1;
        with_table(host, tables).await;
        assert_eq!(way(host.page()), locked, "locked before the wall: {before}");
        host.press(Press::Order(Order::Unlock));
        until(host, "a code", |page| code(page).is_some()).await;
    }
    evening.ends().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_door_opened_behind_a_wall_opens_when_the_wall_is_gone() {
    let windows = Windows::new([Answer::Yes]);
    firewall(&windows).allow().unwrap();
    let mut evening = hosted(&windows);
    evening.opens().await;
    let address = evening.address.to_string();
    let host = &mut evening.host;
    let locked = Some(Way::Locked);
    for (tables, order) in [(1, Order::Unlock), (2, Order::NewCode)] {
        host.press(Press::Order(Order::Lock));
        until(host, "the lock", |page| way(page) == locked).await;
        windows.state().shut = true;
        says(host, Some(InTheWay::Shut)).await;
        host.press(Press::Order(order));
        with_table(host, tables).await;
        assert_eq!(way(host.page()), locked);
        let mut guest = Lan::knock(address.clone());
        until(&mut guest, "a locked door", finds(Standing::Locked)).await;
        windows.state().shut = false;
        until(host, "a code", |page| code(page).is_some()).await;
    }
    evening.ends().await;
}

#[tokio::test]
async fn a_party_that_moves_is_looked_at_where_it_is() {
    let windows = Windows::new([Answer::Yes]);
    let cafe = Ipv4Addr::new(10, 0, 0, 7);
    windows.state().networks = Some(vec![(HOME, true), (cafe, false)]);
    let firewall = firewall(&windows);
    firewall.allow().unwrap();
    let mut watch = Watch::new(Some(firewall.clone()));
    // Until the first look nobody says that guests come in.
    assert!(!watch.knows());
    watch.next().await;
    assert!(watch.knows() && watch.wall().is_none());
    watch.at(Some(cafe));
    assert!(!watch.knows());
    watch.next().await;
    assert_eq!(watch.wall(), Some(InTheWay::NotPrivate));
    watch.at(Some(HOME));
    watch.next().await;
    assert!(watch.knows() && watch.wall().is_none());
    assert_eq!(firewall.rule(Some(HOME)), Rule::Present);
    // Where nothing stands in the way, nothing is looked at.
    assert!(Watch::new(None).knows());
}

#[test]
fn the_switch_takes_the_rule_away_after_a_yes_and_stays_on_after_a_no() {
    let windows = Windows::new([Answer::Yes, Answer::No, Answer::Yes]);
    let firewall = firewall(&windows);
    let look = |forget| rule_of(firewall.clone(), forget);
    let settled = |switch: &mut Permission| {
        while !switch.poll() {
            std::thread::yield_now();
        }
        switch.state()
    };
    let mut switch = Permission::of(look(false));
    assert_eq!(switch.state(), Permitted::Looking);
    assert_eq!(settled(&mut switch), Permitted::No);
    firewall.allow().unwrap();
    let mut switch = Permission::of(look(false));
    assert_eq!(settled(&mut switch), Permitted::Yes);
    for after in [Permitted::Yes, Permitted::No] {
        switch.ask(look(true));
        assert_eq!(switch.state(), Permitted::Asking);
        assert_eq!(settled(&mut switch), after);
    }
    assert!(!switch.poll() && windows.questions() == 3);
    assert_eq!(Permission::of(None).state(), Permitted::NoSwitch);
}
