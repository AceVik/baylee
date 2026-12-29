//! The joint test's cases of two hosts that vote differently, of Central's own
//! gateway going on alone, and second runs of the reworked rules' cases.
//!
//! A wrong vote is made without a hook in the product: the engine of one host
//! is stopped, the other votes, and the test attests with the stopped host's
//! credential something else.
use super::super::super::Scenario;
use super::across::{Match, begin_beside, entries};
use super::goes_on::{
    Loss, central_thrice, clocks, ends, killed, name, passes, players_leader, said_stretches, saw,
    signal, stay, stretches, three_stops, timeline,
};
use super::{
    AccountStore, DatabaseConnection, Fixture, PlayerAction, Runtime, Served, authority, witnesses,
};
use baylee_account::{
    CentralHttp,
    ranked::{
        self,
        replica::{self, Head, Phase, SeatStatus},
    },
    sdk,
};
use sea_orm::{ConnectionTrait as _, DbBackend, Statement};
use std::time::{Duration, Instant};
use uuid::Uuid;

/// The host of neither player, and the one that belongs to the second player.
const KEPT: usize = 0;
const PLAYERS: usize = 1;

/// The match on a host of neither player (`official`: Central's own) and one
/// of a player's, led by the player's if `players_leads`.
fn mixed(f: &Fixture<'_>, official: bool, players_leads: bool) -> (Match, SeatStatus) {
    let entered = entries(f);
    let _host = f.register("across_host_one");
    let (mut table, route, live) = begin_beside(
        f,
        entered,
        ["across_host_one", "across_two"],
        official.then_some(KEPT),
    );
    drop(live);
    assert_eq!(table.primary, KEPT, "a host of neither player leads");
    if !players_leads {
        return (table, route);
    }
    // The kept host is away long enough for the player's to take the lead,
    // and comes back to be the second.
    let loss = Loss::now();
    let players_host = table.hosts[PLAYERS].registered.id;
    killed(&mut table, KEPT);
    timeline(&table, loss, Duration::from_secs(200), |status| {
        status.host_id == players_host
    });
    table.hosts[KEPT].restarts_gateway();
    saw(&format!("t+{:.0} s: the kept host is back", loss.after()));
    let both = timeline(&table, loss, Duration::from_secs(240), |status| {
        status.phase == Phase::Playing
    });
    let next = passes(&mut table, f, &both);
    witnesses::quorum(
        f.rt,
        f.db,
        &next,
        [table.hosts[0].registered.id, table.hosts[1].registered.id],
    );
    assert_eq!(next.host_id, players_host, "the player's host leads");
    saw("both voted the same, and the player's host leads");
    let route = authority::status(&table.players[0], table.id());
    (table, route)
}

fn attest(f: &Fixture<'_>, table: &Match, route: &SeatStatus, head: Head) -> Result<(), String> {
    let request = ranked::HostRequest::Replicate {
        request: replica::HostRequest::Attest {
            fence: route.fence,
            head,
            state: [0xee; 32],
            accepted: true,
            awaited: 1,
            decisions: [Some(1), None],
            terminal: None,
        },
    };
    let http = CentralHttp::new(f.served.endpoint.clone());
    sdk::ranked::host(&http, &table.hosts[PLAYERS].registered.token, request)
        .map(drop)
        .map_err(|refused| format!("{refused:?}"))
}

/// The position and chain the kept host has voted on, once it has.
fn kept_vote(f: &Fixture<'_>, table: &Match, route: &SeatStatus, position: u64) -> Head {
    let query = Statement::from_sql_and_values(
        DbBackend::Postgres,
        "SELECT chain FROM central_identity.ranked_witnesses
         WHERE match_id=$1 AND host_id=$2 AND generation=$3 AND position=$4",
        [
            Uuid::from_bytes(table.id()).into(),
            Uuid::from_bytes(table.hosts[KEPT].registered.id).into(),
            i64::try_from(route.fence.generation).unwrap().into(),
            i64::try_from(position).unwrap().into(),
        ],
    );
    let until = Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(row) = f.rt.block_on(f.db.query_one_raw(query.clone())).unwrap() {
            let chain: Vec<u8> = row.try_get("", "chain").unwrap();
            return Head {
                position,
                chain: chain.try_into().unwrap(),
            };
        }
        assert!(Instant::now() < until, "the kept host did not vote");
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// The stops Central wrote down for a disagreement: who, why, against whom.
fn said_stops(f: &Fixture<'_>, table: &Match) {
    let query = Statement::from_sql_and_values(
        DbBackend::Postgres,
        "SELECT host_id, cause::text AS cause, against_id
         FROM central_identity.ranked_stops WHERE match_id=$1 ORDER BY stopped_at",
        [Uuid::from_bytes(table.id()).into()],
    );
    let rows = f.rt.block_on(f.db.query_all_raw(query)).unwrap();
    let written: Vec<_> = rows
        .iter()
        .map(|row| {
            let host = row.try_get::<Uuid>("", "host_id").unwrap();
            let against = row.try_get::<Option<Uuid>>("", "against_id").unwrap();
            (
                name(table, host.into_bytes()),
                row.try_get::<String>("", "cause").unwrap(),
                against.map(|id| name(table, id.into_bytes())),
            )
        })
        .collect();
    saw(&format!("record: stops (host, cause, against) {written:?}"));
}

/// The kept host is Central's own if `rated`, else a third party's; the
/// player's host votes something else on one input. With Central's own the
/// match goes on with it and is rated, else it is disputed and ends unrated.
fn disagreement(f: &Fixture<'_>, rated: bool, players_leads: bool) {
    let (mut table, route) = mixed(f, rated, players_leads);
    saw(&format!(
        "kept host {}, the player's host is {}",
        if rated {
            "Central's own"
        } else {
            "a third party's"
        },
        if players_leads {
            "leading"
        } else {
            "the second"
        }
    ));
    let was = table.primary;
    table.primary = usize::from(players_leads);
    let (live, views) = table.sit(f, &route);
    table.primary = was;
    let passer = Match::asked_seat(&views);
    let engines = table.hosts[PLAYERS].engines();
    assert!(!engines.is_empty(), "the player's host runs an engine");
    signal(&engines, "-STOP");
    clocks(&table, "before the move");
    let loss = Loss::now();
    let request = authority::intent(&route, &PlayerAction::PassPriority);
    let next = route.head.position + 1;
    saw(&format!(
        "t+0 s: the player's host's engine frozen; move offered: {}",
        super::across::offer(&table.players[passer], &request).1
    ));
    let head = kept_vote(f, &table, &route, next);
    let answer = attest(f, &table, &route, head);
    saw(&format!(
        "t+{:.0} s: the wrong vote for position {next}: {answer:?}",
        loss.after()
    ));
    for pid in &engines {
        let _ = std::process::Command::new("kill")
            .args(["-CONT", &pid.to_string()])
            .status();
    }
    drop(live);
    if rated {
        goes_on(f, table, route, &request, passer, loss);
    } else {
        ends_void(f, &table, &route, loss);
    }
}

fn goes_on(
    f: &Fixture<'_>,
    mut table: Match,
    before: SeatStatus,
    request: &replica::SeatRequest,
    passer: usize,
    loss: Loss,
) {
    let kept = table.hosts[KEPT].registered.id;
    let next = before.head.position + 1;
    let after = timeline(&table, loss, Duration::from_secs(200), |status| {
        stay(&table, status);
        assert_ne!(status.phase, Phase::Void, "a case that should be rated");
        status.head.position == next && status.phase == Phase::Playing
    });
    assert_eq!(after.host_id, kept, "Central's own leads");
    assert_eq!(table.rows(f, request), 1);
    said_stops(f, &table);
    let open = stretches(&table, f);
    let open = open.last().expect("Central recorded the stretch");
    assert_eq!((open.host, open.until), (kept, None));
    clocks(&table, "once certified");
    // The dropped host stays out: another vote of its is refused, and a minute
    // later the match is still on one host.
    let refused = attest(f, &table, &after, after.head);
    saw(&format!("the dropped host attests again: {refused:?}"));
    assert!(refused.is_err());
    let until = Instant::now() + Duration::from_secs(60);
    while Instant::now() < until {
        let status = authority::status(&table.players[0], table.id());
        stay(&table, &status);
        assert_eq!(status.phase, Phase::Playing);
        assert!(stretches(&table, f).iter().any(|s| s.until.is_none()));
        std::thread::sleep(Duration::from_secs(5));
    }
    table.primary = KEPT;
    table.passed_once(f, &after, passer);
    let route = passes(&mut table, f, &after);
    said_stretches(&table, f, loss);
    ends(table, f, route);
}

fn ends_void(f: &Fixture<'_>, table: &Match, before: &SeatStatus, loss: Loss) {
    let mut disputed = false;
    let end = {
        let until = Instant::now() + Duration::from_secs(420);
        let mut last = String::new();
        loop {
            let status = authority::status(&table.players[0], table.id());
            let now = format!(
                "phase {:?}, generation {}, position {}",
                status.phase, status.fence.generation, status.head.position
            );
            if now != last {
                saw(&format!("t+{:.0} s: {now}", loss.after()));
                if status.phase != Phase::Void {
                    clocks(table, "now");
                }
                last = now;
            }
            disputed |= status.phase == Phase::Disputed;
            assert_eq!(status.head, before.head, "nothing more is certified");
            assert_ne!(status.phase, Phase::Finished, "a case that should be void");
            if status.phase == Phase::Void {
                break status;
            }
            assert_ne!(status.phase, Phase::Playing, "nobody is believed");
            assert!(Instant::now() < until, "still {last}");
            std::thread::sleep(Duration::from_secs(1));
        }
    };
    saw(&format!(
        "t+{:.0} s: void at position {}; the phase was disputed: {disputed}",
        loss.after(),
        end.head.position
    ));
    said_stops(f, table);
    assert!(stretches(table, f).is_empty(), "no host was left to decide");
    witnesses::receipts(f.rt, f.db, table.id(), 0);
    saw("no receipts at Central");
}

/// Central's own gateway goes on alone beside a player's host that is lost,
/// although the other player's host would not.
fn official_alone(f: &Fixture<'_>) {
    let (mut table, route) = mixed(f, true, false);
    let loss = Loss::now();
    killed(&mut table, PLAYERS);
    let alone = timeline(&table, loss, Duration::from_secs(200), |status| {
        stay(&table, status);
        status.phase == Phase::Playing && stretches(&table, f).iter().any(|s| s.until.is_none())
    });
    assert_eq!(alone.head, route.head);
    let next = passes(&mut table, f, &alone);
    said_stretches(&table, f, loss);
    ends(table, f, next);
}

macro_rules! run {
    ($name:ident, |$f:ident| $body:expr) => {
        fn $name(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
            let $f = Fixture {
                rt,
                served,
                store,
                db,
            };
            $body;
        }
    };
}
run!(rated_second, |f| disagreement(&f, true, false));
run!(rated_leader, |f| disagreement(&f, true, true));
run!(void_second, |f| disagreement(&f, false, false));
run!(void_leader, |f| disagreement(&f, false, true));
run!(official, |f| official_alone(&f));

macro_rules! scenarios {
    ($($name:ident, $database:literal, $run:ident;)*) => {$(
        #[test]
        #[ignore = "run by `cargo dev central integration --more`"]
        fn $name() {
            super::super::super::integration(Scenario::Across($database, $run));
        }
    )*};
}

scenarios! {
    disagreement_rated_players_host_second_1, "central_more_a_test", rated_second;
    disagreement_rated_players_host_second_2, "central_more_b_test", rated_second;
    disagreement_rated_players_host_leading_1, "central_more_c_test", rated_leader;
    disagreement_rated_players_host_leading_2, "central_more_d_test", rated_leader;
    disagreement_void_players_host_second_1, "central_more_e_test", void_second;
    disagreement_void_players_host_second_2, "central_more_f_test", void_second;
    disagreement_void_players_host_leading_1, "central_more_g_test", void_leader;
    disagreement_void_players_host_leading_2, "central_more_h_test", void_leader;
    centrals_own_goes_on_beside_a_lost_players_host, "central_more_i_test", official;
    players_leader_again_2, "central_more_j_test", players_leader;
    players_leader_again_3, "central_more_k_test", players_leader;
    three_stops_again_2, "central_more_l_test", three_stops;
    three_stops_again_3, "central_more_m_test", three_stops;
    central_thrice_again_2, "central_more_n_test", central_thrice;
    central_thrice_again_3, "central_more_o_test", central_thrice;
}
