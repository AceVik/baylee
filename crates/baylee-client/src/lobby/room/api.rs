//! A local API chair. Only a deliberate Seat press may read a stored key.
//! The sheet owns all secrets, pending clipboard reads and worker replies.
mod icons;
#[cfg(test)]
mod tests;
mod typing;
mod view;
pub(in crate::lobby) use typing::keys;
pub(super) use view::draw;

use super::{List, LobbyState, RoomPress, Screen, Scrolled, ShellMenu, mcp, panes, presets};
use crate::lobby::{Phrase, Press as LobbyPress};
use crate::seat_api::{
    Config,
    provider::{Adapter, endpoint},
    vault,
};
use baylee_client_core::{
    llmseat::keys::{KEY_BYTES, key_fault},
    textbuf::TextBuffer,
};
use bevy::prelude::ResMut;
use std::sync::{Mutex, mpsc};
use zeroize::Zeroizing;

pub(in crate::lobby) const ORDER: crate::shellkit::focus::TabOrder =
    crate::shellkit::focus::TabOrder {
        name: "api-seat",
        stops: &[
            "provider", "protocol", "effort", "deck", "url", "model", "models", "key", "save",
            "forget", "seat",
        ],
        modal: true,
    };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Press {
    Open(u8),
    Preset(usize),
    Adapter(usize),
    Menu(ShellMenu),
    Model(usize),
    Effort(usize),
    Deck(usize),
    AgentDeck,
    Focus(Field),
    Save,
    Forget,
    Start,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Base,
    Model,
    Key,
}

pub(super) fn action(press: Press) -> LobbyPress {
    LobbyPress::Room(RoomPress::Api(press))
}

const PRESETS: &[(&str, Adapter, &str, &str)] = &[
    (
        "OpenAI",
        Adapter::OpenAi,
        "https://api.openai.com/v1",
        "gpt-6.1-terra",
    ),
    (
        "Anthropic",
        Adapter::Anthropic,
        "https://api.anthropic.com/v1",
        "claude-sonnet-4-6",
    ),
    (
        "Gemini",
        Adapter::Gemini,
        "https://generativelanguage.googleapis.com/v1beta",
        "gemini-3.5-flash-lite",
    ),
    (
        "DeepSeek",
        Adapter::OpenAi,
        "https://api.deepseek.com",
        "deepseek-v4-pro",
    ),
    (
        "Kimi K3",
        Adapter::OpenAi,
        "https://api.moonshot.ai/v1",
        "kimi-k3",
    ),
    (
        "Qwen",
        Adapter::OpenAi,
        "https://dashscope-intl.aliyuncs.com/compatible-mode/v1",
        "qwen3.7-plus",
    ),
    (
        "Mistral AI",
        Adapter::OpenAi,
        "https://api.mistral.ai/v1",
        "mistral-small-latest",
    ),
    (
        "MiniMax",
        Adapter::OpenAi,
        "https://api.minimax.io/v1",
        "MiniMax-M4",
    ),
    (
        "Z.ai · GLM",
        Adapter::OpenAi,
        "https://api.z.ai/api/paas/v4",
        "glm-5",
    ),
    (
        "Sakana AI",
        Adapter::OpenAi,
        "https://api.sakana.ai/v1",
        "sakana-namazu",
    ),
    (
        "Llama 3.3 70B · Groq",
        Adapter::OpenAi,
        "https://api.groq.com/openai/v1",
        "llama-3.3-70b-versatile",
    ),
    (
        "Grok · xAI",
        Adapter::OpenAi,
        "https://api.x.ai/v1",
        "grok-4.7",
    ),
    (
        "Nova 2 Lite · AWS",
        Adapter::Bedrock,
        "https://bedrock-runtime.eu-central-1.amazonaws.com",
        "eu.amazon.nova-2-lite-v1:0",
    ),
    (
        "PLaMo",
        Adapter::OpenAi,
        "https://api.platform.preferredai.jp/v1",
        "plamo-3.1-prime",
    ),
];
const ADAPTERS: [Adapter; 4] = [
    Adapter::OpenAi,
    Adapter::Anthropic,
    Adapter::Gemini,
    Adapter::Bedrock,
];

enum Reply {
    Presence(bool),
    Deck(String, String),
    Key(Zeroizing<String>),
}
/// A failed library read must not silently switch to a paid deck request.
/// A locked list already belongs to the authority and is never resubmitted.
enum DeckChoice {
    Agent,
    Locked(String),
    Library { name: String, document: String },
}

impl DeckChoice {
    fn document(&self) -> Option<String> {
        match self {
            Self::Library { document, .. } => Some(document.clone()),
            Self::Locked(_) | Self::Agent => None,
        }
    }
}
type ResultRx = Mutex<mpsc::Receiver<Result<Reply, Phrase>>>;
pub(in crate::lobby) struct Sheet {
    pub(super) game: String,
    session: u64,
    offer: Option<uuid::Uuid>,
    seat: u8,
    deck: Option<DeckChoice>,
    preset: usize,
    adapter: Adapter,
    base: TextBuffer,
    model: TextBuffer,
    effort: Option<&'static str>,
    key: Zeroizing<String>,
    focus: Option<Field>,
    paste: Option<bevy::clipboard::ClipboardRead>,
    pending: Option<ResultRx>,
    kept: Option<bool>,
    failure: Option<Phrase>,
    confirm_forget: bool,
}

impl Sheet {
    pub(in crate::lobby) fn typing(&self) -> bool {
        self.focus.is_some()
    }

    fn new(game: String, session: u64, seat: u8, preset: usize) -> Self {
        let (_, adapter, base, model) = PRESETS[preset];
        Self {
            game,
            session,
            offer: None,
            seat,
            deck: Some(DeckChoice::Agent),
            preset,
            adapter,
            base: TextBuffer::new(base),
            model: TextBuffer::new(model),
            effort: None,
            key: Self::blank(),
            focus: None,
            paste: None,
            pending: None,
            kept: None,
            failure: None,
            confirm_forget: false,
        }
    }

    fn blank() -> Zeroizing<String> {
        Zeroizing::new(String::with_capacity(KEY_BYTES))
    }

    fn valid(&self) -> bool {
        endpoint(self.adapter, self.base.text(), self.model.text()).is_ok()
    }
    fn models(&self) -> &'static [&'static str] {
        crate::seat_api::provider::models(self.adapter, self.base.text())
    }
    fn efforts(&self) -> &'static [&'static str] {
        crate::seat_api::provider::efforts(self.adapter, self.base.text(), self.model.text())
    }
    fn config(&self) -> Config {
        Config {
            adapter: self.adapter,
            base: self.base.text().to_owned(),
            model: self.model.text().to_owned(),
            effort: self.effort.map(str::to_owned),
        }
    }
    fn focus(&mut self, field: Option<Field>) {
        self.focus = field;
        self.paste = None;
        self.confirm_forget = false;
    }

    fn invalidate(&mut self) {
        self.effort = None;
        self.key = Self::blank();
        self.kept = None;
        self.failure = None;
        self.confirm_forget = false;
        self.paste = None;
    }

    fn run(&mut self, task: impl FnOnce(&Config) -> Result<Reply, ()> + Send + 'static) {
        if self.pending.is_some() || !self.valid() {
            return;
        }
        let config = self.config();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(Mutex::new(rx));
        self.failure = None;
        self.paste = None;
        // A spawn failure disconnects the channel and follows the same
        // redacted error path as an unavailable credential service.
        let _ = std::thread::Builder::new()
            .name("api-credential".into())
            .spawn(move || {
                let _ = tx.send(task(&config).map_err(|()| Phrase::ApiSeatKeyStore));
            });
    }

    fn check(&mut self) {
        if self.kept.is_none() {
            self.run(|config| vault::contains(config).map(Reply::Presence));
        }
    }

    fn save(&mut self) {
        if self.pending.is_none() && self.valid() && key_fault(&self.key).is_none() {
            self.focus(None);
            let key = std::mem::replace(&mut self.key, Self::blank());
            self.run(move |config| vault::save(config, &key).map(|()| Reply::Presence(true)));
        }
    }

    fn current(&self, state: &LobbyState) -> bool {
        !state.room_away
            && matches!(state.lobby.screen(), Screen::Table)
            && state.lobby.session_serial() == self.session
            && state
                .lobby
                .awaiting()
                .is_some_and(|ticket| ticket.game_id == self.game)
            && state.lobby.games().iter().any(|room| {
                room.id == self.game
                    && room.state == "waiting"
                    && room.seats.iter().any(|chair| {
                        chair.seat == u32::from(self.seat)
                            && !chair.you
                            && chair.mcp_offer.map(|o| o.id) == self.offer
                            && match &self.deck {
                                Some(DeckChoice::Locked(name)) => {
                                    chair.mcp_deck_locked && name == &chair.deck
                                }
                                _ => !chair.mcp_deck_locked,
                            }
                            && (state.offline.is_some()
                                || mcp::online::can_offer_api(state, room, chair))
                    })
            })
    }
}

fn open(seat: u8, state: &mut LobbyState, scroll: &mut Scrolled) {
    let Some(ticket) = state.lobby.awaiting() else {
        return;
    };
    let mut sheet = Sheet::new(
        ticket.game_id.clone(),
        state.lobby.session_serial(),
        seat,
        0,
    );
    if let Some(chair) = state
        .lobby
        .games()
        .iter()
        .find(|room| room.id == sheet.game)
        .and_then(|room| {
            room.seats
                .iter()
                .find(|chair| chair.seat == u32::from(seat))
        })
    {
        sheet.offer = chair.mcp_offer.map(|o| o.id);
        if chair.mcp_deck_locked {
            sheet.deck = Some(DeckChoice::Locked(chair.deck.clone()));
        }
    }
    if state.mcp_sheet_open() || !sheet.current(state) {
        return;
    }
    presets::close(state);
    panes::close(state);
    state.menu = None;
    sheet.check();
    state.api = Some(sheet);
    scroll.set(List::ChairSheet, 0.);
}

pub(super) fn handle(press: Press, state: &mut LobbyState, scroll: &mut Scrolled) {
    if let Press::Open(seat) = press {
        open(seat, state, scroll);
        return;
    }
    state.menu = None;
    if let Press::Deck(i) = press {
        if state
            .api
            .as_ref()
            .is_some_and(|s| !matches!(s.deck, Some(DeckChoice::Locked(_))))
        {
            pick_deck(state, i);
        }
        return;
    }
    let Some(s) = state.api.as_mut().filter(|s| s.pending.is_none()) else {
        return;
    };
    match press {
        Press::AgentDeck if !matches!(s.deck, Some(DeckChoice::Locked(_))) => {
            s.focus(None);
            s.deck = Some(DeckChoice::Agent);
            if s.failure == Some(Phrase::LibraryReadFailed) {
                s.failure = None;
            }
        }
        Press::Menu(menu) => {
            s.focus(None);
            state.menu = Some(menu);
            scroll.set(List::Menu, 0.);
        }
        Press::Model(i) => {
            if let Some(model) = s.models().get(i) {
                s.model = TextBuffer::new(model);
                s.effort = None;
                s.check();
            }
        }
        Press::Effort(i) => s.effort = s.efforts().get(i).copied(),
        Press::Preset(i) if i < PRESETS.len() => {
            let deck = s.deck.take();
            let offer = s.offer;
            *s = Sheet::new(s.game.clone(), s.session, s.seat, i);
            s.offer = offer;
            s.deck = deck;
            s.check();
        }
        Press::Adapter(i) if i < ADAPTERS.len() => {
            s.focus(None);
            s.adapter = ADAPTERS[i];
            s.invalidate();
            s.check();
        }
        Press::Focus(field) => {
            s.focus(Some(field));
            if field != Field::Base {
                s.check();
            }
        }
        Press::Save => s.save(),
        Press::Forget if s.kept == Some(true) => {
            if s.confirm_forget {
                s.focus(None);
                s.run(|config| vault::forget(config).map(|()| Reply::Presence(false)));
            } else {
                s.focus(None);
                s.confirm_forget = true;
            }
        }
        Press::Start if s.kept == Some(true) && s.key.is_empty() && s.deck.is_some() => {
            s.focus(None);
            s.run(|config| vault::load(config)?.map(Reply::Key).ok_or(()));
        }
        _ => {}
    }
}

pub(in crate::lobby) fn poll(state: &mut ResMut<LobbyState>) {
    let Some(sheet) = state.api.as_ref() else {
        return;
    };
    if !sheet.current(state) {
        state.api = None;
        state.menu = None;
        return;
    }
    let Some(rx) = &sheet.pending else { return };
    let answer = match rx
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .try_recv()
    {
        Ok(answer) => answer,
        Err(mpsc::TryRecvError::Empty) => return,
        Err(mpsc::TryRecvError::Disconnected) => Err(Phrase::ApiSeatFailure),
    };
    let Some(s) = state.api.as_mut() else { return };
    s.pending = None;
    match answer {
        Ok(Reply::Presence(present)) => s.kept = Some(present),
        Ok(Reply::Deck(name, document)) => s.deck = Some(DeckChoice::Library { name, document }),
        Ok(Reply::Key(key)) => {
            let seat = s.seat;
            let config = s.config();
            let Some(deck) = &s.deck else { return };
            let document = deck.document();
            if mcp::start_api(state, seat, config, key, document) {
                state.api = None;
            } else if let Some(s) = state.api.as_mut() {
                s.failure = Some(Phrase::ApiSeatFailure);
            }
        }
        Err(reason) => s.failure = Some(reason),
    }
}

fn pick_deck(state: &mut LobbyState, i: usize) {
    use crate::lobby::central::decks::{play_commanders, play_rows};
    use baylee_client_core::deckbuilder::{
        DeckBuilder,
        transfer::{FormatId, VersionRows},
    };
    let handle = state.central_handle();
    let Some(s) = state.api.as_mut().filter(|s| s.pending.is_none()) else {
        return;
    };
    s.focus(None);
    s.deck = None;
    s.failure = Some(Phrase::LibraryReadFailed);
    let Some(deck) = state.lobby.decks().get(i).filter(|d| d.blocked.is_empty()) else {
        return;
    };
    if let Some(offline) = &state.offline {
        if let Some(rows) = offline.api_deck(&deck.id) {
            let mut editor = DeckBuilder::new();
            editor.open_version_export(rows);
            s.deck = Some(DeckChoice::Library {
                name: deck.name.clone(),
                document: editor.export(FormatId::Json).text,
            });
            s.failure = None;
        }
        return;
    }
    let Some(handle) = handle else { return };
    let Ok(id) = uuid::Uuid::try_parse(&deck.id) else {
        return;
    };
    let Ok(revision) = handle.listed_deck_revision(id) else {
        return;
    };
    let (tx, rx) = mpsc::channel();
    if handle.submit(async move |account| {
        let reply = account
            .deck_version(id, revision)
            .await
            .and_then(|v| {
                if v.id != id || v.revision != revision {
                    return Err(baylee_account::Error::Rejected);
                }
                let d = v.draft;
                let mut editor = DeckBuilder::new();
                editor.open_version_export(VersionRows {
                    name: d.name.clone(),
                    cards: play_rows(&d.cards)?,
                    sideboard: play_rows(&d.sideboard)?,
                    commanders: play_commanders(&d.commanders)?,
                });
                Ok(Reply::Deck(d.name, editor.export(FormatId::Json).text))
            })
            .map_err(|_| Phrase::LibraryReadFailed);
        let _ = tx.send(reply);
    }) {
        s.pending = Some(Mutex::new(rx));
        s.failure = None;
    }
}
