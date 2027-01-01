//! Resolve visible set/number rows against the active gateway's catalogue.
//! Never send an import, a card name or a pasted URL. One registry id at a
//! time, without opening a picker or widening a lookup to a third party.
use super::{HoverCard, Hovered, Under, hover_of_entry};
use crate::lobby::{LobbyEvent, LobbyRequest, LobbyState, Screen, http, thumbnails};
use baylee_client_core::deckbuilder::{PoolCard, Printing};
use baylee_core::deckrow::PrintChoice;
use bevy::{prelude::*, ui::CalculatedClip};
use std::collections::BTreeMap;
use std::sync::{Mutex, mpsc};

#[derive(Component)]
pub(crate) struct Edition {
    thumb: Entity,
    slot: usize,
    choice: PrintChoice,
    reading_back: Option<bool>,
}

pub(crate) fn track(
    commands: &mut Commands,
    row: Entity,
    thumb: Entity,
    slot: usize,
    choice: &PrintChoice,
) {
    if choice.scryfall_id.is_none() && choice.set.is_some() {
        commands.entity(row).insert(Edition {
            thumb,
            slot,
            choice: choice.clone(),
            reading_back: None,
        });
    }
}

/// The same set/number lookup for the large, pinned inspection view.
pub(crate) fn track_reader(
    commands: &mut Commands,
    image: Entity,
    slot: usize,
    choice: &PrintChoice,
    back: bool,
) {
    if choice.scryfall_id.is_none() && choice.set.is_some() {
        commands.entity(image).insert(Edition {
            thumb: image,
            slot,
            choice: choice.clone(),
            reading_back: Some(back),
        });
    }
}

fn matched<'a>(choice: &PrintChoice, prints: &'a [Printing]) -> Option<&'a Printing> {
    let set = choice.set.as_deref()?;
    let mut found = prints.iter().filter(|p| {
        set.eq_ignore_ascii_case(&p.set)
            && p.lang.eq_ignore_ascii_case(choice.lang_or_default())
            && choice
                .collector_number
                .as_ref()
                .is_none_or(|n| n.eq_ignore_ascii_case(&p.collector_number))
    });
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

fn art(card: &PoolCard, choice: &PrintChoice, prints: &[Printing]) -> Option<HoverCard> {
    let printing = matched(choice, prints)?;
    if !printing.oracle_id.is_empty()
        && !card.oracle_id.is_empty()
        && printing.oracle_id != card.oracle_id
    {
        return None;
    }
    let mut exact = choice.clone();
    exact.scryfall_id = Some(printing.scryfall_id.clone());
    let mut row = card.clone();
    if !printing.layout.is_empty() {
        row.has_back_image = printing.has_back_image();
    }
    let hover = hover_of_entry(&row, &exact);
    hover.url.as_ref()?;
    Some(hover)
}

#[derive(Default)]
pub(crate) struct Catalog {
    epoch: u64,
    known: BTreeMap<u32, Vec<Printing>>,
    stored: usize,
    pending: Option<(u32, Mutex<mpsc::Receiver<Vec<Printing>>>)>,
}

const MAX_REPLY: usize = 4 * 1024 * 1024;
const MAX_PRINTS: usize = 16_384;

/// Keep only art keys. In particular a long session should not retain
/// artists, card text, frame and finish lists for every basic land.
fn compact(printings: Vec<Printing>) -> Vec<Printing> {
    printings
        .into_iter()
        .map(|p| Printing {
            scryfall_id: p.scryfall_id,
            oracle_id: p.oracle_id,
            set: p.set,
            collector_number: p.collector_number,
            lang: p.lang,
            layout: p.layout,
            released_at: p.released_at,
            ..default()
        })
        .collect()
}

impl Catalog {
    /// Chat owns a separate, bounded cache. It never opens the builder's picker.
    pub(crate) fn for_chat(&mut self, state: &LobbyState, id: u32) -> Option<&[Printing]> {
        if self.epoch != state.gateway_epoch {
            *self = Self {
                epoch: state.gateway_epoch,
                ..default()
            };
        }
        self.poll();
        if !self.known.contains_key(&id) {
            self.ask(state, id);
        }
        self.known.get(&id).map(Vec::as_slice)
    }

    fn poll(&mut self) {
        let Some((id, inbox)) = &mut self.pending else {
            return;
        };
        match inbox
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .try_recv()
        {
            Err(mpsc::TryRecvError::Empty) => return,
            result => {
                let prints = result.unwrap_or_default();
                self.stored += prints.len();
                self.known.insert(*id, prints);
            }
        }
        self.pending = None;
    }

    fn ask(&mut self, state: &LobbyState, id: u32) {
        let Some(token) = state.lobby.token().filter(|t| !t.is_empty()) else {
            return;
        };
        if state.gateway.is_empty()
            || state.lobby.offline()
            || self.pending.is_some()
            || self.known.len() >= 256
            || self.stored >= MAX_PRINTS
        {
            return;
        }
        let (request, expect) = http::build(
            &state.gateway,
            Some(token),
            &state.lang,
            LobbyRequest::LoadPrintings { card: id },
        );
        let lang = state.lobby.lang();
        let (tx, rx) = mpsc::sync_channel(1);
        self.pending = Some((id, Mutex::new(rx)));
        let receive = move |result: ehttp::Result<ehttp::Response>| {
            if let Ok(response) = result
                && response.ok
                && response.bytes.len() <= MAX_REPLY
                && let LobbyEvent::Printings {
                    card, printings, ..
                } = http::decode(lang, expect, &response)
                && card == id
                && printings.len() <= MAX_PRINTS
                && printings.iter().all(|p| {
                    p.scryfall_id.len()
                        + p.oracle_id.len()
                        + p.set.len()
                        + p.collector_number.len()
                        + p.lang.len()
                        + p.layout.len()
                        + p.released_at.len()
                        <= 256
                })
            {
                let _ = tx.send(compact(printings));
            }
        };
        #[cfg(not(target_arch = "wasm32"))]
        crate::transport::fetch_limited(request, MAX_REPLY, receive);
        #[cfg(target_arch = "wasm32")]
        crate::transport::fetch(request, receive);
    }
}

type VisibleRows<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Edition,
        &'static mut HoverCard,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        Option<&'static CalculatedClip>,
    ),
>;

pub(in crate::lobby) fn resolve(
    mut commands: Commands,
    state: Res<LobbyState>,
    mut catalog: Local<Catalog>,
    mut hovered: ResMut<Hovered>,
    mut rows: VisibleRows<'_, '_>,
) {
    if state.gateway_epoch != catalog.epoch || !matches!(state.lobby.screen(), Screen::Build) {
        if catalog.pending.is_some()
            || !catalog.known.is_empty()
            || catalog.epoch != state.gateway_epoch
        {
            *catalog = Catalog {
                epoch: state.gateway_epoch,
                ..default()
            };
        }
        return;
    }
    catalog.poll();
    let deck = state.lobby.builder();
    if deck.limited().is_some() {
        return;
    }
    for (entity, edition, mut shown, node, transform, clip) in &mut rows {
        let Some(card) = deck
            .card(edition.slot)
            .filter(|c| Some(c.index) == shown.index)
        else {
            continue;
        };
        let bounds = Rect::from_center_size(transform.translation, node.size);
        if bounds.is_empty()
            || clip
                .and_then(crate::shellkit::clip_bounds)
                .is_some_and(|visible| bounds.intersect(visible).is_empty())
        {
            continue;
        }
        let Some(prints) = deck
            .cached_printings(card.index)
            .or_else(|| catalog.known.get(&card.index).map(Vec::as_slice))
        else {
            catalog.ask(&state, card.index);
            continue;
        };
        commands.entity(entity).try_remove::<Edition>();
        if let Some(resolved) = art(card, &edition.choice, prints)
            && resolved != *shown
        {
            if let Some(back) = edition.reading_back {
                thumbnails::reading(&mut commands, edition.thumb, &resolved, back);
            } else {
                thumbnails::replace(&mut commands, edition.thumb, &resolved);
            }
            if hovered.source == Some(entity) {
                hovered.card = Some(resolved.clone());
                hovered.epoch = hovered.epoch.wrapping_add(1);
            }
            if let Under::Row(row, original, _) = &mut hovered.under
                && *row == entity
            {
                original.clone_from(&resolved);
            }
            *shown = resolved;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_art_needs_an_unambiguous_print_and_keeps_finish_and_back() {
        let card = PoolCard {
            index: 42,
            oracle_id: "forest".into(),
            ..default()
        };
        let choice = PrintChoice {
            set: Some("M11".into()),
            collector_number: Some("247".into()),
            finish: Some(baylee_core::preset::Finish::Foil),
            ..default()
        };
        let id = "11111111-2222-4333-8444-555555555555";
        let print = Printing {
            scryfall_id: id.into(),
            set: "m11".into(),
            collector_number: "247".into(),
            lang: "en".into(),
            layout: "transform".into(),
            oracle_id: "forest".into(),
            ..default()
        };
        let mut other = print.clone();
        other.lang = "de".into();
        let preview = art(&card, &choice, &[other, print.clone()]).unwrap();
        assert!(preview.url.unwrap().contains(id));
        assert!(preview.back_url.unwrap().contains(id));
        assert_eq!(
            preview.finish,
            crate::buildui::treatment(baylee_core::preset::Finish::Foil)
        );
        assert!(art(&card, &choice, &[print.clone(), print.clone()]).is_none());
        assert!(
            art(
                &card,
                &choice,
                &[Printing {
                    oracle_id: "another".into(),
                    ..print
                }]
            )
            .is_none()
        );
        assert!(choice.scryfall_id.is_none());
    }
}
