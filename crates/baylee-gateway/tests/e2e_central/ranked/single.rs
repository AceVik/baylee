//! A match on one host goes on when that host comes back, restarted or updated
//! to another build (`cargo dev central integration --next`): at the same
//! decision, with both hands, to one result.
use super::{
    AccountStore, DatabaseConnection, Outcome, Runtime, Served, common, consent, fresh, player,
    receipts, registered, relay, replication,
};
use baylee_account::RankedPlay;
use baylee_core::ids::PlayerId;
use baylee_engine::{
    choice::{Pending, PlayerAction},
    win::Victor,
};
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use baylee_view::{PlayerView, ViewReader};
use replication::Host;
use uuid::Uuid;

#[test]
#[ignore = "requires isolated PostgreSQL 18, clean gateway/agent/engine binaries, and Central"]
fn a_match_on_one_host_goes_on_when_the_host_comes_back() {
    super::super::integration(super::super::Scenario::Single);
}

/// Both players at the table, each with what their own socket showed them.
pub(in super::super) struct Table {
    sockets: [common::Socket; 2],
}

impl Table {
    pub(in super::super) fn open(rt: &Runtime, served: &Served, tickets: &[RankedPlay; 2]) -> Self {
        let ready = |i: usize| async move {
            let mut socket = relay::connect(served, &tickets[i], u8::try_from(i).unwrap()).await;
            let msg = Some(Msg::SeatReady(v1::SeatReady {}));
            common::send(&mut socket, &Envelope { msg }).await;
            socket
        };
        let (a, b) = rt.block_on(async { tokio::join!(ready(0), ready(1)) });
        Self { sockets: [a, b] }
    }

    /// The table as each player sees it on a new socket.
    pub(in super::super) fn views(&mut self, rt: &Runtime) -> [PlayerView; 2] {
        async fn view(socket: &mut common::Socket) -> PlayerView {
            let mut reader = ViewReader::default();
            loop {
                match common::next_msg(socket).await {
                    Some(Msg::StateDelta(frame)) => {
                        reader.read(&frame.view_frame).unwrap();
                        if let Some(view) = reader.view() {
                            return view.clone();
                        }
                    }
                    Some(Msg::Error(e)) => panic!("no view: {}", e.message),
                    None => panic!("the seat closed before its view"),
                    Some(_) => {}
                }
            }
        }
        let [a, b] = &mut self.sockets;
        let (a, b) = rt.block_on(async {
            tokio::time::timeout(common::WAIT_BUDGET, async {
                tokio::join!(view(a), view(b))
            })
            .await
            .expect("both players see the table")
        });
        for view in [&a, &b] {
            assert_eq!(view.hand.len(), 7);
        }
        assert_ne!(a.seat, b.seat);
        [a, b]
    }

    pub(in super::super) fn act(&mut self, rt: &Runtime, player: usize, action: &PlayerAction) {
        let msg = Some(Msg::PlayerAction(v1::PlayerActionMsg {
            action: baylee_core::wire::encode(action),
            ..Default::default()
        }));
        rt.block_on(common::send(&mut self.sockets[player], &Envelope { msg }));
    }

    /// Reads `player`'s socket up to the question `wanted` is about.
    #[track_caller]
    pub(in super::super) fn asked(
        &mut self,
        rt: &Runtime,
        player: usize,
        wanted: impl Fn(&Pending) -> bool,
    ) {
        let socket = &mut self.sockets[player];
        let mut others = Vec::new();
        let asked = rt.block_on(async {
            tokio::time::timeout(common::WAIT_BUDGET, async {
                loop {
                    match common::next_msg(socket).await {
                        Some(Msg::ChoiceRequest(q)) => {
                            let pending = baylee_core::wire::decode(&q.pending).unwrap();
                            if wanted(&pending) {
                                return;
                            }
                            others.push(pending);
                        }
                        Some(Msg::Error(e)) => panic!("refused: {}", e.message),
                        None => panic!("the seat closed before its question"),
                        Some(_) => {}
                    }
                }
            })
            .await
        });
        assert!(
            asked.is_ok(),
            "player {player} was not asked, only {others:?}"
        );
    }

    /// Reads both sockets until either player is asked something.
    pub(in super::super) fn anybody_asked(&mut self, rt: &Runtime) {
        async fn question(socket: &mut common::Socket) {
            loop {
                match common::next_msg(socket).await {
                    Some(Msg::ChoiceRequest(_)) => return,
                    Some(Msg::Error(e)) => panic!("refused: {}", e.message),
                    None => panic!("the seat closed before its question"),
                    Some(_) => {}
                }
            }
        }
        let [a, b] = &mut self.sockets;
        rt.block_on(async {
            tokio::time::timeout(common::WAIT_BUDGET, async {
                tokio::select! {
                    () = question(a) => {}
                    () = question(b) => {}
                }
            })
            .await
            .expect("the first turn asks its player");
        });
    }

    fn closed(mut self, rt: &Runtime) {
        for socket in &mut self.sockets {
            rt.block_on(async {
                tokio::time::timeout(common::WAIT_BUDGET, async {
                    while common::next_msg(socket).await.is_some() {}
                })
                .await
                .expect("a gateway that stops closes its players' sockets");
            });
        }
    }
}

pub(in super::super) fn run(
    rt: &Runtime,
    served: &Served,
    store: &AccountStore,
    db: &DatabaseConnection,
) {
    let owner = "single_one";
    let first = fresh::register_as(
        rt,
        &served.service,
        &served.endpoint,
        owner,
        None,
        fresh::DOCUMENT,
    );
    let second = fresh::register(
        rt,
        &served.service,
        &served.endpoint,
        "single_two",
        fresh::DOCUMENT,
    );
    let mut host = Host::start(rt, db, registered(rt, served, store, db, owner, true));
    let mut players = [
        player(first, served, &host.registered, 60),
        player(second, served, &host.registered, 61),
    ];
    receipts::before(served, &players);
    let seats = replication::join(&players);
    let match_id = seats[0].match_id;
    assert_eq!(match_id, seats[1].match_id);
    consent::approve(&players, match_id, &[&host.registered], |_| {});

    let tickets = replication::bind(&players, match_id, true);
    let game = tickets[0].seat.game_id;
    assert_eq!(game, tickets[1].seat.game_id);
    let mut table = Table::open(rt, served, &tickets);
    // Whoever holds the first seat decides first.
    let lead = usize::from(seats[0].seat != 0);
    table.asked(rt, lead, |_| true);
    table.act(rt, lead, &PlayerAction::MulliganKeep);
    table.asked(rt, 1 - lead, |_| true);
    drop(table);

    // New sockets, for a view told whole and not as a change.
    let mut table = Table::open(rt, served, &replication::bind(&players, match_id, false));
    let before = table.views(rt);
    assert!(before[1 - lead].deciding.contains(before[1 - lead].seat));
    host.comes_back(rt, db);
    table.closed(rt);

    let tickets = replication::bind(&players, match_id, false);
    for ticket in &tickets {
        assert_eq!(ticket.seat.game_id, game, "the same game, not a new one");
    }
    let mut table = Table::open(rt, served, &tickets);
    for (before, after) in before.iter().zip(&table.views(rt)) {
        replication::same_view(before, after);
    }
    // It is played on, not only shown: with both hands kept the first turn
    // begins, whosever it is.
    table.act(rt, 1 - lead, &PlayerAction::MulliganKeep);
    table.anybody_asked(rt);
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
    // The host takes the next match, on the build it offers now.
    for player in &mut players {
        player.key = *Uuid::now_v7().as_bytes();
    }
    for seat in &replication::join(&players) {
        assert_eq!(seat.host_id, host.registered.id);
    }
}
