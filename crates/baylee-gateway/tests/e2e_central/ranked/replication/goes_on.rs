//! A ranked match across gateways when a host is lost and does not come back
//! in time (`cargo dev central integration --goes-on`): Central lets the host
//! that is left confirm by itself (baylee-central `docs/ranked.md` §"When one
//! host stays away"). Every scenario says what it saw and when, in seconds
//! from the loss.
use super::super::super::Scenario;
use super::across::{Match, anew, begin, begin_on, entries, offer, under};
use super::{
    AccountStore, DatabaseConnection, Fixture, Outcome, Runtime, SeatStatus, Served, authority,
    receipts, witnesses,
};
use baylee_account::ranked::replica::{Phase, SeatRequest};
use baylee_engine::choice::PlayerAction;
use sea_orm::{ConnectionTrait as _, DbBackend, Statement};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub(super) fn saw(what: &str) {
    let thread = std::thread::current();
    let case = thread.name().and_then(|n| n.rsplit("::").next());
    println!("SAW [{}] {what}", case.unwrap_or("?"));
}

/// When a host was lost, on this process's clock and on the database's.
#[derive(Clone, Copy)]
pub(super) struct Loss {
    at: Instant,
    epoch: f64,
}

impl Loss {
    pub(super) fn now() -> Self {
        Self {
            at: Instant::now(),
            epoch: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs_f64(),
        }
    }

    pub(super) fn after(self) -> f64 {
        self.at.elapsed().as_secs_f64()
    }
}

/// One stretch on one host, as Central recorded it.
pub(super) struct Stretch {
    generation: i64,
    pub(super) host: [u8; 16],
    from: i64,
    pub(super) until: Option<i64>,
    began: f64,
}

pub(super) fn stretches(table: &Match, f: &Fixture<'_>) -> Vec<Stretch> {
    let query = Statement::from_sql_and_values(
        DbBackend::Postgres,
        "SELECT generation::int8 AS generation, host_id, from_position::int8 AS begun,
             until_position::int8 AS ended, extract(epoch FROM began_at)::float8 AS began
         FROM central_identity.ranked_alone WHERE match_id=$1 ORDER BY began_at",
        [uuid::Uuid::from_bytes(table.id()).into()],
    );
    f.rt.block_on(f.db.query_all_raw(query))
        .unwrap()
        .iter()
        .map(|row| Stretch {
            generation: row.try_get("", "generation").unwrap(),
            host: row
                .try_get::<uuid::Uuid>("", "host_id")
                .unwrap()
                .into_bytes(),
            from: row.try_get("", "begun").unwrap(),
            until: row.try_get("", "ended").unwrap(),
            began: row.try_get("", "began").unwrap(),
        })
        .collect()
}

/// The stops Central wrote down, each host's: whose, and whether for both.
fn stops(table: &Match, f: &Fixture<'_>) -> Vec<([u8; 16], bool)> {
    let query = Statement::from_sql_and_values(
        DbBackend::Postgres,
        "SELECT host_id, shared FROM central_identity.ranked_stops
         WHERE match_id=$1 ORDER BY stopped_at",
        [uuid::Uuid::from_bytes(table.id()).into()],
    );
    f.rt.block_on(f.db.query_all_raw(query))
        .unwrap()
        .iter()
        .map(|row| {
            (
                row.try_get::<uuid::Uuid>("", "host_id")
                    .unwrap()
                    .into_bytes(),
                row.try_get("", "shared").unwrap(),
            )
        })
        .collect()
}

pub(super) fn said_stretches(table: &Match, f: &Fixture<'_>, loss: Loss) {
    let written: Vec<_> = stops(table, f)
        .into_iter()
        .map(|(host, shared)| (name(table, host), shared))
        .collect();
    saw(&format!("record: stops (host, for both) {written:?}"));
    for s in stretches(table, f) {
        saw(&format!(
            "record: one host ({}) from position {} until {:?}, generation {}, begun at t+{:.0} s",
            name(table, s.host),
            s.from,
            s.until,
            s.generation,
            s.began - loss.epoch
        ));
    }
}

pub(super) fn name(table: &Match, host: [u8; 16]) -> &'static str {
    match table.hosts.iter().position(|h| h.registered.id == host) {
        Some(i) if i == table.primary => "the first leader",
        Some(_) => "the first standby",
        None => "a stranger",
    }
}

/// Both players' clocks as each of them is told.
pub(super) fn clocks(table: &Match, when: &str) -> [Option<[Option<u16>; 2]>; 2] {
    let told = table
        .players
        .each_ref()
        .map(|p| authority::status(p, table.id()).clock);
    saw(&format!(
        "clocks {when}: decision seconds {:?} / {:?}, running {:?}",
        told[0].map(|c| c.decision_secs),
        told[1].map(|c| c.decision_secs),
        told[0].map(|c| c.running)
    ));
    told.map(|c| c.map(|c| c.decision_secs))
}

/// Polls every second, saying each change, until `done`.
pub(super) fn timeline(
    table: &Match,
    loss: Loss,
    budget: Duration,
    mut done: impl FnMut(&SeatStatus) -> bool,
) -> SeatStatus {
    let until = Instant::now() + budget;
    let mut last = String::new();
    loop {
        let status = authority::status(&table.players[0], table.id());
        let now = format!(
            "phase {:?}, generation {}, position {}, led by {}",
            status.phase,
            status.fence.generation,
            status.head.position,
            name(table, status.host_id)
        );
        if now != last {
            saw(&format!("t+{:.0} s: {now}", loss.after()));
            last = now;
        }
        if done(&status) {
            return status;
        }
        assert_ne!(status.phase, Phase::Disputed, "{last}");
        assert!(
            Instant::now() < until,
            "t+{:.0} s and still {last}",
            loss.after()
        );
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// Both players' seats say they are there; with both away for a minute of play
/// the match ends unrated.
pub(super) fn stay(table: &Match, status: &SeatStatus) {
    for player in &table.players {
        let _ = player.account.replica(SeatRequest::Presence {
            fence: status.fence,
            connected: true,
        });
    }
}

/// The hosts of `table`: the one that is left leads, and passes for it go on.
fn lead(table: &Match, route: &SeatStatus) -> usize {
    table
        .hosts
        .iter()
        .position(|h| h.registered.id == route.host_id)
        .expect("one of the two leads")
}

/// A decision open, one host lost by `lose`, and at once the move for that
/// decision: kept, carried out once by the host that is left, and no time
/// charged while it waited.
fn one_is_lost(
    f: &Fixture<'_>,
    leader: bool,
    lose: impl FnOnce(&mut Match, usize),
) -> (Match, SeatStatus, usize, Loss) {
    let (mut table, route, live) = begin(f);
    drop(live);
    let (live, views) = table.sit(f, &route);
    let passer = Match::asked_seat(&views);
    let lost = if leader {
        table.primary
    } else {
        1 - table.primary
    };
    clocks(&table, "before the loss");
    let loss = Loss::now();
    lose(&mut table, lost);
    drop(live);
    let next = route.head.position + 1;
    let mut request = authority::intent(&route, &PlayerAction::PassPriority);
    let (mut taken, words) = offer(&table.players[passer], &request);
    saw(&format!("t+{:.0} s: move offered: {words}", loss.after()));
    let first = clocks(&table, "just after the move");
    std::thread::sleep(Duration::from_secs(5));
    let second = clocks(&table, "five seconds later");
    if taken.is_some() {
        assert_eq!(first, second, "a receipted move charges no time");
    }
    let after = timeline(&table, loss, Duration::from_secs(300), |status| {
        if status.head.position == next {
            return true;
        }
        if taken.is_none() && status.phase == Phase::Playing {
            let again = under(&request, status);
            let (position, words) = offer(&table.players[passer], &again);
            if position.is_some() {
                saw(&format!("t+{:.0} s: offered again: {words}", loss.after()));
                taken = position;
                request = again;
            }
        }
        false
    });
    saw(&format!(
        "t+{:.0} s: the move is certified, journal rows {}",
        loss.after(),
        table.rows(f, &request)
    ));
    assert_eq!(table.rows(f, &request), 1);
    let survivor = lead(&table, &after);
    assert_ne!(survivor, lost, "the host that is left leads");
    let record = stretches(&table, f);
    let open = record.last().expect("Central recorded the stretch");
    assert_eq!(
        (open.host, open.until),
        (table.hosts[survivor].registered.id, None)
    );
    said_stretches(&table, f, loss);
    let documents = table.players.each_ref().map(|p| {
        p.account
            .ranked_host_documents(table.id())
            .map(|d| d.hosts.len())
            .map_err(baylee_account::Error::from)
    });
    saw(&format!(
        "operators Central names to each player: {documents:?}"
    ));
    // `primary` stays the first leader's place for the names; the seat is
    // wherever Central says.
    let was = table.primary;
    table.primary = survivor;
    table.passed_once(f, &after, passer);
    clocks(&table, "once certified");
    table.primary = was;
    (table, after, lost, loss)
}

/// One more pass, by the one host left, for whoever is asked.
pub(super) fn passes(table: &mut Match, f: &Fixture<'_>, route: &SeatStatus) -> SeatStatus {
    let first = table.primary;
    table.primary = lead(table, route);
    let next = table.pass(f, route);
    table.primary = first;
    saw(&format!(
        "a further move certified at position {}, once",
        next.head.position
    ));
    next
}

/// Played to the end: one result, ratings and receipts read back.
pub(super) fn ends(mut table: Match, f: &Fixture<'_>, route: SeatStatus) {
    table.primary = lead(&table, &route);
    table.finish(f, route);
}

pub(super) fn killed(table: &mut Match, lost: usize) {
    // SIGKILL: nothing of the gateway's gets to say anything.
    table.hosts[lost].crash_gateway();
    saw("t+0 s: the gateway's process killed");
}

fn standby_gone(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (mut table, route, _, loss) = one_is_lost(&f, false, killed);
    let route = passes(&mut table, &f, &route);
    said_stretches(&table, &f, loss);
    ends(table, &f, route);
}

fn leader_gone(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (mut table, route, _, loss) = one_is_lost(&f, true, killed);
    let route = passes(&mut table, &f, &route);
    said_stretches(&table, &f, loss);
    ends(table, &f, route);
}

/// The lost host is there again after moves were made without it: the record
/// closes, and the next move needs both.
fn returns(
    mut table: Match,
    f: &Fixture<'_>,
    route: &SeatStatus,
    lost: usize,
    loss: Loss,
    bring_back: impl FnOnce(&mut Match, usize),
) {
    let route = passes(&mut table, f, route);
    let lost_id = table.hosts[lost].registered.id;
    let votes = witnesses::votes(f.rt, f.db, table.id(), lost_id);
    bring_back(&mut table, lost);
    saw(&format!("t+{:.0} s: the lost host is back", loss.after()));
    let mut closed = false;
    let back = timeline(&table, loss, Duration::from_secs(240), |status| {
        closed = stretches(&table, f).iter().all(|s| s.until.is_some());
        closed && status.phase == Phase::Playing
    });
    saw(&format!(
        "t+{:.0} s: two hosts again; the returned host's votes {votes} -> {}",
        loss.after(),
        witnesses::votes(f.rt, f.db, table.id(), lost_id)
    ));
    clocks(&table, "with two hosts again");
    assert_eq!(back.head, route.head, "the returning host changes nothing");
    assert_ne!(lead(&table, &back), lost, "it does not lead again");
    said_stretches(&table, f, loss);
    let next = passes(&mut table, f, &back);
    witnesses::quorum(
        f.rt,
        f.db,
        &next,
        [table.hosts[0].registered.id, table.hosts[1].registered.id],
    );
    saw("both hosts voted the same for that move");
    ends(table, f, next);
}

fn lost_host_back(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (table, route, lost, loss) = one_is_lost(&f, true, killed);
    returns(table, &f, &route, lost, loss, |table, lost| {
        table.hosts[lost].restarts_gateway();
    });
}

/// The leader lives on, unable to reach Central, and comes back believing it
/// leads.
fn leader_cut_off(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let wire = served
        .wire
        .clone()
        .expect("this Central can be cut off from");
    let (table, route, lost, loss) = one_is_lost(&f, true, |table, lost| {
        wire.cut(table.hosts[lost].gateway_pid());
        saw("t+0 s: the leader's connections to Central go silent");
    });
    assert!(wire.severed() > 0, "nothing was cut");
    saw(&format!("connections cut or held: {}", wire.severed()));
    returns(table, &f, &route, lost, loss, |table, lost| {
        wire.join(table.hosts[lost].gateway_pid());
    });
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
    let (live, views) = table.sit(&f, &route);
    let passer = Match::asked_seat(&views);
    clocks(&table, "before the loss");
    let loss = Loss::now();
    killed(&mut table, 0);
    killed(&mut table, 1);
    drop(live);
    let pass: SeatRequest = authority::intent(&route, &PlayerAction::PassPriority);
    saw(&format!(
        "t+{:.0} s: move offered: {}",
        loss.after(),
        offer(&table.players[passer], &pass).1
    ));
    let just = clocks(&table, "just after the move");
    let mut paused = None;
    let mut pause_clock = None;
    timeline(&table, loss, Duration::from_secs(480), |status| {
        if status.phase == Phase::Paused && paused.is_none() {
            paused = Some(loss.after());
        }
        assert_eq!(status.head.position, route.head.position);
        // In the pause Central gives back what it charged since the hosts'
        // last common pulse, and then nothing runs.
        if status.phase == Phase::Paused && status.clock.is_some() {
            let seen = status.clock.map(|c| c.decision_secs);
            match pause_clock {
                None => {
                    saw(&format!(
                        "clocks in the pause: {seen:?} (after the move {just:?})"
                    ));
                    pause_clock = seen;
                }
                Some(first) => assert_eq!(seen, Some(first), "no time runs in the pause"),
            }
        }
        status.phase == Phase::Void
    });
    saw(&format!(
        "void at t+{:.0} s, paused from t+{:.0} s",
        loss.after(),
        paused.unwrap_or_default()
    ));
    assert!(stretches(&table, &f).is_empty());
    for host in &mut table.hosts {
        host.restarts_gateway();
    }
    std::thread::sleep(Duration::from_secs(30));
    let after = authority::status(&table.players[1], table.id());
    assert_eq!((after.phase, after.head), (Phase::Void, route.head));
    witnesses::receipts(rt, db, table.id(), 0);
    saw(&format!(
        "move offered after both are back: {}",
        offer(&table.players[passer], &pass).1
    ));
    for player in &table.players {
        let state = player
            .account
            .ranked(super::Request::Status)
            .map_err(baylee_account::Error::from);
        saw(&format!("a player's queue now: {state:?}"));
    }
    saw("no result, no receipts");
}

/// Waits out a match that nothing may carry on: paused, then void, unrated.
fn waits_out(table: &Match, f: &Fixture<'_>, route: &SeatStatus, loss: Loss) {
    timeline(table, loss, Duration::from_secs(480), |status| {
        assert_eq!(status.head.position, route.head.position);
        status.phase == Phase::Void
    });
    assert!(stretches(table, f).is_empty(), "no stretch on one host");
    witnesses::receipts(f.rt, f.db, table.id(), 0);
    saw(&format!("void at t+{:.0} s, no receipts", loss.after()));
}

/// The leader belongs to one of the two players and the other host is lost:
/// nothing goes on with a player's own host alone. Central leads with a host of
/// neither player where there is one, so here the two hosts are the players'
/// own, one each. (The official gateway, which counts as nobody's, is not
/// covered.)
pub(super) fn players_leader(
    rt: &Runtime,
    served: &Served,
    store: &AccountStore,
    db: &DatabaseConnection,
) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let entered = entries(&f);
    let (mut table, route, live) = begin_on(&f, entered, ["across_one", "across_two"]);
    drop(live);
    saw("the two hosts are the two players' own");
    let loss = Loss::now();
    let lost = 1 - table.primary;
    killed(&mut table, lost);
    waits_out(&table, &f, &route, loss);
    said_stretches(&table, &f, loss);
}

pub(super) fn signal(pids: &[u32], name: &str) {
    for pid in pids {
        let sent = std::process::Command::new("kill")
            .args([name, &pid.to_string()])
            .status()
            .unwrap();
        assert!(sent.success());
    }
}

/// A move that nobody certifies has a bound. The standby's gateway lives and pulses, but its engine says nothing. Central
/// may pause after 45 s and have both hosts vote afresh, or the gateway may
/// give the engine up and vote in the same term: whichever, the move is carried
/// out exactly once, the match goes on, the mover's clock stands still and it
/// takes no longer than the bound.
fn silent_standby(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (mut table, route, live) = begin(&f);
    drop(live);
    let (live, views) = table.sit(&f, &route);
    let passer = Match::asked_seat(&views);
    let engines = table.hosts[1 - table.primary].engines();
    assert!(!engines.is_empty(), "the standby runs an engine");
    let loss = Loss::now();
    signal(&engines, "-STOP");
    saw("t+0 s: the standby's engine frozen, its gateway as before");
    let request = authority::intent(&route, &PlayerAction::PassPriority);
    saw(&format!(
        "t+0 s: move offered: {}",
        offer(&table.players[passer], &request).1
    ));
    let first = clocks(&table, "just after the move");
    let next = route.head.position + 1;
    // 45 s uncertified, then at most the 60 s a pause waits for a host that
    // has not voted, and room for a slow machine.
    let after = timeline(&table, loss, Duration::from_secs(150), |status| {
        if status.head.position == next {
            return true;
        }
        assert_eq!(clocks(&table, "while it waits"), first, "the clock stands");
        false
    });
    // The engine may be gone by now.
    for pid in &engines {
        let _ = std::process::Command::new("kill")
            .args(["-CONT", &pid.to_string()])
            .status();
    }
    drop(live);
    assert_eq!(table.rows(&f, &request), 1);
    said_stretches(&table, &f, loss);
    let first_leader = table.primary;
    table.primary = lead(&table, &after);
    table.passed_once(&f, &after, passer);
    table.primary = first_leader;
    ends(table, &f, after);
}

/// Waits until the leader confirms by itself.
fn until_alone(table: &Match, f: &Fixture<'_>, loss: Loss) -> SeatStatus {
    timeline(table, loss, Duration::from_secs(300), |status| {
        status.phase == Phase::Playing && stretches(table, f).iter().any(|s| s.until.is_none())
    })
}

/// One host is lost three times. Twice it is taken back; with the third its
/// part in the match is over, and the match goes on with the other.
pub(super) fn three_stops(
    rt: &Runtime,
    served: &Served,
    store: &AccountStore,
    db: &DatabaseConnection,
) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (mut table, _, live) = begin(&f);
    drop(live);
    let lost = 1 - table.primary;
    let pair = [table.hosts[0].registered.id, table.hosts[1].registered.id];
    let loss = Loss::now();
    for stop in 1..=3 {
        saw(&format!(
            "t+{:.0} s: stop {stop} of the standby",
            loss.after()
        ));
        killed(&mut table, lost);
        let alone = until_alone(&table, &f, loss);
        passes(&mut table, &f, &alone);
        table.hosts[lost].restarts_gateway();
        saw(&format!("t+{:.0} s: it is back", loss.after()));
        if stop < 3 {
            table.two_again(&f);
            let both = authority::status(&table.players[0], table.id());
            let both = passes(&mut table, &f, &both);
            witnesses::quorum(rt, db, &both, pair);
            saw("both voted the same for the next move");
        }
    }
    let votes = witnesses::votes(rt, db, table.id(), pair[lost]);
    // Both players say they are there, or the match is void for two away.
    let until = Instant::now() + Duration::from_secs(90);
    while Instant::now() < until {
        let route = authority::status(&table.players[0], table.id());
        stay(&table, &route);
        assert_eq!(
            route.phase,
            Phase::Playing,
            "generation {} position {}",
            route.fence.generation,
            route.head.position
        );
        assert!(
            stretches(&table, &f).iter().any(|s| s.until.is_none()),
            "after the third stop it does not make two again"
        );
        std::thread::sleep(Duration::from_secs(2));
    }
    saw(&format!(
        "90 s after its third return: still one host; its votes {votes} -> {}",
        witnesses::votes(rt, db, table.id(), pair[lost])
    ));
    let written = stops(&table, &f);
    assert_eq!(written.len(), 3, "{}", written.len());
    assert!(
        written
            .iter()
            .all(|(host, shared)| *host == pair[lost] && !shared)
    );
    let route = authority::status(&table.players[0], table.id());
    let route = passes(&mut table, &f, &route);
    said_stretches(&table, &f, loss);
    ends(table, &f, route);
}

/// Central is restarted three times, each longer than a lease: neither host
/// loses its part for it.
pub(super) fn central_thrice(
    rt: &Runtime,
    served: &Served,
    store: &AccountStore,
    db: &DatabaseConnection,
) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (mut table, _, live) = begin(&f);
    drop(live);
    let pair = [table.hosts[0].registered.id, table.hosts[1].registered.id];
    let loss = Loss::now();
    let query = Statement::from_string(DbBackend::Postgres, "SELECT current_database() AS d");
    let row = rt.block_on(db.query_one_raw(query)).unwrap().unwrap();
    let database: String = row.try_get("", "d").unwrap();
    for restart in 1..=3 {
        clocks(&table, "before Central goes");
        saw(&format!(
            "t+{:.0} s: restart {restart}, Central away for 60 s",
            loss.after()
        ));
        served
            .restart
            .send(rt.block_on(anew(&database, Duration::from_secs(60))))
            .unwrap();
        std::thread::sleep(Duration::from_secs(64));
        for home in &table.homes {
            super::common::central_ready(home.gateway.port);
        }
        timeline(&table, loss, Duration::from_secs(240), |status| {
            status.phase == Phase::Playing
        });
        table.two_again(&f);
        let both = authority::status(&table.players[0], table.id());
        let next = passes(&mut table, &f, &both);
        witnesses::quorum(rt, db, &next, pair);
        saw("both hosts voted the same for the next move");
        clocks(&table, "after the move");
    }
    said_stretches(&table, &f, loss);
    assert!(stretches(&table, &f).iter().all(|s| s.until.is_some()));
    assert!(stops(&table, &f).iter().all(|(_, shared)| *shared));
    let named = table.players[0]
        .account
        .ranked_host_documents(table.id())
        .map(|d| d.hosts.len())
        .map_err(baylee_account::Error::from);
    assert!(matches!(named, Ok(2)), "{named:?}");
    saw("after three restarts both hosts have their part");
    let route = authority::status(&table.players[0], table.id());
    ends(table, &f, route);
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
    let route = table.pass(&f, &route);
    let concede = authority::intent(&route, &PlayerAction::Concede);
    authority::submit(&table.players[0], &concede);
    authority::wait(&table.players[1], table.id(), |s| {
        s.phase == Phase::Finished
    });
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
    a_lost_host_that_returns_after_moves_makes_two_again, "central_goes_on_c_test", lost_host_back;
    a_match_that_loses_both_hosts_is_void, "central_goes_on_d_test", both_gone;
    a_home_gateway_that_is_not_a_host_is_not_missed, "central_goes_on_e_test", home_gone;
    a_leader_cut_off_alive_comes_back_as_the_second, "central_goes_on_f_test", leader_cut_off;
    a_players_own_host_left_alone_ends_void, "central_goes_on_g_test", players_leader;
    a_silent_standby_does_not_stop_the_match, "central_goes_on_h_test", silent_standby;
    a_host_that_stops_three_times_has_its_part_no_more, "central_goes_on_i_test", three_stops;
    central_restarted_three_times_costs_no_host_its_part, "central_goes_on_j_test", central_thrice;
}
