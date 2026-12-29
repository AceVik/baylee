//! Event cosmetics are scoped to the current participant. Ranked never opens
//! the host origin, while an ordinary guest uses only the original home seat.
pub(super) mod cache;

use super::{
    LobbyState,
    advent::{DecodeCasual, ForgetMatch, LoadScoped},
    central,
    manage::Administrators,
    ranked::native::RankedSocket,
};
use crate::{DuelPhase, event_cosmetics::MatchLooks, net::SeatTicket};
use baylee_account::{
    Error, Eyes, GatewayHttp,
    advent::{self, AssetMeta, AssetScope, Equipment, Id, Kind, SeatLooks},
};
use bevy::{ecs::system::SystemParam, prelude::*};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};
use uuid::Uuid;
use web_time::Instant;
use zeroize::Zeroizing;

// Always run on a media worker. Probe real frames once, before requesting
// any artwork. Only the resulting codec preference leaves this process.
fn prefer_hevc() -> bool {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        baylee_avif::preferred_backend() == baylee_avif::Backend::HardwareHevc
    }
    // Mobile inventory displays the primary poster.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    false
}

/// Run beside the frames. Each page occupies a single account-worker job so
/// presence, gameplay and chat can run between pages even on a slow connection.
pub(super) async fn load_asset(
    account: &central::Handle,
    scope: AssetScope,
    meta: &AssetMeta,
    cancelled: &AtomicBool,
) -> Result<(AssetMeta, Vec<u8>), Error> {
    // Loading the independent media approval list may block. Do this on
    // the image thread before scheduling anything on the account worker.
    crate::media::refreshed().await;
    account.cosmetics.selected(
        scope,
        meta,
        !matches!(scope, AssetScope::Calendar { .. }) && prefer_hevc(),
        || !cancelled.load(Ordering::Acquire) && account.is_active(),
        |request| account.call(async move |a| a.advent(request).await),
    )
}

/// What opens the table's looks at its gateway.
#[derive(Clone)]
enum Pass {
    /// The seat of whoever plays there.
    Seat(Arc<GatewayHttp>, Zeroizing<String>),
    /// The session of an administrator who follows the game, renewed meanwhile.
    Follows(Administrators),
}

impl Pass {
    fn read<T>(
        &self,
        ask: impl FnOnce(&GatewayHttp, Eyes<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        match self {
            Self::Seat(http, bearer) => ask(http, Eyes::Seat(bearer.as_str())),
            Self::Follows(session) => {
                let session = (session.0)().ok_or(Error::Unavailable)?;
                let (http, eyes) = session.eyes();
                ask(http, eyes)
            }
        }
    }
}

#[derive(Resource)]
pub(super) struct HomeSeat {
    pass: Pass,
    origin: String,
    epoch: u64,
    game: Uuid,
}

impl HomeSeat {
    pub(super) fn matches(&self, origin: &str, epoch: u64, game: Uuid, bearer: &str) -> bool {
        self.origin == origin
            && self.epoch == epoch
            && self.game == game
            && matches!(&self.pass, Pass::Seat(_, held) if held.as_str() == bearer)
    }

    /// Whether an administrator follows `game` with it.
    fn follows(&self, origin: &str, epoch: u64, game: Uuid) -> bool {
        self.origin == origin
            && self.epoch == epoch
            && self.game == game
            && matches!(&self.pass, Pass::Follows(_))
    }

    /// The looks of the table of `ticket`, which an administrator follows.
    fn followed(ticket: &SeatTicket, epoch: u64, session: Administrators) -> Option<Self> {
        Some(Self {
            pass: Pass::Follows(session),
            origin: ticket.gateway.clone(),
            epoch,
            game: Uuid::parse_str(&ticket.game_id).ok()?,
        })
    }

    /// The same once the session behind the followed game is at hand: the
    /// administration leaves it as a resource ([`Administrators`]).
    pub(super) fn follow(commands: &mut Commands, ticket: &SeatTicket, epoch: u64) {
        let ticket = ticket.clone();
        commands.queue(move |world: &mut World| {
            let session = world.get_resource::<Administrators>().cloned();
            if let Some(home) = session.and_then(|of| Self::followed(&ticket, epoch, of)) {
                world.insert_resource(home);
            }
        });
    }

    pub(super) fn from_ticket(ticket: &SeatTicket, epoch: u64) -> Option<Self> {
        let game = Uuid::parse_str(&ticket.game_id).ok()?;
        if ticket.watch
            || game.get_version_num() != 7
            || game.get_variant() != uuid::Variant::RFC4122
            || ticket.seat_token.len() != 64
            || !ticket
                .seat_token
                .bytes()
                .all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f'))
        {
            return None;
        }
        let http = if ticket.gateway.starts_with("https://") {
            GatewayHttp::live(&ticket.gateway)
        } else {
            GatewayHttp::development(&ticket.gateway)
        }
        .ok()?;
        Some(Self {
            origin: ticket.gateway.clone(),
            epoch,
            game,
            pass: Pass::Seat(Arc::new(http), Zeroizing::new(ticket.seat_token.clone())),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Ranked(Id, u64),
    Home(Id, u64),
}
impl Scope {
    const fn id(self) -> Id {
        match self {
            Self::Ranked(id, _) | Self::Home(id, _) => id,
        }
    }

    /// How many refusals say that a follower is told nothing here. A gateway may
    /// refuse once because the administrator's session was just renewed; at Central
    /// each one counts against the address the client asks from.
    const fn noes(self) -> u8 {
        match self {
            Self::Ranked(..) => 1,
            Self::Home(..) => 3,
        }
    }
}

type Slot = (u8, Kind, AssetMeta);
enum Reply {
    Looks {
        seats: Box<[SeatLooks; 8]>,
        presented: bool,
    },
    File {
        selection: Box<(Slot, AssetMeta)>,
        bytes: Vec<u8>,
    },
    Unapproved(Box<Slot>),
}
type Answer = Result<Reply, Error>;

fn home_art(
    pass: &Pass,
    origin: &str,
    cache: &cache::Cache,
    game: Uuid,
    slot @ (seat, kind, asset): Slot,
    active: &AtomicBool,
) -> Answer {
    let current = || active.load(Ordering::Acquire);
    if !current() {
        return Err(Error::Conflict);
    }
    // This worker also serves guests with no account or local media cache.
    bevy::tasks::block_on(crate::media::refreshed());
    if !current() {
        return Err(Error::Conflict);
    }
    let rendition = if prefer_hevc()
        && let Some((primary, variant)) =
            pass.read(|http, eyes| http.advent_table_variants(game, eyes, (seat, kind)))?
    {
        cache::select(&asset, primary, variant)?
    } else {
        asset
    };
    if !crate::media::approved(&rendition.digest) {
        // The design is unavailable. Leave the default appearance in place
        // without resetting every other authorized seat on this table.
        return Ok(Reply::Unapproved(Box::new(slot)));
    }
    let bytes = cache.home(origin, &rendition, current, |cached| {
        pass.read(|http, eyes| {
            let slot = (seat, kind);
            if rendition == asset {
                http.advent_table_asset_if_changed(game, eyes, slot, &asset, cached, current)
            } else {
                http.advent_table_variant_if_changed(game, eyes, slot, &rendition, cached, current)
            }
        })
    })?;
    Ok(Reply::File {
        selection: Box::new((slot, rendition)),
        bytes,
    })
}

#[derive(Resource, Default)]
struct Bridge {
    scope: Option<Scope>,
    account: Option<central::Handle>,
    inbox: Option<Mutex<mpsc::Receiver<Answer>>>,
    active: Arc<AtomicBool>,
    next: Option<Instant>,
    look_sent: bool,
    known: Vec<Slot>,
    queue: VecDeque<Slot>,
    delivered: Vec<Slot>,
    /// How often in a row the answer was a no.
    refused: u8,
}

/// How soon the looks are asked for again.
const AGAIN: Duration = Duration::from_secs(5);
/// How soon for a table that is followed, once its server said no
/// [`Scope::noes`] times: one from before the question knows it no better in five
/// seconds, whatever it answers.
const LATER: Duration = Duration::from_secs(600);

#[derive(SystemParam)]
struct Outputs<'w> {
    looks: ResMut<'w, MatchLooks>,
    forget: MessageWriter<'w, ForgetMatch>,
    load: MessageWriter<'w, LoadScoped>,
    decode: MessageWriter<'w, DecodeCasual>,
}

impl Bridge {
    fn forget(&mut self, out: &mut Outputs) {
        if let Some(scope) = self.scope {
            out.forget.write(ForgetMatch(scope.id()));
        }
        self.known.clear();
        self.queue.clear();
        self.delivered.clear();
        *out.looks = MatchLooks::default();
    }

    fn reset(&mut self, next: Option<Scope>, account: Option<central::Handle>, out: &mut Outputs) {
        self.active.store(false, Ordering::Release);
        self.forget(out);
        *self = Self {
            scope: next,
            account,
            active: Arc::new(AtomicBool::new(true)),
            ..Default::default()
        };
    }

    fn apply(
        &mut self,
        scope: Scope,
        answer: Answer,
        followed: bool,
        out: &mut Outputs,
        now: Instant,
    ) {
        let table = scope.id();
        match answer {
            Ok(Reply::Looks { seats, presented }) => {
                self.look_sent |= presented;
                let mut slots = Vec::new();
                for (seat, looks) in (0u8..8).zip(seats.iter()) {
                    if let Some(a) = looks.sleeve {
                        slots.push((seat, Kind::Sleeve, a));
                    }
                    if let Some(a) = looks.playmat {
                        slots.push((seat, Kind::Playmat, a));
                    }
                }
                if self.known != slots {
                    // A revoked or replaced slot must also drop its private texture.
                    if self.known.iter().any(|s| !slots.contains(s)) {
                        self.forget(out);
                    }
                    *out.looks = MatchLooks::participant(table, slots.iter().copied());
                    self.known = slots;
                }
                for &(seat, kind, asset) in &self.known {
                    let slot = (seat, kind, asset);
                    match scope {
                        Scope::Ranked(..) => {
                            out.load.write(LoadScoped {
                                scope: AssetScope::Equipped {
                                    match_id: table,
                                    seat,
                                    kind,
                                },
                                asset,
                            });
                        }
                        Scope::Home(..)
                            if !self.delivered.contains(&slot) && !self.queue.contains(&slot) =>
                        {
                            self.queue.push_back(slot);
                        }
                        Scope::Home(..) => {}
                    }
                }
                self.refused = 0;
                self.next = Some(now + AGAIN);
            }
            Ok(Reply::File { selection, bytes }) if self.known.contains(&selection.0) => {
                let ((seat, kind, asset), rendition) = *selection;
                out.decode.write(DecodeCasual {
                    scope: AssetScope::Equipped {
                        match_id: table,
                        seat,
                        kind,
                    },
                    asset,
                    rendition,
                    bytes,
                });
                self.delivered.push((seat, kind, asset));
            }
            Ok(Reply::File { .. }) => {}
            Ok(Reply::Unapproved(slot)) => {
                if self.known.contains(&slot) {
                    self.delivered.push(*slot);
                }
            }
            // The pictures of whoever plays go first: what is here stays.
            Err(Error::Busy) if followed => self.next = Some(now + AGAIN),
            Err(error) => {
                self.forget(out);
                self.next = Some(now + self.pause(scope, followed, error));
            }
        }
    }

    /// How long the looks are left alone after `error`.
    fn pause(&mut self, scope: Scope, followed: bool, error: Error) -> Duration {
        self.refused = match error {
            Error::Unavailable | Error::Busy => 0,
            _ => self.refused.saturating_add(1),
        };
        if followed && self.refused >= scope.noes() {
            LATER
        } else {
            AGAIN
        }
    }

    fn dispatch(
        &mut self,
        scope: Scope,
        home: Option<&HomeSeat>,
        look: Option<Equipment>,
        now: Instant,
    ) {
        let metadata = self.next.is_none_or(|time| now >= time);
        if !metadata && self.queue.is_empty() {
            return;
        }
        let (send, receive) = mpsc::sync_channel(1);
        let sent = match scope {
            Scope::Ranked(match_id, _) => {
                let Some(account) = &self.account else { return };
                let look = look.filter(|_| !self.look_sent);
                account.submit(async move |a| {
                    // Dressing failures are cosmetic; a participant can still
                    // see other authorized seats and play the game.
                    let presented = match look {
                        None => true,
                        Some(look) => matches!(
                            a.advent(advent::Request::Present { match_id, look }).await,
                            Ok(advent::Response::Presented)
                        ),
                    };
                    let result = a
                        .advent(advent::Request::TableLooks { match_id })
                        .await
                        .and_then(|r| {
                            let advent::Response::TableLooks { seats } = r else {
                                return Err(Error::Rejected);
                            };
                            let mut all = [SeatLooks::default(); 8];
                            all[..2].copy_from_slice(seats.as_slice());
                            Ok(Reply::Looks {
                                seats: Box::new(all),
                                presented,
                            })
                        });
                    let _ = send.send(result);
                })
            }
            Scope::Home(..) => {
                let Some(home) = home else { return };
                let pass = home.pass.clone();
                let origin = home.origin.clone();
                let cache = self
                    .account
                    .as_ref()
                    .map_or_default(|a| a.cosmetics.clone());
                let game = home.game;
                let active = self.active.clone();
                let slot = if metadata {
                    None
                } else {
                    self.queue.pop_front()
                };
                std::thread::Builder::new()
                    .name("event-table-art".into())
                    .spawn(move || {
                        let result = match slot {
                            None => pass
                                .read(|http, eyes| http.advent_table_looks(game, eyes))
                                .map(|seats| Reply::Looks {
                                    seats: Box::new(seats),
                                    presented: false,
                                }),
                            Some(slot) => home_art(&pass, &origin, &cache, game, slot, &active),
                        };
                        let _ = send.send(result);
                    })
                    .is_ok()
            }
        };
        if sent {
            self.inbox = Some(Mutex::new(receive));
        } else {
            self.next = Some(now + Duration::from_secs(1));
        }
    }
}

fn poll(
    state: Res<LobbyState>,
    phase: Res<State<DuelPhase>>,
    ranked: Option<Res<RankedSocket>>,
    home: Option<Res<HomeSeat>>,
    watched: Option<Res<super::manage::watched::Watched>>,
    mut bridge: ResMut<Bridge>,
    mut out: Outputs,
) {
    let playing = matches!(*phase.get(), DuelPhase::Opening | DuelPhase::Playing);
    let account = state.central_handle().filter(central::Handle::is_active);
    let scope = if playing {
        // Its two players see the looks of a ranked match, and an administrator
        // who follows it.
        let shown = ranked
            .as_deref()
            .map(|r| (r.match_id, r.generation))
            .or_else(|| Some((watched.as_deref()?.ranked()?.id, 0)));
        if let Some((id, generation)) = shown {
            account.as_ref().map(|_| Scope::Ranked(id, generation))
        } else {
            home.as_deref()
                .filter(|h| {
                    matches!(state.lobby.screen(),baylee_client_core::lobby::Screen::Seated(s)
                    if !s.local && Uuid::try_parse(&s.game_id).is_ok_and(|g| if s.watching() {
                        h.follows(&state.gateway, state.gateway_epoch, g)
                    } else {
                        h.matches(&state.gateway, state.gateway_epoch, g, &s.seat_token)
                    }))
                })
                .map(|h| Scope::Home(*h.game.as_bytes(), h.epoch))
        }
    } else {
        None
    };
    let same_account = match (&bridge.account, &account) {
        (None, None) => true,
        (Some(a), Some(b)) => a.same_session(b),
        _ => false,
    };
    let replaced_home = matches!(scope, Some(Scope::Home(..)))
        && home.as_ref().is_some_and(DetectChanges::is_changed);
    if replaced_home
        || scope != bridge.scope
        || !same_account && (bridge.scope.is_some() || scope.is_some())
    {
        bridge.reset(scope, account, &mut out);
    }
    let Some(scope) = scope else { return };
    let now = Instant::now();
    if let Some(receive) = bridge.inbox.as_mut() {
        let result = match receive.get_mut().map(|rx| rx.try_recv()) {
            Ok(Ok(answer)) => answer,
            Ok(Err(mpsc::TryRecvError::Empty)) => return,
            _ => Err(Error::Unavailable),
        };
        bridge.inbox = None;
        // A seat has the socket of its ranked match, or its own secret.
        let followed = ranked.is_none()
            && home
                .as_ref()
                .is_none_or(|home| matches!(home.pass, Pass::Follows(_)));
        bridge.apply(scope, result, followed, &mut out, now);
    }
    bridge.dispatch(
        scope,
        home.as_deref(),
        ranked.as_deref().and_then(|r| r.look),
        now,
    );
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Bridge>()
        .init_resource::<MatchLooks>()
        .add_systems(Update, poll);
    app.add_systems(OnEnter(DuelPhase::Finished), clear_home);
    app.add_systems(OnEnter(DuelPhase::Closed), clear_home);
}
fn clear_home(mut commands: Commands) {
    commands.remove_resource::<HomeSeat>();
    commands.remove_resource::<Administrators>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::PlayerId;

    #[test]
    fn ordinary_art_uses_only_the_origin_epoch_and_capability_of_its_actual_home_seat() {
        let game = Uuid::now_v7();
        let mut t = SeatTicket {
            gateway: "http://127.0.0.1:49134".into(),
            game_id: game.to_string(),
            seat: PlayerId::new(0),
            seat_token: "a".repeat(64),
            watch: false,
        };
        let h = HomeSeat::from_ticket(&t, 4).unwrap();
        assert!(h.matches(&t.gateway, 4, game, &t.seat_token));
        assert!(!h.matches("http://127.0.0.1:49135", 4, game, &t.seat_token));
        assert!(!h.matches(&t.gateway, 5, game, &t.seat_token));
        assert!(!h.matches(&t.gateway, 4, Uuid::now_v7(), &t.seat_token));
        assert!(!h.matches(&t.gateway, 4, game, &"b".repeat(64)));
        t.watch = true;
        assert!(HomeSeat::from_ticket(&t, 4).is_none());
        t.watch = false;
        t.gateway = "http://foreign.invalid".into();
        assert!(HomeSeat::from_ticket(&t, 4).is_none());
    }

    /// A gateway from before followed tables were dressed is asked thrice and then
    /// left alone; the seat of a player asks on, as it always did.
    #[test]
    fn a_server_that_says_no_to_a_follower_is_asked_later() {
        let mut bridge = Bridge::default();
        let home = Scope::Home([7; 16], 1);
        let mut pause = |followed, error| bridge.pause(home, followed, error);
        assert_eq!(pause(true, Error::Rejected), AGAIN);
        assert_eq!(pause(true, Error::Unavailable), AGAIN, "that is no answer");
        assert_eq!(pause(true, Error::Rejected), AGAIN);
        assert_eq!(pause(true, Error::Conflict), AGAIN);
        assert_eq!(pause(true, Error::Rejected), LATER);
        assert_eq!(pause(true, Error::Rejected), LATER);
        assert_eq!(pause(false, Error::Rejected), AGAIN);
    }

    /// What Central refuses to a follower of a ranked match is not asked for again
    /// within ten minutes; its player asks on.
    #[test]
    fn a_refused_question_of_a_follower_is_not_repeated_within_the_pause() {
        use bevy::ecs::system::RunSystemOnce as _;
        let mut app = App::new();
        app.init_resource::<Bridge>()
            .init_resource::<MatchLooks>()
            .add_message::<ForgetMatch>()
            .add_message::<LoadScoped>()
            .add_message::<DecodeCasual>();
        let (owner, jobs) = central::Handle::queued_for_test();
        let jobs = Mutex::new(jobs);
        let start = Instant::now();
        let at = move |secs| start + Duration::from_secs(secs);
        app.world_mut()
            .run_system_once(move |mut bridge: ResMut<Bridge>, mut out: Outputs| {
                let scope = Scope::Ranked([7; 16], 0);
                bridge.reset(Some(scope), Some(owner.clone()), &mut out);
                let asked = |bridge: &mut Bridge, secs| {
                    bridge.dispatch(scope, None, None, at(secs));
                    bridge.inbox = None;
                    jobs.lock().unwrap().try_iter().count()
                };
                assert_eq!(asked(&mut bridge, 0), 1);
                bridge.apply(scope, Err(Error::Rejected), true, &mut out, at(0));
                for secs in [1, 5, 60, 599] {
                    assert_eq!(asked(&mut bridge, secs), 0, "after {secs} s");
                }
                assert_eq!(asked(&mut bridge, 600), 1);
                bridge.apply(scope, Err(Error::Rejected), false, &mut out, at(600));
                assert_eq!(asked(&mut bridge, 604), 0);
                assert_eq!(asked(&mut bridge, 605), 1);
            })
            .unwrap();
    }

    /// A followed table is dressed with the administrator's session, which no
    /// seat's secret stands in for, and only while there is one.
    #[test]
    fn a_followed_table_is_dressed_with_the_administrators_session() {
        let game = Uuid::now_v7();
        let ticket = SeatTicket {
            gateway: "http://127.0.0.1:49134".into(),
            game_id: game.to_string(),
            seat: PlayerId::new(0),
            seat_token: String::new(),
            watch: true,
        };
        let mut world = World::new();
        HomeSeat::follow(&mut world.commands(), &ticket, 4);
        world.flush();
        assert!(!world.contains_resource::<HomeSeat>(), "nobody administers");
        world.insert_resource(Administrators(Arc::new(|| None)));
        HomeSeat::follow(&mut world.commands(), &ticket, 4);
        world.flush();
        let home = world.resource::<HomeSeat>();
        assert!(home.follows(&ticket.gateway, 4, game));
        assert!(!home.follows("http://127.0.0.1:49135", 4, game));
        assert!(!home.follows(&ticket.gateway, 5, game));
        assert!(!home.follows(&ticket.gateway, 4, Uuid::now_v7()));
        assert!(!home.matches(&ticket.gateway, 4, game, ""));
        let read = home.pass.read(|_, _| Ok(()));
        assert!(matches!(read, Err(Error::Unavailable)), "no session yet");
    }
}
