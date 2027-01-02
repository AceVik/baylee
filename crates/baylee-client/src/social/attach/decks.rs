//! Both the sending preview and the read-only list use the composer's
//! retained rows. A message can never supply an id for a library request.
mod snapshot;
pub(super) mod view;
use super::{ChatUi, Field, Kind, Loading, LobbyState, SocialHost, loading::Status, share, window};
use crate::lobby::{
    Mailbox,
    chat_decks::{self as library, Item, Reply, Rows, Waiting},
};
use baylee_client_core::{
    i18n::Lang,
    social::{Attachment, Body, ChatPhrase as P, ConvId, Intent, LineKey, Social},
};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug)]
enum Step {
    Editor,
    Load(usize),
    Title,
    Side,
    Send,
    Copy,
    Keep,
    Compare,
    Back,
    Card,
    Blocked(P),
}

#[derive(Debug)]
struct Row {
    label: String,
    cover: Option<u32>,
    step: Step,
}

#[derive(Debug)]
pub(in crate::social) struct Book {
    target: ConvId,
    owner: u64,
    lang: Lang,
    items: Vec<Item>,
    played: Option<std::collections::BTreeMap<String, u32>>,
    editor: Option<Attachment>,
    listing: Vec<Waiting>,
    caption: String,
    waiting: Option<Waiting>,
    incoming: Option<Attachment>,
    preview: Option<Attachment>,
    comparing: bool,
    title: bool,
    side: bool,
    save: Option<Rows>,
    rows: Vec<Row>,
}

fn owner(m: &Social, l: &LobbyState) -> u64 {
    window::key_of(&(&m.me().tag, &m.me().gateway, &l.gateway, library::scope(l)))
}

impl Book {
    #[cfg(feature = "dev-control")]
    pub(super) fn stage(&mut self, state: &str) {
        let mut deck = fixture();
        match state {
            "oversize" | "preview" => {
                if state == "oversize"
                    && let Attachment::Deck { main, .. } = &mut deck
                    && let Some(&first) = main.first()
                {
                    main.resize(241, first);
                }
                self.review(Some(deck));
            }
            "read" | "compare" => {
                self.incoming = Some(deck.clone());
                if let Attachment::Deck { side, .. } = &mut deck {
                    side.clear();
                }
                self.review((state == "compare").then_some(deck));
            }
            _ => {
                self.editor = Some(deck);
                self.list();
            }
        }
    }

    pub(super) fn open(m: &Social, l: &LobbyState, incoming: Option<Attachment>) -> Option<Self> {
        let target = m.target_conv(m.composer().target())?;
        let (items, listing) = if m.me().gateway.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            library::list(l)
        };
        let editor = share::deck(l.lobby.builder()).and_then(|b| b.attachment);
        let mut book = Self {
            target,
            owner: owner(m, l),
            lang: l.lobby.lang(),
            items,
            played: None,
            editor,
            listing,
            caption: String::new(),
            waiting: None,
            incoming,
            preview: None,
            comparing: false,
            title: true,
            side: true,
            save: None,
            rows: Vec::new(),
        };
        if book.incoming.is_some() {
            book.review(None);
        } else {
            book.list();
        }
        Some(book)
    }

    pub(super) fn labels(&self) -> Vec<String> {
        self.rows.iter().map(|r| r.label.clone()).collect()
    }
    pub(super) fn cover(&self, index: usize) -> Option<u32> {
        self.rows.get(index)?.cover
    }

    /// What a result is drawn as.
    pub(super) fn look(&self, index: usize) -> super::Look {
        match self.rows.get(index).map(|r| r.step) {
            Some(Step::Send) => super::Look::Main,
            Some(
                Step::Title | Step::Side | Step::Copy | Step::Keep | Step::Compare | Step::Back,
            ) => super::Look::Chip,
            _ => super::Look::Row,
        }
    }

    pub(super) fn inspecting(&self, index: usize) -> bool {
        self.rows
            .get(index)
            .is_some_and(|row| matches!(row.step, Step::Card) && row.cover.is_some())
    }

    fn button(&mut self, step: Step, p: P) {
        self.rows.push(Row {
            label: p.text(self.lang).to_owned(),
            cover: None,
            step,
        });
    }

    fn list(&mut self) {
        self.caption.clear();
        self.rows.clear();
        self.preview = None;
        self.comparing = self.incoming.is_some();
        if self.comparing {
            self.button(Step::Back, P::LinkReturn);
        }
        if let Some(deck) = &self.editor {
            self.rows.push(Row {
                label: snapshot::title(deck, self.lang),
                cover: snapshot::cover(deck),
                step: Step::Editor,
            });
        }
        self.items.sort_by_key(|item| {
            let day = self
                .played
                .as_ref()
                .and_then(|dates| dates.get(&item.info.id))
                .copied();
            std::cmp::Reverse((day, item.info.updated_at))
        });
        for (i, item) in self.items.iter().enumerate() {
            let d = &item.info;
            let format = baylee_client_core::deckcheck::format_name(&d.format, self.lang);
            let name = &d.name;
            let mut label = format!("{name} · {format} · {} · {}", d.identity, d.copies);
            let cover = d
                .leaders
                .first()
                .or(d.signature.as_ref())
                .and_then(|card| baylee_cards::decks::known_by_name(&card.name))
                .map(baylee_core::ids::CardIndex::get);
            let step = if d.cards > 240 {
                label.push_str(" · ");
                label.push_str(P::LinkTooBig.text(self.lang));
                Step::Blocked(P::LinkTooBig)
            } else if d.cards == 0 && d.copies == 0 {
                label.push_str(" · ");
                label.push_str(P::LinkUnresolved.text(self.lang));
                Step::Blocked(P::LinkUnresolved)
            } else {
                Step::Load(i)
            };
            self.rows.push(Row { label, cover, step });
        }
    }

    fn review(&mut self, selected: Option<Attachment>) {
        self.rows.clear();
        self.comparing = false;
        if let Some(received) = self.incoming.clone() {
            if selected.is_none() {
                self.button(Step::Copy, P::CopyChatDeck);
                self.button(Step::Keep, P::LinkKeep);
                self.button(Step::Compare, P::LinkCompare);
            } else {
                self.button(Step::Back, P::LinkReturn);
            }
            self.add_cards(&received, selected.as_ref());
            return;
        }
        self.preview = selected;
        let Some(snapshot) = &self.preview else {
            self.button(Step::Blocked(P::LinkUnresolved), P::LinkUnresolved);
            self.button(Step::Back, P::LinkReturn);
            return;
        };
        let body = snapshot::body(snapshot, self.title, self.side, &self.caption, self.lang);
        let fits = body.fits_chat();
        let Some(deck) = body.attachment else {
            return;
        };
        self.rows.push(Row {
            label: snapshot::title(&deck, self.lang),
            cover: snapshot::cover(&deck),
            step: Step::Card,
        });
        for (step, word, on) in [
            (Step::Title, P::LinkTitle, self.title),
            (Step::Side, P::LinkSide, self.side),
        ] {
            let mark = if on { "☑" } else { "☐" };
            self.rows.push(Row {
                label: format!("{mark} {}", word.text(self.lang)),
                cover: None,
                step,
            });
        }
        if fits {
            self.button(Step::Send, P::LinkSendNow);
        } else {
            self.button(Step::Blocked(P::LinkTooBig), P::LinkTooBig);
        }
        self.button(Step::Back, P::LinkReturn);
        self.add_cards(&deck, None);
    }

    fn add_cards(&mut self, deck: &Attachment, other: Option<&Attachment>) {
        let cards = snapshot::cards(deck, other);
        if cards.is_empty() {
            self.button(Step::Card, P::LinkSame);
        }
        self.rows.extend(cards.into_iter().map(|(id, label)| Row {
            label,
            cover: Some(id),
            step: Step::Card,
        }));
    }

    pub(super) fn show(&self, m: &mut Social) {
        if self.preview.is_some() {
            m.composer_mut().preview(Kind::Deck, self.labels());
            m.composer_mut().focus_action(3);
        } else {
            m.composer_mut().browse(Kind::Deck, self.labels());
        }
    }

    fn update_list(&mut self, m: &mut Social, load: &mut Loading, delta: std::time::Duration) {
        if self.preview.is_some() && self.caption != m.composer().input().text() {
            m.composer().input().text().clone_into(&mut self.caption);
            self.review(self.preview.clone());
            m.composer_mut().replace_choices(self.labels());
        }
        if self.listing.is_empty() {
            return;
        }
        let mut changed = false;
        self.listing.retain_mut(|job| {
            let Some(answer) = job.poll() else {
                return true;
            };
            if let Reply::Listed(list) = answer {
                self.items.extend(list);
                changed = true;
            }
            false
        });
        if self.preview.is_none()
            && (self.incoming.is_none() || self.comparing)
            && self.waiting.is_none()
        {
            if changed {
                self.list();
                m.composer_mut().replace_choices(self.labels());
            }
            if self.rows.is_empty() && !self.listing.is_empty() {
                load.status = Status::Waiting;
                load.wait(delta);
            } else {
                *load = Loading::default();
                if self.rows.is_empty() && !changed {
                    load.status = Status::Failed;
                }
            }
        }
    }

    fn same(&self, m: &Social, l: &LobbyState) -> bool {
        self.owner == owner(m, l)
            && m.target_conv(m.composer().target()).as_ref() == Some(&self.target)
    }
}

#[cfg(feature = "dev-control")]
pub(crate) fn fixture() -> Attachment {
    let rows = |names: &[(&str, u16)]| {
        names
            .iter()
            .filter_map(|(name, n)| Some((baylee_cards::decks::by_name(name)?.get(), *n)))
            .collect()
    };
    Attachment::Deck {
        name: Some("Azorius Skies".to_owned()),
        format: Some("modern".to_owned()),
        main: rows(&[
            ("Counterspell", 4),
            ("Serra Angel", 4),
            ("Soul Warden", 4),
            ("Island", 24),
            ("Plains", 24),
        ]),
        side: rows(&[("Disenchant", 3)]),
        commanders: Vec::new(),
    }
}

pub(in crate::social) fn received(
    host: &mut SocialHost,
    ui: &mut ChatUi,
    lobby: &LobbyState,
    key: &LineKey,
) {
    let Some(m) = host.machine.as_mut() else {
        return;
    };
    let Some(deck @ Attachment::Deck { .. }) = m
        .conversation(&key.conv)
        .and_then(|c| c.line(&key.id))
        .filter(|l| !l.hidden)
        .and_then(baylee_client_core::social::ChatLine::body)
        .and_then(|b| b.attachment.clone())
    else {
        return;
    };
    let Some(book) = Book::open(m, lobby, Some(deck)) else {
        return;
    };
    ui.links = default();
    ui.share = None;
    ui.history_find = None;
    ui.typing = true;
    ui.field = Field::Composer;
    book.show(m);
    ui.decks = Some(book);
}

pub(super) fn choose(host: &mut SocialHost, ui: &mut ChatUi, lobby: &LobbyState, index: usize) {
    let (Some(book), Some(m)) = (ui.decks.as_mut(), host.machine.as_mut()) else {
        return;
    };
    if !book.same(m, lobby) {
        m.composer_mut().dismiss();
        ui.decks = None;
        return;
    }
    let Some(step) = book.rows.get(index).map(|r| r.step) else {
        return;
    };
    match step {
        Step::Load(i) => {
            let Some(item) = book.items.get(i) else {
                return;
            };
            book.waiting = Some(library::load(lobby, item));
            ui.links = Loading::default();
            ui.links.status = Status::Waiting;
            return;
        }
        Step::Editor => book.review(book.editor.clone()),
        Step::Title | Step::Side => {
            if matches!(step, Step::Title) {
                book.title = !book.title;
            } else {
                book.side = !book.side;
            }
            book.review(book.preview.clone());
            m.composer_mut().replace_choices(book.labels());
            return;
        }
        Step::Send => {
            let Some(deck) = &book.preview else {
                return;
            };
            let body = snapshot::body(
                deck,
                book.title,
                book.side,
                m.composer().input().text(),
                book.lang,
            );
            if !body.fits_chat() {
                ui.hint = Some((P::LinkTooBig, 0.));
                return;
            }
            let target = book.target.clone();
            m.composer_mut().dismiss();
            ui.decks = None;
            host.act(Intent::Share(target, body));
            ui.follow = true;
            return;
        }
        Step::Keep => {
            if let Some(rows) = book
                .incoming
                .as_ref()
                .and_then(|a| snapshot::local(a, book.lang))
            {
                book.save = Some(rows);
                ui.links = default();
                ui.links.status = Status::Waiting;
            } else {
                ui.hint = Some((P::LinkUnresolved, 0.));
            }
            return;
        }
        Step::Copy => {
            host.copy = book.incoming.as_ref().and_then(share::decklist);
            return;
        }
        Step::Back if book.incoming.is_some() => book.review(None),
        Step::Compare | Step::Back => book.list(),
        Step::Blocked(why) => {
            ui.hint = Some((why, 0.));
            return;
        }
        Step::Card => return,
    }
    book.show(m);
}

pub(super) fn update(
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    lobby: Option<ResMut<LobbyState>>,
    mailbox: Option<Res<Mailbox>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    time: Res<Time<Real>>,
) {
    if ui.decks.is_none() {
        return;
    }
    let ui = &mut *ui;
    let (Some(book), Some(m), Some(mut l)) = (
        ui.decks.as_mut(),
        host.bypass_change_detection().machine.as_mut(),
        lobby,
    ) else {
        ui.decks = None;
        return;
    };
    if !ui.typing
        || m.composer()
            .suggestions()
            .is_none_or(|s| s.kind != Kind::Deck)
    {
        ui.decks = None;
        ui.links = default();
        return;
    }
    if !book.same(m, &l) {
        m.composer_mut().dismiss();
        ui.decks = None;
        ui.links = default();
        return;
    }
    if let Some(rows) = book.save.take() {
        if m.me().gateway.is_empty() {
            ui.links.status = Status::Failed;
            return;
        }
        book.waiting = Some(library::save(&mut l, rows));
    }
    if book.played.is_none()
        && let Some(prefs) = prefs
    {
        let days = &prefs.all().deck_last_played;
        book.played = Some(days.clone());
        if !days.is_empty()
            && book.preview.is_none()
            && book.incoming.is_none()
            && book.waiting.is_none()
            && !book.items.is_empty()
        {
            book.list();
            m.composer_mut().replace_choices(book.labels());
        }
    }
    book.update_list(m, &mut ui.links, time.delta());
    let Some(job) = book.waiting.as_mut() else {
        return;
    };
    let Some(reply) = job.poll() else {
        ui.links.wait(time.delta());
        return;
    };
    book.waiting = None;
    ui.links = default();
    match reply {
        Reply::Loaded(rows) => {
            if let Some(deck) = snapshot::read(&rows) {
                book.review(Some(deck));
                book.show(m);
            } else {
                ui.hint = Some((P::LinkUnresolved, 0.));
            }
        }
        Reply::Saved => {
            ui.hint = Some((P::LinkSaved, 0.));
            if let Some(mailbox) = mailbox {
                crate::lobby::chat_decks::refresh(&mut l, &mailbox);
            }
            m.composer_mut().dismiss();
            ui.decks = None;
        }
        _ => ui.links.status = Status::Failed,
    }
}
