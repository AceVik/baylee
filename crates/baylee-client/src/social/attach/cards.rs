//! The registry changes with the language and the catalogue. A new table
//! frame changes only the small list of visible cards.
use super::{ChatUi, Field, Kind, LobbyState, SocialHost, window};
use crate::social::{rows::ChatCardLink, zoom::zpx};
use crate::{
    Duel, DuelPhase,
    lobby::{self, Mailbox},
    settings::store,
};
use baylee_client_core::social::{Attachment, Body, BodyPrint};
use baylee_client_core::{
    PoolCard, Zone,
    social::compose::{Nearby, RECENT},
};
use bevy::prelude::*;

/// A full thumbnail keeps the credit on the frame. Only the local registry
/// and a checked edition can supply keys for the existing art cache.
pub(in crate::social) fn hover(id: u32, print: Option<&BodyPrint>) -> lobby::HoverCard {
    let Some(p) = print.filter(|p| p.valid()) else {
        return lobby::hover_of_index(id);
    };
    lobby::preview::hover_of_print(
        id,
        &baylee_core::deckrow::PrintChoice {
            scryfall_id: Some(p.scryfall_id.clone()),
            lang: Some(p.lang.clone()),
            ..default()
        },
    )
}

pub(in crate::social) fn picture(c: &mut Commands, parent: Entity, body: &Body) {
    let Some(Attachment::Card { card, print }) = &body.attachment else {
        return;
    };
    if baylee_cards::known(baylee_core::ids::CardIndex::new(*card)).is_none() {
        return;
    }
    let art = hover(*card, print.as_ref());
    if art.url.is_none() {
        return;
    }
    let id = lobby::thumbnails::spawn_sized(c, &art, zpx(112.), zpx(156.), zpx(6.));
    c.entity(id).insert((
        Pickable::default(),
        ChatCardLink {
            card: *card,
            face: 0,
            print: print.clone(),
        },
        art,
    ));
    c.entity(parent).add_child(id);
}

#[derive(Default)]
pub(in crate::social) struct Feed {
    account: Option<u64>,
    catalog: Option<(u64, bool, usize)>,
    visible: Option<u64>,
    recent: Vec<u32>,
}

fn recent(name: &str) -> Vec<u32> {
    store::read_named(name)
        .filter(|s| s.len() <= 512)
        .and_then(|s| serde_json::from_str::<Vec<u32>>(&s).ok())
        .filter(|ids| ids.len() <= RECENT)
        .unwrap_or_default()
}

fn visible(
    duel: Option<&Duel>,
    texts: Option<&crate::cardtext::CardTexts>,
    lobby: Option<&LobbyState>,
) -> Vec<u32> {
    let Some(duel) = duel else { return Vec::new() };
    let mut seen = std::collections::BTreeSet::new();
    crate::report::references(Some(duel), texts, lobby)
        .cards
        .into_iter()
        .filter(|c| c.zone.is_some() && seen.insert(c.card.get()))
        .map(|c| c.card.get())
        .collect()
}

fn own(duel: Option<&Duel>, lobby: Option<&LobbyState>) -> Vec<u32> {
    let local = duel.map_or(&[][..], |d| d.own_deck.as_slice());
    let list = if local.is_empty() {
        lobby.map_or(&[][..], |l| l.lobby.own_list())
    } else {
        local
    };
    if !list.is_empty() {
        return list.iter().map(|i| i.get()).collect();
    }
    let Some(builder) = lobby.map(|l| l.lobby.builder()) else {
        return Vec::new();
    };
    builder
        .entries(Zone::Main)
        .iter()
        .filter_map(|e| builder.card(e.slot))
        .map(|r| r.index)
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub(in crate::social) fn feed(
    mut host: ResMut<SocialHost>,
    ui: Res<ChatUi>,
    duel: Option<Res<Duel>>,
    texts: Option<Res<crate::cardtext::CardTexts>>,
    mut lobby: Option<ResMut<LobbyState>>,
    mailbox: Option<Res<Mailbox>>,
    phase: Option<Res<State<DuelPhase>>>,
    mut fed: Local<Feed>,
) {
    let Some(m) = host.bypass_change_detection().machine.as_mut() else {
        *fed = Feed::default();
        return;
    };
    let account = window::key_of(&(&m.me().gateway, &m.me().tag));
    let local = !m.me().guest && !m.me().gateway.is_empty() && !cfg!(test);
    if fed.account != Some(account) {
        let ids = if local {
            recent(&format!("chat-links-{account:016x}.json"))
        } else {
            Vec::new()
        };
        *fed = Feed {
            account: Some(account),
            recent: ids.clone(),
            ..default()
        };
        if !ids.is_empty() {
            m.composer_mut().set_nearby(Nearby {
                recent: ids,
                ..default()
            });
        }
    }
    let ids = &m.composer().nearby().recent;
    if ids != &fed.recent {
        if local && let Ok(json) = serde_json::to_string(ids) {
            store::write_named(&format!("chat-links-{account:016x}.json"), &json);
        }
        fed.recent.clone_from(ids);
    }
    if !ui.typing
        || ui.field != Field::Composer
        || (lobby.is_none() && !m.composer().candidates().cards.is_empty())
    {
        return;
    }
    if m.composer()
        .suggestions()
        .is_some_and(|s| s.kind == Kind::Card)
        && let (Some(state), Some(mail)) = (lobby.as_deref_mut(), mailbox.as_deref())
        && (!state.lobby.builder().loaded() || !state.lobby.builder().pool_facts_asked())
    {
        lobby::chat_pool(state, mail);
    }
    let builder = lobby.as_ref().map(|l| l.lobby.builder());
    let pool = builder.map_or(&[][..], |b| b.pool());
    let facts = builder.and_then(|b| b.pool_facts()).cloned();
    let revision = (
        builder.map_or(0, baylee_client_core::DeckBuilder::pool_revision),
        facts.is_some(),
        pool.len(),
    );
    if fed.catalog != Some(revision) || m.composer().candidates().cards.is_empty() {
        let rows = if pool.is_empty() {
            baylee_cards::pool::every_row()
                .iter()
                .map(PoolCard::from_registry)
                .collect()
        } else {
            pool.to_vec()
        };
        m.composer_mut().set_pool(rows, facts);
        fed.catalog = Some(revision);
    }
    let duel = duel
        .as_deref()
        .filter(|_| phase.is_some_and(|p| *p.get() != DuelPhase::Closed));
    let now = window::key_of(&(
        duel.and_then(|d| d.view.as_ref()).map(|v| v.seq),
        texts.as_ref().map(|t| t.generation()),
        revision,
        builder.map(baylee_client_core::DeckBuilder::changes),
        lobby.as_ref().map(|l| l.lobby.own_list()),
        duel.map(|d| &d.own_deck),
    ));
    if fed.visible != Some(now) {
        let mut near = m.composer().nearby().clone();
        if !cfg!(feature = "dev-control") || !m.me().gateway.is_empty() || duel.is_some() {
            near.table = visible(duel, texts.as_deref(), lobby.as_deref());
        }
        let deck = own(duel, lobby.as_deref());
        if !deck.is_empty() {
            near.deck = deck;
        }
        m.composer_mut().set_nearby(near);
        fed.visible = Some(now);
    }
}
