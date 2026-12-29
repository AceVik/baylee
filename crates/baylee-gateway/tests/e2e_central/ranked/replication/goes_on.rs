//! What a ranked match across gateways is to do when a host does not come back
//! (`cargo dev central integration --goes-on`): the remaining host is to carry
//! on alone. **Written ahead of Central's change and not yet run against it**;
//! until then the one-host cases are expected to fail.
use super::super::super::Scenario;
use super::across::{Match, begin, offer};
use super::{
    AccountStore, DatabaseConnection, Fixture, Outcome, Runtime, SeatStatus, Served, authority,
    receipts,
};
use baylee_account::ranked::replica::Phase;
use baylee_engine::choice::PlayerAction;
use std::time::{Duration, Instant};

/// Longer than the five minutes after which a match is given up today.
const WINDOW: Duration = Duration::from_secs(480);

fn saw(what: &str) {
    println!("SAW {what}");
}

/// Offers `action` as the client does until the certified head has moved: the
/// same request while it is not taken, a new one once Central refuses it.
fn carried(table: &Match, seat: usize, from: &SeatStatus, action: &PlayerAction) -> SeatStatus {
    let until = Instant::now() + WINDOW;
    let next = from.head.position + 1;
    let mut request = authority::intent(from, action);
    let mut taken = false;
    let mut said = String::new();
    loop {
        let status = authority::status(&table.players[seat], table.id());
        if status.head.position == next {
            saw(&format!(
                "carried to position {next}, phase {:?}",
                status.phase
            ));
            return status;
        }
        assert_eq!(status.head, from.head);
        assert!(
            !matches!(status.phase, Phase::Disputed | Phase::Void),
            "the match ended as {:?}",
            status.phase
        );
        if !taken {
            let (position, words) = offer(&table.players[seat], &request);
            taken = position.is_some();
            if words.starts_with("refused") {
                request = authority::intent(&status, action);
            }
            if words != said {
                saw(&words);
                said = words;
            }
        }
        assert!(
            Instant::now() < until,
            "no move in {} s, phase {:?}",
            WINDOW.as_secs(),
            status.phase
        );
        std::thread::sleep(Duration::from_secs(3));
    }
}

/// Sits on whichever host leads now and passes for whoever is asked.
fn passes(table: &mut Match, f: &Fixture<'_>, route: &SeatStatus) -> SeatStatus {
    table.primary = table
        .hosts
        .iter()
        .position(|h| h.registered.id == route.host_id)
        .expect("one of the two leads");
    let (live, views) = table.sit(f, route);
    let passer = Match::asked_seat(&views);
    let next = carried(table, passer, route, &PlayerAction::PassPriority);
    drop(live);
    table.passed_once(f, &next, passer);
    next
}

/// A decision open at the table, then `lost` of its hosts gone and a move
/// offered for that decision.
fn one_is_lost(f: &Fixture<'_>, leader: bool) -> (Match, SeatStatus, usize) {
    let (mut table, route, live) = begin(f);
    drop(live);
    let (live, views) = table.sit(f, &route);
    let lost = if leader {
        table.primary
    } else {
        1 - table.primary
    };
    table.hosts[lost].crash_gateway();
    drop(live);
    let passer = Match::asked_seat(&views);
    let next = carried(&table, passer, &route, &PlayerAction::PassPriority);
    assert_ne!(next.host_id, table.hosts[lost].registered.id);
    table.primary = table
        .hosts
        .iter()
        .position(|h| h.registered.id == next.host_id)
        .expect("one of the two leads");
    table.passed_once(f, &next, passer);
    (table, next, lost)
}

fn standby_gone(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (mut table, route, _) = one_is_lost(&f, false);
    let route = passes(&mut table, &f, &route);
    table.finish(&f, route);
}

fn leader_gone(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (mut table, route, lost) = one_is_lost(&f, true);
    let route = passes(&mut table, &f, &route);
    table.primary = 1 - lost;
    table.finish(&f, route);
}

fn lost_host_back(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (mut table, route, lost) = one_is_lost(&f, true);
    let route = passes(&mut table, &f, &route);
    table.hosts[lost].restarts_gateway();
    std::thread::sleep(Duration::from_secs(60));
    let back = authority::status(&table.players[0], table.id());
    assert_eq!(back.head, route.head, "the returning host changes nothing");
    assert_ne!(back.phase, Phase::Disputed);
    saw(&format!("lost host back: phase {:?}", back.phase));
    let route = passes(&mut table, &f, &back);
    table.finish(&f, route);
}

fn both_gone(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (mut table, route, live) = begin(&f);
    drop(live);
    table.hosts[0].crash_gateway();
    table.hosts[1].crash_gateway();
    let pass = authority::intent(&route, &PlayerAction::PassPriority);
    saw(&offer(&table.players[0], &pass).1);
    let until = Instant::now() + WINDOW;
    loop {
        let status = authority::status(&table.players[0], table.id());
        assert_eq!(status.head.position, route.head.position);
        if status.phase == Phase::Void {
            break;
        }
        assert!(Instant::now() < until, "still {:?}", status.phase);
        std::thread::sleep(Duration::from_secs(5));
    }
    saw("no host left: the match is void");
}

/// Neither home gateway hosts the match; one goes and its player plays on.
fn home_gone(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (mut table, route, live) = begin(&f);
    drop(live);
    table.homes[0].gateway.crash();
    let route = passes(&mut table, &f, &route);
    // The player whose home is gone ends it.
    let route = carried(&table, 0, &route, &PlayerAction::Concede);
    assert_eq!(route.phase, Phase::Finished);
    let outcome = if table.assignments[0].seat == 0 {
        Outcome::SecondWins
    } else {
        Outcome::FirstWins
    };
    receipts::settled(f.served, &table.players, &table.assignments, outcome);
    saw("one home gateway gone throughout: finished and rated for both");
}

macro_rules! scenarios {
    ($($name:ident, $database:literal, $run:ident;)*) => {$(
        #[test]
        #[ignore = "run by `cargo dev central integration --goes-on`"]
        fn $name() {
            super::super::super::integration(Scenario::Across($database, $run));
        }
    )*};
}

scenarios! {
    a_standby_gone_for_good_leaves_the_leader_to_carry_on, "central_goes_on_a_test", standby_gone;
    a_leader_gone_for_good_leaves_the_standby_to_carry_on, "central_goes_on_b_test", leader_gone;
    a_lost_host_that_returns_after_moves_changes_nothing, "central_goes_on_c_test", lost_host_back;
    a_match_that_loses_both_hosts_is_void, "central_goes_on_d_test", both_gone;
    a_home_gateway_that_is_not_a_host_is_not_missed, "central_goes_on_e_test", home_gone;
}
