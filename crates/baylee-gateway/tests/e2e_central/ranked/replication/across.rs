//! The joint test's ranked matches across gateways (`cargo dev central
//! integration --across`): both players at home on different gateways, the
//! match on two further ones, and what happens to them in the middle of it.
use super::super::super::{CentralHttp, Scenario, sdk, token};
use super::super::super::{fixture_database, server::Restart};
use super::super::single::Table;
use super::{
    AccountStore, Assignment, Connected, DatabaseConnection, Fixture, Format, Host, Outcome,
    Player, QueueState, Request, Response, Runtime, SeatStatus, Served, advance, authority, common,
    consent, fresh, player, receipts, seats, witnesses,
};
use baylee_account::{
    Token, owner,
    ranked::replica::{Phase, SeatRequest, SeatResponse},
    wire::Discovery,
};
use baylee_core::ids::PlayerId;
use baylee_engine::{
    choice::{Pending, PlayerAction},
    win::Victor,
};
use baylee_protocol::v1::envelope::Msg;
use baylee_view::PlayerView;
use central_postgres::LegacyStore;
use sea_orm::ConnectionTrait as _;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

fn saw(what: &str) {
    println!("SAW {what}");
}

/// Two players at home on a gateway each, their match begun on two more.
pub(super) struct Match {
    pub(super) homes: [super::Registered; 2],
    pub(super) hosts: [Host; 2],
    pub(super) primary: usize,
    pub(super) players: [Player; 2],
    pub(super) assignments: [Assignment; 2],
}

/// The accounts, the homes and the two hosts, and both entries in the queue.
pub(super) fn entries(f: &Fixture<'_>) -> ([super::Registered; 2], [Player; 2]) {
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

pub(super) fn begin(f: &Fixture<'_>) -> (Match, SeatStatus, Connected) {
    let entered = entries(f);
    let _one = f.register("across_host_one");
    let _two = f.register("across_host_two");
    begin_on(f, entered, ["across_host_one", "across_host_two"])
}

/// The match on two hosts of `owners`, who have their accounts already.
pub(super) fn begin_on(
    f: &Fixture<'_>,
    (homes, players): ([super::Registered; 2], [Player; 2]),
    owners: [&str; 2],
) -> (Match, SeatStatus, Connected) {
    begin_beside(f, (homes, players), owners, false)
}

/// [`begin_on`]; with `official` the first host is Central's own gateway and no
/// gateway of `owners[0]`.
pub(super) fn begin_beside(
    f: &Fixture<'_>,
    (homes, players): ([super::Registered; 2], [Player; 2]),
    owners: [&str; 2],
    official: bool,
) -> (Match, SeatStatus, Connected) {
    let first = if official {
        centrals_own(f)
    } else {
        f.host(owners[0])
    };
    let hosts = [first, f.host(owners[1])];
    if official {
        said_offers(f);
    }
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

/// What each host offers, as Central has it.
fn said_offers(f: &Fixture<'_>) {
    let query = sea_orm::Statement::from_string(
        sea_orm::DbBackend::Postgres,
        "SELECT g.official, g.owner_id IS NULL AS unowned, encode(h.compatibility,'hex') AS build,
             h.capacity::int8 AS capacity, p.enabled, p.ranked_verified,
             p.ranked_epoch = h.ranked_epoch AS current,
             extract(epoch FROM clock_timestamp()-h.seen_at)::float8 AS age
         FROM central_identity.ranked_hosts h
         JOIN central_identity.gateways g ON g.id=h.host_id
         JOIN central_identity.gateway_approvals p ON p.gateway_id=h.host_id",
    );
    for row in f.rt.block_on(f.db.query_all_raw(query)).unwrap() {
        saw(&format!(
            "a host: official {}, unowned {}, build {:?}, capacity {}, approved {} {} current {}, heard {:.0} s ago",
            row.try_get::<bool>("", "official").unwrap(),
            row.try_get::<bool>("", "unowned").unwrap(),
            row.try_get::<Option<String>>("", "build")
                .unwrap()
                .map(|b| b[..12].to_owned()),
            row.try_get::<i64>("", "capacity").unwrap(),
            row.try_get::<bool>("", "enabled").unwrap(),
            row.try_get::<bool>("", "ranked_verified").unwrap(),
            row.try_get::<bool>("", "current").unwrap(),
            row.try_get::<f64>("", "age").unwrap(),
        ));
    }
}

/// The gateway whose address Central knows as its own, listed as the operator
/// lists it and approved for ranked matches, with an agent like any host.
fn centrals_own(f: &Fixture<'_>) -> Host {
    let gateway = f
        .served
        .own
        .lock()
        .unwrap()
        .take()
        .expect("a fixture with Central's own gateway");
    let origin = f.served.origin.clone();
    let insert = sea_orm::Statement::from_sql_and_values(
        sea_orm::DbBackend::Postgres,
        "INSERT INTO central_identity.gateways (official, origin, name, version, website)
         VALUES (true, $1, 'Baylee', '0', $2) RETURNING id",
        [origin.clone().into(), format!("{origin}/").into()],
    );
    let row = f.rt.block_on(f.db.query_one_raw(insert)).unwrap().unwrap();
    let id: uuid::Uuid = row.try_get("", "id").unwrap();
    let approve = sea_orm::Statement::from_sql_and_values(
        sea_orm::DbBackend::Postgres,
        "INSERT INTO central_identity.gateway_approvals (gateway_id, ranked_verified)
         VALUES ($1, true)",
        [id.into()],
    );
    f.rt.block_on(f.db.execute_raw(approve)).unwrap();
    let host = Host::start(
        f.rt,
        f.db,
        super::Registered {
            gateway,
            id: id.into_bytes(),
            // It speaks to Central over its bridge, with no token.
            token: Token::generate().unwrap(),
            origin,
        },
    );
    saw("Central's own gateway is listed and offers ranked matches");
    host
}

impl Match {
    pub(super) fn id(&self) -> [u8; 16] {
        self.assignments[0].match_id
    }

    /// Both seats on sockets of their own, and what each sees.
    pub(super) fn sit(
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
    pub(super) fn pass(&self, f: &Fixture<'_>, route: &SeatStatus) -> SeatStatus {
        let (live, views) = self.sit(f, route);
        let decider = Self::asked_seat(&views);
        let pass = authority::intent(route, &PlayerAction::PassPriority);
        authority::submit(&self.players[decider], &pass);
        drop(live);
        let next = route.head.position + 1;
        let after = authority::wait(&self.players[0], self.id(), |s| s.head.position == next);
        assert_eq!(self.rows(f, &pass), 1, "journal rows of one pass");
        self.passed_once(f, &after, decider);
        after
    }

    /// Played on by one decision, then conceded; the result is Central's once
    /// and both players read it.
    #[allow(clippy::needless_pass_by_value)]
    pub(super) fn finish(self, f: &Fixture<'_>, route: SeatStatus) {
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

/// The connections and the absence of a restarted Central.
pub(super) async fn anew(database: &str, down: Duration) -> Restart {
    let connect = |role, password| fixture_database(database, role, password);
    Restart {
        down,
        store: AccountStore::connect_dev(connect(
            "central_runtime",
            "CENTRAL_TEST_RUNTIME_PASSWORD",
        ))
        .await
        .unwrap(),
        legacy: LegacyStore::connect_dev(connect("central_legacy", "CENTRAL_TEST_LEGACY_PASSWORD"))
            .await
            .unwrap(),
    }
}

/// What Central says to one offering of a move: where it took it, and in words.
pub(super) fn offer(p: &Player, request: &SeatRequest) -> (Option<u64>, String) {
    match p.account.replica(request.clone()) {
        Ok(SeatResponse::Receipt { position, .. }) => {
            (Some(position), format!("a receipt for position {position}"))
        }
        Ok(SeatResponse::Status { status }) => (
            None,
            format!(
                "not taken, phase {:?} at position {}",
                status.phase, status.head.position
            ),
        ),
        Ok(_) => panic!("unexpected response to a participant's intent"),
        Err(error) => (None, format!("refused: {error:?}")),
    }
}

/// The positions past `head` that either seat's socket is told of within `wait`.
fn told_past(rt: &Runtime, live: &mut Connected, head: u64, wait: Duration) -> Vec<u64> {
    let mut past = Vec::new();
    for socket in &mut live.sockets {
        rt.block_on(async {
            let _ = tokio::time::timeout(wait, async {
                while let Some(message) = common::next_msg(socket).await {
                    if let Msg::RankedSeatProjection(frame) = message
                        && frame.position > head
                    {
                        past.push(frame.position);
                    }
                }
            })
            .await;
        });
    }
    past
}

impl Match {
    /// Which player the table waits for. (`deciding` names only the seats
    /// still in their opening mulligan.)
    pub(super) fn asked_seat(views: &[PlayerView; 2]) -> usize {
        let asked = views.each_ref().map(|v| v.awaiting == Some(v.seat));
        assert_ne!(asked[0], asked[1], "one player is asked");
        usize::from(asked[1])
    }

    /// That `passer`'s pass was carried out, and once: the priority is the
    /// other player's (a second pass would have handed it back).
    pub(super) fn passed_once(&self, f: &Fixture<'_>, route: &SeatStatus, passer: usize) {
        let (live, views) = self.sit(f, route);
        drop(live);
        // A pass that ends a turn hands the priority back to the passer, who
        // is the next turn's player and in its upkeep.
        let view = &views[passer];
        // Whose turn it is to be asked is a note and no proof: a step the
        // other player is not asked in, or a turn that ended, hands the
        // priority back. That a pass counts once is the journal's row and
        // the certified position.
        if Self::asked_seat(&views) == passer {
            saw(&format!(
                "the passer is asked again: turn {}, step {:?}, position {}",
                view.turn, view.step, route.head.position
            ));
        }
    }

    /// Waits until no stretch on one host is open.
    pub(super) fn two_again(&self, f: &Fixture<'_>) {
        let query = sea_orm::Statement::from_sql_and_values(
            sea_orm::DbBackend::Postgres,
            "SELECT count(*)::int8 AS n FROM central_identity.ranked_alone
             WHERE match_id=$1 AND until_position IS NULL",
            [uuid::Uuid::from_bytes(self.id()).into()],
        );
        let began = Instant::now();
        while f
            .rt
            .block_on(f.db.query_one_raw(query.clone()))
            .unwrap()
            .unwrap()
            .try_get::<i64>("", "n")
            .unwrap()
            > 0
        {
            assert!(
                began.elapsed() < Duration::from_secs(150),
                "still on one host"
            );
            std::thread::sleep(Duration::from_secs(1));
        }
        saw(&format!(
            "two hosts after {:.0} s",
            began.elapsed().as_secs_f64()
        ));
    }

    /// The journal's rows for one command: 1 is exactly once.
    pub(super) fn rows(&self, f: &Fixture<'_>, request: &SeatRequest) -> i64 {
        let SeatRequest::Submit { command_id, .. } = request else {
            unreachable!()
        };
        let query = sea_orm::Statement::from_sql_and_values(
            sea_orm::DbBackend::Postgres,
            "SELECT count(*)::int8 AS n FROM central_identity.ranked_commands
             WHERE match_id=$1 AND command_id=$2",
            [
                uuid::Uuid::from_bytes(self.id()).into(),
                uuid::Uuid::from_bytes(*command_id).into(),
            ],
        );
        f.rt.block_on(f.db.query_one_raw(query))
            .unwrap()
            .unwrap()
            .try_get("", "n")
            .unwrap()
    }
}

/// `request` as the client sends it once its status says `now`: the same id,
/// parent and move under the current fence.
pub(super) fn under(request: &SeatRequest, now: &SeatStatus) -> SeatRequest {
    let mut request = request.clone();
    if let SeatRequest::Submit { fence, .. } = &mut request {
        *fence = now.fence;
    }
    request
}

/// A move Central gave a receipt for, whose standby then stays away until the
/// match is paused under a new generation: it must not be lost.
fn receipted_then_paused(f: &Fixture<'_>, table: &mut Match, route: &SeatStatus) -> SeatStatus {
    let standby = 1 - table.primary;
    let (live, views) = table.sit(f, route);
    let decider = Match::asked_seat(&views);
    table.hosts[standby].crash_gateway();
    let pass = authority::intent(route, &PlayerAction::PassPriority);
    let next = route.head.position + 1;
    let (position, words) = offer(&table.players[decider], &pass);
    assert_eq!(position, Some(next), "{words}");
    let paused = authority::wait(&table.players[decider], table.id(), |s| {
        s.phase == Phase::Paused
    });
    saw(&format!(
        "receipt first, then {:?} at position {} under generation {} (was {}), journal rows {}",
        paused.phase,
        paused.head.position,
        paused.fence.generation,
        route.fence.generation,
        table.rows(f, &pass)
    ));
    assert_eq!(paused.head.position, route.head.position);
    drop(live);
    table.hosts[standby].restarts_gateway();
    let after = authority::wait(&table.players[0], table.id(), |s| s.head.position == next);
    assert_eq!(
        offer(&table.players[decider], &under(&pass, &after)).0,
        Some(next)
    );
    assert_eq!(table.rows(f, &pass), 1);
    saw(&format!(
        "standby back, not offered again: position {next}, phase {:?}, one row",
        after.phase
    ));
    table.passed_once(f, &after, decider);
    after
}

/// A move made while the standby is down, first at once and then a minute
/// later: what the player is told, whether it is kept, and that it is carried
/// out once.
// One scenario, told in its order.
#[allow(clippy::too_many_lines)]
fn move_without_standby(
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
    let (mut table, mut route, live) = begin(&f);
    drop(live);
    let standby = 1 - table.primary;
    for (after, when) in [(0, "at once"), (60, "after a minute")] {
        let (mut live, views) = table.sit(&f, &route);
        let decider = Match::asked_seat(&views);
        table.hosts[standby].crash_gateway();
        std::thread::sleep(Duration::from_secs(after));
        let pass = authority::intent(&route, &PlayerAction::PassPriority);
        let mut kept = pass.clone();
        // As the client does it: the same request every two seconds until taken.
        let until = Instant::now() + Duration::from_secs(20);
        let mut said = Vec::new();
        let taken = loop {
            let (position, words) = offer(&table.players[decider], &pass);
            if said.last() != Some(&words) {
                said.push(words);
            }
            if position.is_some() || Instant::now() >= until {
                break position.is_some();
            }
            std::thread::sleep(Duration::from_secs(2));
        };
        let told = told_past(rt, &mut live, route.head.position, Duration::from_secs(5));
        let now = authority::status(&table.players[decider], table.id());
        saw(&format!(
            "standby down, move {when}: {said:?}; then phase {:?}, position {} (was {}), \
             clock running {:?}, new positions on the sockets {told:?}, journal rows {}",
            now.phase,
            now.head.position,
            route.head.position,
            now.clock.map(|c| c.running),
            table.rows(&f, &pass)
        ));
        assert_eq!(now.head, route.head, "nothing is certified by one host");
        assert!(told.is_empty());
        std::thread::sleep(Duration::from_secs(5));
        let later = authority::status(&table.players[decider], table.id());
        saw(&format!(
            "decision seconds left {:?}, five seconds later {:?}",
            now.clock.map(|c| c.decision_secs),
            later.clock.map(|c| c.decision_secs)
        ));
        drop(live);
        if !taken {
            // The standby is still down: as the client would send it now.
            let down = authority::status(&table.players[decider], table.id());
            saw(&format!(
                "standby still down, the same move under generation {} (was {}): {}",
                down.fence.generation,
                route.fence.generation,
                offer(&table.players[decider], &under(&pass, &down)).1
            ));
        }
        table.hosts[standby].restarts_gateway();
        let next = route.head.position + 1;
        if taken {
            // Not offered again: what Central kept has to carry itself out.
            authority::wait(&table.players[0], table.id(), |s| s.head.position == next);
            saw("standby back: carried out without being offered again");
        } else {
            std::thread::sleep(Duration::from_secs(10));
            let now = authority::status(&table.players[decider], table.id());
            saw(&format!(
                "standby back, not offered again for 10 s: position {}, journal rows {}",
                now.head.position,
                table.rows(&f, &pass)
            ));
            assert_eq!(now.head, route.head, "a move not taken is not kept");
            // The client sends a move it holds under the fence its latest
            // status names, with the id it was first given.
            let until = Instant::now() + Duration::from_secs(110);
            let mut refusal = String::new();
            loop {
                let now = authority::status(&table.players[decider], table.id());
                kept = under(&pass, &now);
                let (position, words) = offer(&table.players[decider], &kept);
                if position.is_some() {
                    saw(&format!(
                        "standby back, the same move under generation {}: {words}",
                        now.fence.generation
                    ));
                    break;
                }
                if words != refusal {
                    saw(&words);
                    refusal.clone_from(&words);
                }
                assert!(Instant::now() < until, "{words}");
                std::thread::sleep(Duration::from_secs(2));
            }
            authority::wait(&table.players[0], table.id(), |s| s.head.position == next);
        }
        // Said again after it was carried out, as after a lost answer.
        assert_eq!(offer(&table.players[decider], &kept).0, Some(next));
        std::thread::sleep(Duration::from_secs(5));
        route = authority::status(&table.players[0], table.id());
        assert_eq!(route.head.position, next);
        assert_eq!(table.rows(&f, &kept), 1);
        table.passed_once(&f, &route, decider);
        saw(&format!(
            "position {next} once: one row, the head stands there"
        ));
    }
    // After a minute away the match may be on one host; the next case begins
    // with two again, or nothing would pause.
    table.two_again(&f);
    let route = authority::status(&table.players[0], table.id());
    let route = receipted_then_paused(&f, &mut table, &route);
    table.finish(&f, route);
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
    let asked = Match::asked_seat(&before);
    saw(&format!("a decision is open for seat {asked}"));
    served
        .restart
        .send(rt.block_on(anew("central_across_d_test", Duration::from_secs(10))))
        .unwrap();
    live.disconnected(rt);
    saw("Central's listener gone: both player sockets closed");
    std::thread::sleep(Duration::from_secs(12));
    for home in &table.homes {
        common::central_ready(home.gateway.port);
    }
    let route = table.at(&route, "a new Central service over the same database");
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

/// The only host in the pool is the release before: the match of two players
/// of new gateways is given to it, and played to its result.
fn old_host_alone(rt: &Runtime, served: &Served, store: &AccountStore, db: &DatabaseConnection) {
    let f = Fixture {
        rt,
        served,
        store,
        db,
    };
    let folder = PathBuf::from(std::env::var_os("BAYLEE_E2E_OLD").expect("BAYLEE_E2E_OLD"));
    let (_homes, players) = entries(&f);
    let _one = f.register("across_host_one");
    let old = older(&f, &folder, "across_host_one");
    offered(&f, &old.registered);
    let seats = authority::join(&players);
    let match_id = seats[0].match_id;
    assert_eq!(seats[1].match_id, match_id);
    let route = authority::status(&players[0], match_id);
    assert_eq!(route.host_id, old.registered.id);
    saw(&format!(
        "assigned to the release before, phase {:?}",
        route.phase
    ));
    consent::approve(&players, match_id, &[&old.registered], |_| {});

    let tickets = seats::bind(&players, match_id, true);
    let mut table = Table::open(rt, served, &tickets);
    let lead = usize::from(seats[0].seat != 0);
    table.asked(rt, lead, |_| true);
    table.act(rt, lead, &PlayerAction::MulliganKeep);
    table.asked(rt, 1 - lead, |_| true);
    table.act(rt, 1 - lead, &PlayerAction::MulliganKeep);
    table.anybody_asked(rt);
    saw("both hands kept and the first turn begun on the release before");
    table.act(rt, 0, &PlayerAction::Concede);
    let winner = Some(Victor::Player(PlayerId::new(seats[1].seat)));
    for player in 0..2 {
        table.asked(
            rt,
            player,
            |pending| matches!(pending, Pending::GameOver(result) if result.winner == winner),
        );
    }
    let outcome = if seats[0].seat == 0 {
        Outcome::SecondWins
    } else {
        Outcome::FirstWins
    };
    receipts::settled(served, &players, &seats, outcome);
    saw("finished; one result at Central, both players' receipts and ratings read back");
}

/// As long as this build's host is given to offer itself.
/// The reason is left to what follows if it is not enough.
#[allow(clippy::nonminimal_bool)]
fn offered(f: &Fixture<'_>, host: &super::Registered) {
    let ready = sea_orm::Statement::from_sql_and_values(
        sea_orm::DbBackend::Postgres,
        "SELECT capacity::int8 AS capacity FROM central_identity.ranked_hosts WHERE host_id=$1",
        [uuid::Uuid::from_bytes(host.id).into()],
    );
    let until = Instant::now() + Duration::from_secs(65);
    while Instant::now() < until
        && !f
            .rt
            .block_on(f.db.query_one_raw(ready.clone()))
            .unwrap()
            .is_some_and(|row| row.try_get::<i64>("", "capacity").unwrap() > 0)
    {
        std::thread::sleep(Duration::from_secs(1));
    }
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
    offered(&f, &old.registered);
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
    a_move_made_while_the_standby_is_down_is_carried_out_once, "central_across_g_test", move_without_standby;
    a_player_who_drops_while_the_leader_restarts_comes_back, "central_across_e_test", player_drops;
    a_host_of_the_release_before_and_one_of_this, "central_across_f_test", old_host;
    a_match_on_a_host_of_the_release_before_is_played_to_its_result, "central_across_h_test", old_host_alone;
}
