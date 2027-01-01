//! A message names only an id. Labels, covers and download descriptors
//! come from the reader's verified inventory.
mod pictures;
#[cfg(feature = "dev-control")]
mod samples;
pub(super) use pictures::animate;

use super::{Action, ChatUi, Pick, Social, SocialHost, window};
use crate::{media, settings::store};
use baylee_client_core::{
    Lang,
    social::{Attachment, Body, ChatPhrase as P, Intent},
};
use bevy::prelude::*;

#[derive(Debug, Default, serde::Deserialize, serde::Serialize)]
struct Kept {
    recent: Vec<u32>,
    favorites: Vec<u32>,
}

#[derive(Clone, Debug)]
struct Entry {
    id: u32,
    pack: String,
    word: String,
    tags: String,
    cover: bool,
}

#[derive(Debug)]
pub(in crate::social) struct Shelf {
    rows: Vec<Entry>,
    kept: Kept,
    account: u64,
    revision: u64,
    lang: Lang,
}

fn account(m: &Social) -> u64 {
    window::key_of(&(&m.me().gateway, &m.me().tag))
}

fn storage(m: &Social) -> Option<String> {
    (!m.me().guest && !m.me().gateway.is_empty() && !cfg!(test))
        .then(|| format!("chat-stickers-{:016x}.json", account(m)))
}

impl Shelf {
    pub(super) fn open(m: &Social, lang: Lang) -> Self {
        let mut seen = std::collections::BTreeSet::new();
        let rows: Vec<_> = media::stickers()
            .iter()
            .map(|s| Entry {
                id: s.id,
                pack: s.pack.clone(),
                word: s.word.clone(),
                tags: s.tags.clone(),
                cover: seen.insert(&s.pack),
            })
            .collect();
        #[cfg(feature = "dev-control")]
        let rows = if m.me().gateway.is_empty() {
            samples::rows(lang)
        } else {
            rows
        };
        let kept = storage(m)
            .and_then(|name| store::read_named(&name))
            .filter(|s| s.len() <= 4096)
            .and_then(|s| serde_json::from_str::<Kept>(&s).ok())
            .filter(|k| k.recent.len() <= 24 && k.favorites.len() <= 128)
            .unwrap_or_default();
        let mut shelf = Self {
            rows,
            kept,
            lang,
            account: account(m),
            revision: media::revision(),
        };
        shelf.sort();
        shelf
    }
    fn sort(&mut self) {
        let k = &self.kept;
        self.rows.sort_by_key(|s| {
            (
                !k.favorites.contains(&s.id),
                k.recent.iter().position(|id| *id == s.id).unwrap_or(24),
                s.pack.clone(),
                s.id,
            )
        });
    }
    pub(super) fn labels(&self) -> Vec<String> {
        self.rows
            .iter()
            .map(|s| {
                let title = if self.kept.favorites.contains(&s.id) {
                    P::LinkFavorites
                } else if self.kept.recent.contains(&s.id) {
                    P::FaceRecent
                } else {
                    P::LinkPacks
                };
                let cover = if s.cover { "◆ " } else { "" };
                format!(
                    "{} · {cover}{} · {} · {}",
                    s.word,
                    s.pack,
                    title.text(self.lang),
                    s.tags
                )
            })
            .collect()
    }
    pub(super) fn sticker(&self, i: usize) -> Option<(u32, bool)> {
        let id = self.rows.get(i)?.id;
        Some((id, self.kept.favorites.contains(&id)))
    }
    fn save(&self, m: &Social) {
        if let Some(name) = storage(m)
            && let Ok(json) = serde_json::to_string(&self.kept)
        {
            store::write_named(&name, &json);
        }
    }
}

pub(super) fn choose(host: &mut SocialHost, ui: &mut ChatUi, index: usize, pick: &Pick) {
    let (Some(shelf), Some(m)) = (ui.stickers.as_mut(), host.machine.as_mut()) else {
        return;
    };
    if account(m) != shelf.account || media::revision() != shelf.revision {
        ui.hint = Some((P::SendStale, 0.));
        return;
    }
    let Some(s) = shelf.rows.get(index) else {
        return;
    };
    let id = s.id;
    if pick.action == Action::Favorite {
        let fav = &mut shelf.kept.favorites;
        if fav.contains(&id) {
            fav.retain(|i| *i != id);
        } else {
            fav.insert(0, id);
            fav.truncate(128);
        }
        shelf.save(m);
        shelf.sort();
        m.composer_mut().replace_choices(shelf.labels());
        return;
    }
    let Some(conv) = m.target_conv(m.composer().target()) else {
        return;
    };
    let body = Body {
        text: format!("[{}]", s.word),
        attachment: Some(Attachment::Sticker { id }),
        ..default()
    };
    shelf.kept.recent.retain(|i| *i != id);
    shelf.kept.recent.insert(0, id);
    shelf.kept.recent.truncate(24);
    shelf.save(m);
    m.composer_mut().dismiss();
    host.act(Intent::Share(conv, body));
    ui.follow = true;
    ui.stickers = None;
}

pub(in crate::social) fn picture(
    commands: &mut Commands,
    parent: Entity,
    m: &Social,
    id: u32,
    size: f32,
) {
    let sample = cfg!(feature = "dev-control") && m.me().gateway.is_empty();
    if media::sticker(id).is_none() && !sample {
        return;
    }
    let side = crate::social::zoom::zpx(size);
    let entity = commands
        .spawn((
            pictures::Place { id, sample },
            Node {
                width: side,
                height: side,
                flex_shrink: 0.,
                ..default()
            },
            ImageNode {
                color: Color::NONE,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(entity);
}
