//! A named visit to a ranked duel. The seat stays pseudonymous in the
//! lobby and the record. Only the social socket holds the player's offer.
use crate::{LobbyState, Shared, lobby::LobbyGame, ranked::Binding, sessions::Live};
use baylee_protocol::social::{Down, Status, ranked_table};

pub(in crate::social) struct RankedOffer {
    game: String,
    session: Vec<u8>,
    tag: i32,
}

pub(crate) fn ranked_duel(game: &LobbyGame) -> Option<Binding> {
    game.ranked.filter(|_| {
        game.state == LobbyState::Playing
            && game.seats.len() == 2
            && game.password_hash.is_none()
            && game.world.is_none()
            && game.challenge.is_none()
            && game.lab.is_none()
            && game.pod.is_empty()
            && !game.restored()
            && !game.is_tower()
    })
}

pub(super) fn here(state: &Shared, id: &str) -> Option<Binding> {
    let lobby = state.lobby.lock();
    let game = lobby.games.get(id)?;
    ranked_duel(game).filter(|_| !crate::moderation::two_hosts(game))
}

pub(super) async fn offer(state: &Shared, live: &Live, id: &str, binding: Binding) -> Option<Down> {
    let tag = live.signed()?.contact_tag?;
    let bridge = state.central.get()?;
    if !bridge.ranked_watch(binding.id, id, live.key(), None).await
        || !live.stands(crate::sessions::now())
        || here(state, id)?.id != binding.id
    {
        return None;
    }
    let mut hub = state.social.hub.lock();
    let online = hub.online.get_mut(live.account())?;
    if online.status == Status::Invisible || online.sharing != Some((true, true)) {
        return None;
    }
    online.ranked_offer = Some(RankedOffer {
        game: id.into(),
        session: live.key().to_vec(),
        tag,
    });
    Some(Down::WatchOffer {
        game: id.into(),
        previous: None,
        name: ranked_table(binding.format_key())?.into(),
        seats: 2,
    })
}

/// Check the exact home session again after every wait. A local tag
/// reassignment cannot transfer the offer to a different account.
pub(super) fn current(
    state: &Shared,
    game: &str,
    binding: Binding,
    player: &str,
) -> Option<(Vec<u8>, i32)> {
    if here(state, game)?.id != binding.id {
        return None;
    }
    let (key, tag) = {
        let hub = state.social.hub.lock();
        let offer = hub.online.get(player)?.ranked_offer.as_ref()?;
        if offer.game != game {
            return None;
        }
        (offer.session.clone(), offer.tag)
    };
    (super::signed_tag(&state.sessions, &key, player) == Some(tag)).then_some((key, tag))
}

pub(super) async fn allowed(
    state: &Shared,
    game: &str,
    binding: Binding,
    player: &str,
    viewer: &[u8],
) -> bool {
    let Some((key, _)) = current(state, game, binding, player) else {
        return false;
    };
    let Some(bridge) = state.central.get() else {
        return false;
    };
    bridge
        .ranked_watch(binding.id, game, &key, Some(viewer))
        .await
}

pub(super) async fn until_refused(
    state: &Shared,
    game: &str,
    binding: Option<Binding>,
    player: &str,
    live: &Live,
) {
    let Some(binding) = binding else {
        return std::future::pending().await;
    };
    loop {
        tokio::time::sleep(super::RENEW).await;
        if !allowed(state, game, binding, player, live.key()).await {
            return;
        }
    }
}
