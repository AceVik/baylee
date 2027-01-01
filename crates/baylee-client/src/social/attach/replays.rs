//! The author's private library stays here. Only a game id, optional moment,
//! a line and (for a sealed conversation) the capability leave it.
use super::{ChatUi, Kind, LobbyState, Social, SocialHost, loading::Status, share, window};
use crate::lobby::{
    chat_decks::scope,
    replays::{
        links::{self, Answer, Job, List},
        seat_name,
    },
};
use baylee_client_core::{
    i18n::{Lang, Phrase},
    replay::{
        library::{Entry, EntrySource, Outcome},
        words::ReplayPhrase,
    },
    social::{Attachment, Body, ChatPhrase as P, ConvId, Intent, ReplayLink},
};
use baylee_protocol::social::Conv;
use bevy::prelude::*;
use std::fmt::Write as _;

#[derive(Debug)]
struct Game {
    id: Option<String>,
    label: String,
    cover: Option<u32>,
    turns: u32,
}

#[derive(Debug)]
pub(in crate::social) struct Selection {
    target: ConvId,
    owner: u64,
    lang: Lang,
    list: List,
    job: Option<Job>,
    games: Vec<Game>,
    more: bool,
    pub(super) page: Option<u64>,
    picked: Option<usize>,
    turn: u32,
    line: String,
}

fn owner(m: &Social, l: &LobbyState) -> u64 {
    window::key_of(&(
        &m.me().tag,
        &m.me().gateway,
        &l.gateway,
        scope(l),
        l.lobby.session_serial(),
    ))
}

impl Selection {
    #[cfg(feature = "dev-control")]
    pub(super) fn stage(m: &Social, lobby: &LobbyState, state: &str) -> Option<Self> {
        let lang = lobby.lobby.lang();
        let game = |id, label: String, name| Game {
            id,
            label,
            cover: baylee_cards::decks::by_name(name).map(baylee_core::ids::CardIndex::get),
            turns: 12,
        };
        let mut games = vec![game(
            None,
            format!(
                "Jonas#1001 · {} · Modern · 16:40 · {}",
                Phrase::PlayLost.text(lang),
                P::LinkUnavailable.text(lang)
            ),
            "Counterspell",
        )];
        if state != "refused" {
            games.insert(
                0,
                game(
                    Some(uuid::Uuid::now_v7().to_string()),
                    format!(
                        "Mira#1000 · {} · Commander · 38:05",
                        Phrase::PlayWon.text(lang)
                    ),
                    "Serra Angel",
                ),
            );
        }
        Some(Self {
            target: m.target_conv(m.composer().target())?,
            owner: owner(m, lobby),
            lang,
            list: List::default(),
            job: None,
            games,
            more: false,
            page: None,
            picked: (state == "preview").then_some(0),
            turn: 7,
            line: String::new(),
        })
    }

    pub(super) fn open(m: &Social, l: &LobbyState) -> Option<Self> {
        if m.me().guest || m.me().gateway.is_empty() {
            return None;
        }
        Some(Self {
            target: m.target_conv(m.composer().target())?,
            owner: owner(m, l),
            lang: l.lobby.lang(),
            list: List::default(),
            job: Some(links::list(l)?),
            games: Vec::new(),
            more: false,
            page: None,
            picked: None,
            turn: 1,
            line: String::new(),
        })
    }

    pub(in crate::social) fn destination(&self) -> &ConvId {
        &self.target
    }

    pub(super) fn cover(&self, i: usize) -> Option<u32> {
        self.games.get(self.picked.unwrap_or(i))?.cover
    }

    fn spectator(&self) -> bool {
        !self.list.legacy && self.target != Conv::Global
    }

    fn game(&self, l: &LobbyState, e: &Entry) -> Game {
        let lang = self.lang;
        let hosted = match &e.source {
            EntrySource::Hosted { game, .. } => Some(game),
            EntrySource::Local { .. } => None,
        };
        let allowed = self.list.games.iter().find(|r| Some(&r.game) == hosted);
        let id = hosted
            .filter(|_| share::eligible(l, e) && (self.list.legacy || allowed.is_some()))
            .cloned();
        let format = allowed
            .and_then(|r| r.format.as_deref())
            .unwrap_or_default();
        let others = e
            .players
            .iter()
            .filter(|p| !p.you)
            .map(|p| seat_name(p, lang))
            .collect::<Vec<_>>()
            .join(", ");
        let result = match e.result {
            Outcome::Won => Phrase::PlayWon.text(lang),
            Outcome::Lost => Phrase::PlayLost.text(lang),
            Outcome::Draw => Phrase::PlayDrawn.text(lang),
            _ => "–",
        };
        let duration = e.ended.unwrap_or_default().saturating_sub(e.started) / 1000;
        let time = format!("{}:{:02}", duration / 60, duration % 60);
        let mut label = [others.as_str(), result, format, &time]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        if id.is_none() {
            label = format!("{label} · {}", P::LinkUnavailable.text(lang));
        }
        Game {
            label,
            id,
            cover: e
                .decks
                .iter()
                .find(|d| d.seat == e.seat)
                .and_then(|d| d.commander),
            turns: e.turns.unwrap_or(9999).clamp(1, 9999),
        }
    }

    fn refresh(&mut self, l: &LobbyState) {
        self.more = l.replays.library.more_online() && l.replays.library.online_held > 0;
        self.games = l
            .replays
            .library
            .entries()
            .iter()
            .filter(|e| e.ended.is_some() && e.result != Outcome::Unfinished && !e.archived)
            .map(|e| self.game(l, e))
            .collect();
    }

    /// The chosen game over its preview, and who can open the link.
    pub(super) fn head(&self) -> Option<(Option<u32>, String, &'static str)> {
        let game = self.games.get(self.picked?)?;
        let how = if self.spectator() {
            P::LinkSpectator
        } else {
            P::LinkReference
        };
        let turn = P::LinkTurn.text(self.lang);
        Some((
            game.cover,
            format!("{} · {turn} {}", game.label, self.turn),
            how.text(self.lang),
        ))
    }

    pub(super) fn look(&self, index: usize) -> super::Look {
        match (self.picked, index) {
            (None, _) => super::Look::Row,
            (_, 0) => super::Look::Main,
            _ => super::Look::Chip,
        }
    }

    pub(super) fn labels(&self) -> Vec<String> {
        let lang = self.lang;
        if let Some(game) = self.picked.and_then(|i| self.games.get(i)) {
            let turn = P::LinkTurn.text(lang);
            return vec![
                P::LinkSendNow.text(lang).to_owned(),
                format!("−  {turn} {}", self.turn.saturating_sub(1).max(1)),
                format!("+  {turn} {}", (self.turn + 1).min(game.turns)),
                P::LinkReturn.text(lang).to_owned(),
            ];
        }
        let games = self.games.iter().map(|g| g.label.clone());
        let live = self.list.links.iter().map(|r| {
            let game = self
                .games
                .iter()
                .find(|g| g.id.as_ref() == Some(&r.game))
                .map_or(r.game.as_str(), |g| g.label.as_str());
            format!(
                "{} · {} · {game}",
                P::LinkRevoke.text(lang),
                r.id.get(24..).unwrap_or_default()
            )
        });
        games
            .chain(live)
            .chain(
                self.more
                    .then(|| ReplayPhrase::OlderOnline.text(lang).to_owned()),
            )
            .collect()
    }

    fn current(&self, m: &Social, l: &LobbyState) -> bool {
        !m.me().gateway.is_empty()
            && self.owner == owner(m, l)
            && m.target_conv(m.composer().target()).as_ref() == Some(&self.target)
            && m.composer()
                .suggestions()
                .is_some_and(|s| s.kind == Kind::Replay)
    }

    fn send(
        &self,
        host: &mut SocialHost,
        ui: &mut ChatUi,
        l: &LobbyState,
        link: Option<ReplayLink>,
    ) {
        let Some(m) = host.machine.as_mut().filter(|m| self.current(m, l)) else {
            return;
        };
        let Some(game) = self
            .picked
            .and_then(|i| self.games.get(i))
            .and_then(|g| g.id.clone())
        else {
            return;
        };
        if self.spectator() != link.is_some()
            || !l.replays.library.entries().iter().any(|e| {
                share::eligible(l, e)
                    && matches!(&e.source,EntrySource::Hosted{game:id,..} if id==&game)
            })
        {
            return;
        }
        let turn = (self.turn > 1).then_some(self.turn);
        let mut text = P::LinkReplay.text(self.lang).to_owned();
        if let Some(t) = turn {
            let _ = write!(text, " · {} {t}", P::LinkTurn.text(self.lang));
        }
        if !self.line.is_empty() {
            text.push_str(" · ");
            text.push_str(&self.line);
        }
        let body = Body {
            text,
            attachment: Some(Attachment::Replay {
                game,
                turn,
                link: link.map(Box::new),
            }),
            ..default()
        };
        if !body.fits_chat() {
            ui.hint = Some((P::LinkTooBig, 0.));
            return;
        }
        m.composer_mut().dismiss();
        host.act(Intent::Share(self.target.clone(), body));
        ui.follow = true;
    }
}

pub(super) fn choose(index: usize, host: &mut SocialHost, l: &LobbyState, ui: &mut ChatUi) {
    let Some(m) = host.machine.as_mut() else {
        return;
    };
    let Some(s) = ui
        .share
        .as_mut()
        .filter(|s| s.current(m, l) && s.job.is_none())
    else {
        return;
    };
    if let Some(g) = s.picked.and_then(|i| s.games.get(i)) {
        match index {
            0 => {
                m.composer().input().text().trim().clone_into(&mut s.line);
                if !s.spectator() {
                    if let Some(selection) = ui.share.take() {
                        selection.send(host, ui, l, None);
                    }
                    return;
                }
                s.job = g.id.as_deref().and_then(|id| links::create(l, id));
            }
            1 | 2 => {
                s.turn = if index == 1 {
                    s.turn.saturating_sub(1).max(1)
                } else {
                    (s.turn + 1).min(g.turns)
                };
                m.composer_mut().replace_choices(s.labels());
                return;
            }
            _ => {
                s.picked = None;
                m.composer_mut().browse(Kind::Replay, s.labels());
                return;
            }
        }
    } else if let Some(g) = s.games.get(index) {
        if g.id.is_none() {
            ui.hint = Some((P::LinkUnavailable, 0.));
            return;
        }
        s.picked = Some(index);
        s.turn = 1;
        m.composer_mut().preview(Kind::Replay, s.labels());
        return;
    } else if let Some(link) = s.list.links.get(index.saturating_sub(s.games.len())) {
        s.job = links::revoke(l, link.id.clone());
    } else if s.more && index == s.games.len() + s.list.links.len() {
        s.page = Some(l.replays.library.online_held);
    }
    ui.links = default();
    ui.links.status = if s.job.is_some() || s.page.is_some() {
        Status::Waiting
    } else {
        Status::Failed
    };
}

pub(super) fn poll(host: &mut SocialHost, ui: &mut ChatUi, l: &LobbyState) {
    let Some(m) = host.machine.as_mut() else {
        return;
    };
    let Some(s) = ui.share.as_mut().filter(|s| s.current(m, l)) else {
        return;
    };
    if let Some(offset) = s.page.take() {
        if l.replays.library.online_held > offset {
            s.refresh(l);
            m.composer_mut().replace_choices(s.labels());
            ui.links = default();
        } else {
            ui.links.status = Status::Failed;
        }
        return;
    }
    let Some(answer) = s.job.as_mut().and_then(|j| j.poll(l)) else {
        return;
    };
    s.job = None;
    ui.links.status = Status::Ready;
    match answer {
        Answer::Listed(list) => {
            s.list = list;
            s.refresh(l);
        }
        Answer::Revoked(id) => s.list.links.retain(|r| r.id != id),
        Answer::Issued(link) => {
            if let Some(selection) = ui.share.take() {
                selection.send(host, ui, l, Some(link));
            }
            return;
        }
        _ => {
            ui.links.status = Status::Failed;
            return;
        }
    }
    m.composer_mut().replace_choices(s.labels());
}

pub(super) fn watch(mut ui: ResMut<ChatUi>, lobby: Option<ResMut<LobbyState>>) {
    let Some(mut lobby) = lobby else {
        return;
    };
    let Some((job, turn)) = ui.bypass_change_detection().watch_link.as_mut() else {
        return;
    };
    let Some(answer) = job.poll(&lobby) else {
        return;
    };
    let turn = *turn;
    ui.watch_link = None;
    if let Answer::Tape(bytes) = answer
        && links::open(&mut lobby, bytes, turn)
    {
        ui.open = false;
        ui.typing = false;
    } else {
        ui.hint = Some((P::LinkUnavailable, 0.));
    }
}
