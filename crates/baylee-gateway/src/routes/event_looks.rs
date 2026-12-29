//! Surface appearance travels outside the rules and view streams. A guest can
//! see their opponents' selected sleeves using the same seat as their game socket.
use crate::{
    ErrorBody, HeaderMap, Json, Path, Shared, State, StatusCode, bearer_token, err,
    lobby::{LobbyGame, LobbyState},
    seat_of_token,
    sessions::Live,
};
use central_api::{
    advent::{
        self,
        table::{HostRequest, HostResponse, Proof, Worn},
    },
    ranked::SeatProof,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Weak},
    time::{Duration, Instant},
};
use uuid::Uuid;

type Failure = (StatusCode, Json<ErrorBody>);
pub(super) const PRIVATE: [(axum::http::HeaderName, &str); 1] =
    [(axum::http::header::CACHE_CONTROL, "private, no-store")];

pub(crate) fn accepts_framing(headers: &HeaderMap) -> bool {
    let mut values = headers.get_all(advent::framing::CAPABILITY_HEADER).iter();
    matches!((values.next(), values.next()), (Some(value), None) if value.as_bytes() == b"1")
}
// Media traffic uses at most three of this host's sixteen Central exchange
// slots, leaving room for other operations and revocation synchronization.
static EXCHANGES: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(3);

#[derive(Default)]
pub(crate) struct Looks {
    seats: BTreeMap<usize, Presented>,
    sequence: u64,
    latest: BTreeMap<usize, u64>,
    closure: Option<(Weak<crate::central::Bridge>, advent::Id)>,
}

pub(super) struct Presented {
    pub(super) worn: Worn,
    proof: Proof,
    live: Weak<Live>,
    until: Instant,
}

pub(super) fn participant(game: &LobbyGame, seat: usize) -> bool {
    game.ranked.is_none()
        && game.world.is_none()
        && game.challenge.is_none()
        && game.state == LobbyState::Playing
        && game
            .seats
            .get(seat)
            .is_some_and(|chair| chair.account_id.is_some() && !chair.participation_ended)
}

impl Looks {
    pub(crate) fn finish(&mut self) {
        self.seats.clear();
        self.latest.clear();
        let Some((bridge, game)) = self.closure.take() else {
            return;
        };
        if let (Some(bridge), Ok(runtime)) =
            (bridge.upgrade(), tokio::runtime::Handle::try_current())
        {
            runtime.spawn(async move {
                // A crash or unavailable Central is covered by the grant and receipt expiries.
                let _ = bridge.casual_appearance(HostRequest::Closed { game }).await;
            });
        }
    }
    pub(super) fn get(&self, game: &LobbyGame, seat: usize) -> Option<&Presented> {
        if !participant(game, seat) {
            return None;
        }
        let item = self.seats.get(&seat)?;
        let owner = item.live.upgrade()?;
        let chair = game.seats.get(seat)?;
        (Instant::now() < item.until
            && owner.stands(crate::sessions::now())
            && chair.central_session.as_deref() == Some(owner.key())
            && chair.account_id.as_deref() == Some(owner.account()))
        .then_some(item)
    }
}

impl Drop for Looks {
    fn drop(&mut self) {
        self.finish();
    }
}

fn denied() -> Failure {
    err(StatusCode::FORBIDDEN, "appearance unavailable at this seat")
}
/// One of the exchanges, where `spare` others are left free beside it.
fn capacity_beside(
    exchanges: &tokio::sync::Semaphore,
    spare: u32,
) -> Result<tokio::sync::SemaphorePermit<'_>, Failure> {
    let mut taken = exchanges
        .try_acquire_many(1 + spare)
        .map_err(|_| err(StatusCode::TOO_MANY_REQUESTS, "appearance service busy"))?;
    let one = taken.split(1);
    drop(taken);
    one.ok_or_else(|| err(StatusCode::TOO_MANY_REQUESTS, "appearance service busy"))
}
fn capacity() -> Result<tokio::sync::SemaphorePermit<'static>, Failure> {
    capacity_beside(&EXCHANGES, 0)
}
struct Viewer {
    seat: usize,
    live: Arc<Live>,
    hash: String,
}
impl Viewer {
    async fn read(state: &Shared, game: &str, headers: &HeaderMap) -> Result<Self, Failure> {
        if state
            .tower
            .as_ref()
            .is_some_and(|tower| tower.game(game).is_some())
        {
            return Err(denied());
        }
        let token = bearer_token(headers).ok_or_else(denied)?;
        let hash = crate::auth::token_hash(token);
        let seat = {
            let lobby = state.lobby.lock();
            let table = lobby.games.get(game).ok_or_else(denied)?;
            seat_of_token(table, token)
                .filter(|&n| participant(table, n))
                .ok_or_else(denied)?
        };
        let grant = super::seat_socket::SeatAuthorization::read(state, game, seat, &hash)
            .ok_or_else(denied)?;
        let live = grant.session(state, game, seat).await.ok_or_else(denied)?;
        Ok(Self { seat, live, hash })
    }
    fn seated(&self, game: &LobbyGame) -> bool {
        participant(game, self.seat)
            && self.live.stands(crate::sessions::now())
            && game.seats[self.seat].seat_token_hash.as_deref() == Some(self.hash.as_str())
            && game.seats[self.seat].account_id.as_deref() == Some(self.live.account())
    }
    fn sid(&self) -> Option<SeatProof> {
        let signed = self.live.signed()?;
        if signed.admin || signed.ranked_match.is_some() {
            return None;
        }
        crate::ranked::played::proof(self.live.key())
    }
}

/// @description A temporary table invitation returned to the wearer by Central.
/// @openapi
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PresentLook {
    /// @description Secret proof from the wearer's current native session, or null to remove the appearance.
    proof: Option<Proof>,
}

/// @route POST /games/{id}/event-look
/// @scope public
/// @summary Present equipped event rewards to this table
/// @description Confirm the wearer's short-lived invitation for the actual chair in a running casual game.
/// @tag Lobby
/// @security `seatToken`
/// @operation-id `present_event_look`
/// @path-param id: String "The game's id"
/// @body `$PresentLook`
/// @return 204: "The selected event surfaces are visible to the game's participants"
pub(crate) async fn present(
    State(state): State<Shared>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<PresentLook>,
) -> Result<StatusCode, Failure> {
    let viewer = Viewer::read(&state, &id, &headers).await?;
    let admission = viewer.sid().ok_or_else(denied)?;
    let game = Uuid::parse_str(&id).map_err(|_| denied())?.into_bytes();
    let bridge = state.central.get().ok_or_else(denied)?;
    let _slot = capacity()?;
    let started = Instant::now();
    let (sequence, proof) = {
        let mut lobby = state.lobby.lock();
        let table = lobby
            .games
            .get_mut(&id)
            .filter(|table| viewer.seated(table))
            .ok_or_else(denied)?;
        let looks = &mut table.event_looks;
        looks.sequence = looks.sequence.checked_add(1).ok_or_else(denied)?;
        looks.latest.insert(viewer.seat, looks.sequence);
        let Some(proof) = body.proof else {
            looks.seats.remove(&viewer.seat);
            return Ok(StatusCode::NO_CONTENT);
        };
        looks.closure = Some((Arc::downgrade(&bridge), game));
        (looks.sequence, proof)
    };
    let request = HostRequest::Confirm {
        game,
        seat: u8::try_from(viewer.seat).map_err(|_| denied())?,
        proof: proof.clone(),
        admission,
    };
    let HostResponse::Confirmed { worn, valid_for } = bridge
        .casual_appearance(request)
        .await
        .map_err(|code| err(code, "appearance unavailable"))?
    else {
        return Err(denied());
    };
    let until = started + Duration::from_secs(u64::from(valid_for.min(600)));
    let mut lobby = state.lobby.lock();
    let table = lobby
        .games
        .get_mut(&id)
        .filter(|table| viewer.seated(table))
        .ok_or_else(denied)?;
    if table.event_looks.latest.get(&viewer.seat) != Some(&sequence) || until <= Instant::now() {
        return Err(denied());
    }
    table.event_looks.seats.insert(
        viewer.seat,
        Presented {
            proof,
            worn,
            live: Arc::downgrade(&viewer.live),
            until,
        },
    );
    Ok(StatusCode::NO_CONTENT)
}

/// @description A released appearance on one of the participants' chairs.
/// @openapi
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EventArt {
    /// @description Wearer's seat index.
    seat: u8,
    /// @description Which equipped surface to read.
    kind: advent::Kind,
    /// @description Aligned offset in bytes.
    offset: u32,
    /// @description Optional digest of the previously authorized image at offset zero.
    cached: Option<advent::Digest>,
    /// @description Set true at offset zero without cached or digest to read metadata only.
    variants: Option<bool>,
    /// @description Select one authorized rendition by its digest on every page, including a cache check.
    digest: Option<advent::Digest>,
}

impl EventArt {
    fn host_request(&self, game: advent::Id, proof: Proof) -> Result<HostRequest, Failure> {
        let Self {
            seat,
            kind,
            offset,
            cached,
            variants,
            digest,
        } = *self;
        if variants == Some(true) {
            if offset != 0 || cached.is_some() || digest.is_some() {
                return Err(err(StatusCode::BAD_REQUEST, "expected metadata request"));
            }
            return Ok(HostRequest::Variants {
                game,
                seat,
                kind,
                proof,
            });
        }
        if let Some(digest) = digest {
            if cached.is_some_and(|known| offset != 0 || known != digest) {
                return Err(err(StatusCode::BAD_REQUEST, "invalid image cache selector"));
            }
            return Ok(HostRequest::ArtVariant {
                game,
                seat,
                kind,
                proof,
                digest,
                offset,
                cached,
            });
        }
        Ok(HostRequest::Art {
            game,
            seat,
            kind,
            proof,
            offset,
            cached,
        })
    }

    fn reply(&self, answer: HostResponse) -> Result<advent::Response, Failure> {
        if self.variants == Some(true) {
            return match answer {
                HostResponse::Variants { asset, hevc } => {
                    Ok(advent::Response::Variants { asset, hevc })
                }
                _ => Err(denied()),
            };
        }
        match answer {
            HostResponse::Asset { page }
                if page.offset == self.offset
                    && self.digest.is_none_or(|d| d == page.asset.digest) =>
            {
                Ok(advent::Response::Asset { page })
            }
            HostResponse::Cached { asset }
                if self.offset == 0 && self.cached == Some(asset.digest) =>
            {
                Ok(advent::Response::Cached { asset })
            }
            _ => Err(denied()),
        }
    }
}

/// @route POST /games/{id}/event-art
/// @scope public
/// @summary Read a current participant's equipped event image
/// @description Return the available formats, one authorized page or a validated cache digest after checking the viewer and wearer.
/// @tag Lobby
/// @security `seatToken`
/// @operation-id `read_event_art`
/// @path-param id: String "The game's id"
/// @header-param baylee-mat-framing: String optional `pattern=^1$` "Send 1 once to receive available playmat composition with image pages and cache hits"
/// @body `$EventArt`
/// @return 200: `$EventArtReply` "The authorized descriptors, chunk or validated cache entry"
/// @return 400: `$ErrorBody` "The selected format, metadata or cache parameters conflict"
/// @return 403: `$ErrorBody` "There is no current appearance for this seat"
pub(crate) async fn art(
    State(state): State<Shared>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<EventArt>,
) -> Result<impl axum::response::IntoResponse, Failure> {
    let viewer = Viewer::read(&state, &id, &headers).await?;
    read_art(&state, &id, &headers, &body, 0, |game| viewer.seated(game)).await
}

/// One page of what a seat of the game `id` wears, or what there is to read of
/// it, for whoever `may_see` it: asked before the picture is fetched and again
/// before it is given. It takes an exchange with Central only where `spare` are left
/// to others.
pub(crate) async fn read_art(
    state: &Shared,
    id: &str,
    headers: &HeaderMap,
    body: &EventArt,
    spare: u32,
    may_see: impl Fn(&LobbyGame) -> bool,
) -> Result<
    (
        [(axum::http::HeaderName, &'static str); 1],
        Json<advent::Response>,
    ),
    Failure,
> {
    let worn_seat = usize::from(body.seat);
    let proof = {
        let lobby = state.lobby.lock();
        let table = lobby
            .games
            .get(id)
            .filter(|game| may_see(game))
            .ok_or_else(denied)?;
        table
            .event_looks
            .get(table, worn_seat)
            .ok_or_else(denied)?
            .proof
            .clone()
    };
    let digest = proof.digest();
    let game = Uuid::parse_str(id).map_err(|_| denied())?.into_bytes();
    let _slot = capacity_beside(&EXCHANGES, spare)?;
    let bridge = state.central.get().ok_or_else(denied)?;
    let answer = bridge
        .casual_appearance(body.host_request(game, proof)?)
        .await
        .map_err(|code| err(code, "appearance unavailable"))?;
    let mut response = body.reply(answer)?;
    let lobby = state.lobby.lock();
    let table = lobby
        .games
        .get(id)
        .filter(|game| may_see(game))
        .ok_or_else(denied)?;
    if table
        .event_looks
        .get(table, worn_seat)
        .is_none_or(|item| item.proof.digest() != digest)
    {
        return Err(denied());
    }
    if !accepts_framing(headers) {
        response.omit_framing();
    }
    Ok((PRIVATE, Json(response)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query() -> EventArt {
        EventArt {
            seat: 1,
            kind: advent::Kind::Playmat,
            offset: 0,
            cached: None,
            variants: None,
            digest: None,
        }
    }

    /// Two administrators who follow tables leave an exchange to the players, and
    /// a player finds the last one.
    #[test]
    fn who_only_watches_leaves_the_last_exchange_to_the_players() {
        let exchanges = tokio::sync::Semaphore::new(3);
        let first = capacity_beside(&exchanges, 1);
        let second = capacity_beside(&exchanges, 1);
        assert!(first.is_ok() && second.is_ok());
        assert_eq!(exchanges.available_permits(), 1);
        let third = capacity_beside(&exchanges, 1).err().map(|(code, _)| code);
        assert_eq!(third, Some(StatusCode::TOO_MANY_REQUESTS));
        assert_eq!(exchanges.available_permits(), 1, "a refusal keeps none");
        let player = capacity_beside(&exchanges, 0);
        assert!(player.is_ok());
        assert!(capacity_beside(&exchanges, 0).is_err());
        drop((first, second, player));
        assert_eq!(exchanges.available_permits(), 3);
    }

    #[test]
    fn metadata_and_pinned_pages_are_distinct_authorized_operations() {
        let proof = Proof::generate().unwrap();
        let id = Uuid::now_v7().into_bytes();
        let request = |body: &EventArt| body.host_request(id, proof.clone());
        assert!(matches!(request(&query()), Ok(HostRequest::Art { .. })));
        let mut metadata = query();
        metadata.variants = Some(true);
        assert!(matches!(
            request(&metadata),
            Ok(HostRequest::Variants { game, seat: 1, kind: advent::Kind::Playmat, proof: p })
                if game == id && p.digest() == proof.digest()
        ));
        metadata.cached = Some([1; 32]);
        assert!(request(&metadata).is_err());
        metadata.cached = None;
        metadata.offset = advent::PAGE_BYTES;
        assert!(request(&metadata).is_err());
        metadata.offset = 0;
        metadata.digest = Some([2; 32]);
        assert!(request(&metadata).is_err());
        metadata.variants = None;
        metadata.cached = Some([1; 32]);
        assert!(request(&metadata).is_err());
        metadata.cached = metadata.digest;
        assert!(matches!(
            request(&metadata),
            Ok(HostRequest::ArtVariant { game, seat: 1, kind: advent::Kind::Playmat, proof: p,
                digest, offset: 0, cached: Some(cached) })
                if game == id && p.digest() == proof.digest() && digest == cached && digest == [2; 32]
        ));
    }
}
