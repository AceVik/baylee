//! The desktop's way to what a table wears: a thread that waits for the network, and
//! the encoded pictures on disk.
pub(in crate::lobby) mod cache;

use super::{Answer, HomeSeat, Reply, Slot, central};
use crate::{lobby::manage::Administrators, net::SeatTicket};
use baylee_account::{
    Error, Eyes, GatewayHttp,
    advent::{self, AssetMeta, AssetScope, SeatLooks},
};
use bevy::prelude::*;
use std::{
    future::{Future, ready},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use uuid::Uuid;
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
pub(in crate::lobby) async fn load_asset(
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
pub(super) enum Pass {
    /// The seat of whoever plays there.
    Seat(Arc<GatewayHttp>, Zeroizing<String>),
    /// The session of an administrator who follows the game, renewed meanwhile.
    Follows(Administrators),
}

impl Pass {
    /// The seat of `ticket` at its gateway.
    pub(super) fn seat(ticket: &SeatTicket) -> Option<Self> {
        let http = if ticket.gateway.starts_with("https://") {
            GatewayHttp::live(&ticket.gateway)
        } else {
            GatewayHttp::development(&ticket.gateway)
        }
        .ok()?;
        let bearer = Zeroizing::new(ticket.seat_token.clone());
        Some(Self::Seat(Arc::new(http), bearer))
    }

    pub(super) fn is_seat(&self, bearer: &str) -> bool {
        matches!(self, Self::Seat(_, held) if held.as_str() == bearer)
    }

    /// Whether an administrator follows the game with it.
    pub(super) const fn follows(&self) -> bool {
        matches!(self, Self::Follows(_))
    }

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

impl HomeSeat {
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
    pub(in crate::lobby) fn follow(commands: &mut Commands, ticket: &SeatTicket, epoch: u64) {
        let ticket = ticket.clone();
        commands.queue(move |world: &mut World| {
            let session = world.get_resource::<Administrators>().cloned();
            if let Some(home) = session.and_then(|of| Self::followed(&ticket, epoch, of)) {
                world.insert_resource(home);
            }
        });
    }
}

/// The session of an administrator goes with the table they followed.
pub(super) fn leave(commands: &mut Commands) {
    commands.remove_resource::<Administrators>();
}

/// What the seats of `game` wear.
pub(super) fn looks(
    pass: &Pass,
    _: &str,
    game: Uuid,
) -> impl Future<Output = Result<[SeatLooks; 8], Error>> + use<> {
    ready(pass.read(|http, eyes| http.advent_table_looks(game, eyes)))
}

pub(super) async fn home_art(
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
    crate::media::refreshed().await;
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

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::PlayerId;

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
