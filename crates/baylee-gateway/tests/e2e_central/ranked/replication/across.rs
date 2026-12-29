//! The joint test's ranked matches across gateways (`cargo dev central
//! integration --across`): both players at home on different gateways, the
//! match on two further ones, and what happens to them in the middle of it.
use super::super::super::{CentralHttp, Scenario, sdk, token};
use super::{
    AccountStore, Assignment, Connected, DatabaseConnection, Fixture, Format, Host, Outcome,
    Player, QueueState, Request, Response, Runtime, SeatStatus, Served, advance, authority, common,
    consent, fresh, player, receipts, seats, witnesses,
};
use baylee_account::{Token, owner, ranked::replica::Phase, wire::Discovery};
use baylee_engine::choice::PlayerAction;
use sea_orm::ConnectionTrait as _;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

fn saw(what: &str) {
    println!("SAW {what}");
}

/// Two players at home on a gateway each, their match begun on two more.
struct Match {
    homes: [super::Registered; 2],
    hosts: [Host; 2],
    primary: usize,
    players: [Player; 2],
    assignments: [Assignment; 2],
}

/// The accounts, the homes and the two hosts, and both entries in the queue.
fn entries(f: &Fixture<'_>) -> ([super::Registered; 2], [Player; 2]) {
    let first = fresh::register_as(
        f.rt,
        &f.served.service,
        &f.served.endpoint,
        "across_one",
        None,
        fresh::DOCUMENT,
    );
    let second = f.register("across_two");
    let _home_a = f.register("across_home_a");
    let _home_b = f.register("across_home_b");
    let homes = [
        f.gateway("across_home_a", false),
        f.gateway("across_home_b", false),
    ];
    let players = [
        player(first, f.served, &homes[0], 60),
        player(second, f.served, &homes[1], 61),
    ];
    receipts::before(f.served, &players);
    (homes, players)
}

fn begin(f: &Fixture<'_>) -> (Match, SeatStatus, Connected) {
    let (homes, players) = entries(f);
    let _one = f.register("across_host_one");
    let _two = f.register("across_host_two");
    let hosts = [f.host("across_host_one"), f.host("across_host_two")];
    let assignments = authority::join(&players);
    let match_id = assignments[0].match_id;
    assert_eq!(assignments[1].match_id, match_id);
    let route = authority::status(&players[0], match_id);
    let primary = hosts
        .iter()
        .position(|h| h.registered.id == route.host_id)
        .expect("one of the two leads");
    consent::approve(
        &players,
        match_id,
        &[&hosts[primary].registered, &hosts[1 - primary].registered],
        |_| {},
    );
    let saved = advance(f, &players, &hosts[primary].registered, match_id);
    let keep = authority::intent(&saved.route, &PlayerAction::MulliganKeep);
    authority::submit(&players[1], &keep);
    let route = authority::wait(&players[0], match_id, |s| s.head.position == 2);
    saw(&format!(
        "players at home on gateways {} and {}, the match led by a third and watched by a fourth; both hands kept",
        homes[0].gateway.port, homes[1].gateway.port
    ));
    drop(saved.live);
    let table = Match {
        homes,
        hosts,
        primary,
        players,
        assignments,
    };
    let live = table.sit(f, &route);
    (table, route, live.0)
}

impl Match {
    fn id(&self) -> [u8; 16] {
        self.assignments[0].match_id
    }

    /// Both seats on sockets of their own, and what each sees.
    fn sit(
        &self,
        f: &Fixture<'_>,
        route: &SeatStatus,
    ) -> (Connected, [baylee_view::PlayerView; 2]) {
        let tickets = seats::bind(&self.players, self.id(), false);
        let host = &self.hosts[self.primary].registered;
        let mut live = Connected::new(f, host, &tickets, &self.players, route);
        let views = live.views(f.rt, route);
        (live, views)
    }

    fn at(&self, head: &SeatStatus, what: &str) -> SeatStatus {
        let route = authority::wait(&self.players[1], self.id(), |s| {
            s.phase == Phase::Playing && s.head == head.head
        });
        saw(&format!(
            "{what}: playing at position {} with the same certified chain",
            route.head.position
        ));
        route
    }

    /// One pass by whoever is asked.
    fn pass(&self, f: &Fixture<'_>, route: &SeatStatus) -> SeatStatus {
        let (live, views) = self.sit(f, route);
        let decider = usize::from(!views[0].deciding.contains(views[0].seat));
        let pass = authority::intent(route, &PlayerAction::PassPriority);
        authority::submit(&self.players[decider], &pass);
        drop(live);
        let next = route.head.position + 1;
        authority::wait(&self.players[0], self.id(), |s| s.head.position == next)
    }

    /// Played on by one decision, then conceded; the result is Central's once
    /// and both players read it.
    #[allow(clippy::needless_pass_by_value)]
    fn finish(self, f: &Fixture<'_>, route: SeatStatus) {
        let route = self.pass(f, &route);
        let concede = authority::intent(&route, &PlayerAction::Concede);
        authority::submit(&self.players[0], &concede);
        let end = authority::wait(&self.players[1], self.id(), |s| s.phase == Phase::Finished);
        assert_eq!(end.head.position, route.head.position + 1);
        // Said twice, counted once.
        let _ = self.players[0].account.replica(concede);
        let outcome = if self.assignments[0].seat == 0 {
            Outcome::SecondWins
        } else {
            Outcome::FirstWins
        };
        receipts::settled(f.served, &self.players, &self.assignments, outcome);
        witnesses::receipts(f.rt, f.db, self.id(), 2);
        saw("finished; one result at Central, both players' receipts and ratings read back");
        drop((self.hosts, self.homes));
    }
}

fn across(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (table, route, live) = begin(&f);
    drop(live);
    table.finish(&f, route);
}

fn standby_then_leader(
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
    let (mut table, route, live) = begin(&f);
    drop(live);
    let standby = 1 - table.primary;
    table.hosts[standby].crash_gateway();
    let until = Instant::now() + Duration::from_secs(20);
    let mut phases = Vec::new();
    while Instant::now() < until {
        let now = authority::status(&table.players[1], table.id());
        assert_eq!(now.head, route.head);
        assert_eq!(now.host_id, route.host_id);
        if phases.last() != Some(&now.phase) {
            phases.push(now.phase);
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    saw(&format!(
        "standby killed: for 20 s the head stands, the phases were {phases:?}"
    ));
    table.hosts[standby].restarts_gateway();
    let route = table.at(&route, "standby back");
    let route = table.pass(&f, &route);
    let leader = table.primary;
    table.hosts[leader].crash_gateway();
    std::thread::sleep(Duration::from_secs(5));
    table.hosts[leader].restarts_gateway();
    let back = table.at(
        &route,
        "leader killed and back before anybody took its place",
    );
    assert_eq!(back.host_id, route.host_id);
    witnesses::receipts(rt, db, table.id(), 0);
    table.finish(&f, back);
}

fn central_restarts(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (table, route, mut live) = begin(&f);
    let (_, before) = table.sit(&f, &route);
    served.restart.send(Duration::from_secs(10)).unwrap();
    live.disconnected(rt);
    saw("Central's listener gone: both player sockets closed");
    std::thread::sleep(Duration::from_secs(12));
    for home in &table.homes {
        common::central_ready(home.gateway.port);
    }
    let route = table.at(&route, "Central back after 10 s");
    let (live, after) = table.sit(&f, &route);
    for (before, after) in before.iter().zip(&after) {
        seats::same_view(before, after);
    }
    saw("both seats see the table they left");
    drop(live);
    table.finish(&f, route);
}

fn player_drops(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let (mut table, route, live) = begin(&f);
    drop(live);
    let (live, before) = table.sit(&f, &route);
    drop(live);
    let _ =
        table.players[1]
            .account
            .replica(baylee_account::ranked::replica::SeatRequest::Presence {
                fence: route.fence,
                connected: false,
            });
    let leader = table.primary;
    table.hosts[leader].comes_back(rt, db);
    let route = table.at(&route, "the leader restarted while a player was away");
    let (live, after) = table.sit(&f, &route);
    for (before, after) in before.iter().zip(&after) {
        seats::same_view(before, after);
    }
    saw("the player is back at the same hand and the same decision");
    drop(live);
    table.finish(&f, route);
}

/// Central's approval of one more host and the token pasted into its console,
/// as `registered` does it, for a gateway that runs another release's program.
fn older(f: &Fixture<'_>, folder: &std::path::Path, owner_name: &str) -> Host {
    let (mut gateway, _) = token::spawn_with_terms(&f.served.endpoint, true);
    let port = gateway.port;
    assert!(gateway.stop());
    // The release before cannot open what this build has already migrated.
    gateway.sql(
        "DO $$ DECLARE s text := current_schema(); BEGIN \
         EXECUTE format('DROP SCHEMA %I CASCADE', s); \
         EXECUTE format('CREATE SCHEMA %I', s); END $$",
    );
    gateway.env.push(("PORT".into(), port.to_string()));
    gateway.program = folder.join("baylee-gateway");
    gateway.env.push(("RUST_LOG".into(), "info".into()));
    gateway.restart();
    let admin_file = gateway
        .env
        .iter()
        .find(|(name, _)| name == "BAYLEE_ADMIN_PORT_FILE")
        .map(|(_, path)| PathBuf::from(path))
        .unwrap();
    let admin = std::fs::read_to_string(admin_file)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let origin = format!("http://127.0.0.1:{port}");
    let http = CentralHttp::new(f.served.endpoint.clone());
    let Discovery::Central { identity } = sdk::discover(&http, owner_name.to_owned()).unwrap()
    else {
        panic!("fixture account is enrolled at Central");
    };
    let (_, token, id): (_, Token, _) = token::minted(f.rt, f.store, f.db, identity, &origin, true);
    assert_eq!(token::paste(admin, &owner::token_text(&token)).0, 200);
    common::central_ready(port);
    f.rt.block_on(common::ranked::seed(&gateway));
    Host::of_release(
        super::Registered {
            gateway,
            id,
            token,
            origin,
        },
        folder,
    )
}

// One scenario, told in its order.
#[allow(clippy::too_many_lines, clippy::nonminimal_bool)]
fn old_host(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let folder = PathBuf::from(std::env::var_os("BAYLEE_E2E_OLD").expect("BAYLEE_E2E_OLD"));
    let (_homes, players) = entries(&f);
    let _one = f.register("across_host_one");
    let _two = f.register("across_host_two");
    let new = f.host("across_host_one");
    let old = older(&f, &folder, "across_host_two");
    // As long as this build's host was given, and the reason if it is not enough.
    let ready = sea_orm::Statement::from_sql_and_values(
        sea_orm::DbBackend::Postgres,
        "SELECT capacity::int8 AS capacity FROM central_identity.ranked_hosts WHERE host_id=$1",
        [uuid::Uuid::from_bytes(old.registered.id).into()],
    );
    let until = Instant::now() + Duration::from_secs(65);
    while Instant::now() < until
        && !rt
            .block_on(db.query_one_raw(ready.clone()))
            .unwrap()
            .is_some_and(|row| row.try_get::<i64>("", "capacity").unwrap() > 0)
    {
        std::thread::sleep(Duration::from_secs(1));
    }
    let log = old.registered.gateway.logs();
    for line in log
        .lines()
        .filter(|line| {
            ["agent", "ranked", "central", "Central", "WARN", "ERROR"]
                .iter()
                .any(|word| line.contains(word))
                && !line.contains("sqlx")
                && !line.contains("migrat")
        })
        .take(40)
    {
        saw(&format!("old gateway: {line}"));
    }
    let offered = db.query_all_raw(sea_orm::Statement::from_string(
        sea_orm::DbBackend::Postgres,
        "SELECT host_id::text AS host, capacity::int8 AS capacity, \
             coalesce(encode(compatibility,'hex'),'') AS build FROM central_identity.ranked_hosts",
    ));
    for row in rt.block_on(offered).unwrap() {
        saw(&format!(
            "host {} capacity {} build {:.16}",
            row.try_get::<String>("", "host").unwrap(),
            row.try_get::<i64>("", "capacity").unwrap(),
            row.try_get::<String>("", "build").unwrap(),
        ));
    }
    saw(&format!(
        "the new host is {}, the release before {}",
        uuid::Uuid::from_bytes(new.registered.id),
        uuid::Uuid::from_bytes(old.registered.id)
    ));
    for p in &players {
        let reply = p
            .account
            .replica(baylee_account::ranked::replica::SeatRequest::Join {
                key: p.key,
                format: Format::Standard,
                deck: p.commitment,
                ai: baylee_account::ranked::ai::AiOpponents::None,
            });
        saw(&format!(
            "join: {}",
            if reply.is_ok() { "queued" } else { "refused" }
        ));
    }
    let until = Instant::now() + Duration::from_secs(120);
    let assignment = loop {
        match players[0].account.ranked(Request::Status).unwrap() {
            Response::Queue {
                state: QueueState::Assigned { assignment, .. },
            } => break assignment,
            _ if Instant::now() < until => std::thread::sleep(Duration::from_secs(1)),
            _ => panic!("two players waited two minutes for nothing"),
        }
    };
    let route = authority::status(&players[0], assignment.match_id);
    saw(&format!(
        "assigned to host {}, phase {:?}",
        uuid::Uuid::from_bytes(route.host_id),
        route.phase
    ));
    if route.phase == Phase::Preparing {
        consent::approve(
            &players,
            assignment.match_id,
            &[&new.registered, &old.registered],
            |_| {},
        );
        let opening = authority::wait(&players[0], assignment.match_id, |s| {
            s.phase == Phase::Playing
        });
        saw(&format!(
            "the two releases were offered to each other as a pair and play, led by {}",
            uuid::Uuid::from_bytes(opening.host_id)
        ));
    }
}

macro_rules! scenarios {
    ($($name:ident, $database:literal, $run:ident;)*) => {$(
        #[test]
        #[ignore = "run by `cargo dev central integration --across`"]
        fn $name() {
            super::super::super::integration(Scenario::Across($database, $run));
        }
    )*};
}

scenarios! {
    players_of_two_gateways_play_one_match, "central_across_a_test", across;
    the_standby_and_the_leader_are_killed_and_come_back, "central_across_b_test", standby_then_leader;
    central_restarts_during_a_match, "central_across_d_test", central_restarts;
    a_player_who_drops_while_the_leader_restarts_comes_back, "central_across_e_test", player_drops;
    a_host_of_the_release_before_and_one_of_this, "central_across_f_test", old_host;
}
