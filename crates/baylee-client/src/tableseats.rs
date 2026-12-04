//! Language-model chairs at a table this client hosts (`docs/llm-seat.md`
//! §"A language model at your table"): the host picks, for an open chair, a
//! profile of the settings file and the model and effort over it, and this
//! client starts a seat bridge (`baylee-seat join … --tethered`) that takes
//! that chair. Before the game a change starts the chair's bridge again;
//! during it, in a debug build only, the running bridge is told and plays
//! the new mind from its next decision (`Order`).
//!
//! Every decision is `baylee_client_core::llmseat::seating` and tested
//! there; this is the shell round it: the file read, the bridges run, the
//! local server asked what models it has, and the room compared with the
//! plan once a frame (cheap: a few comparisons and no allocation while
//! nothing is to be started or stopped).
//!
//! Desktop and a gateway only: a browser and a phone have no bridge beside
//! them, and an offline table (`LocalHost`) is the house's alone.

use baylee_client_core::llmseat::chair::tool_of;
pub(crate) use baylee_client_core::llmseat::chair::{ChairDraft, DraftDeck};
use baylee_client_core::llmseat::detect::Found;
use baylee_client_core::llmseat::door::Doors;
use baylee_client_core::llmseat::models::{Resolved, listing_url, parse_listing};
pub(crate) use baylee_client_core::llmseat::seating::Phase;
pub(crate) use baylee_client_core::llmseat::seating::Preset;
use baylee_client_core::llmseat::seating::{
    ChairModel, Change, DECKS, LIVE_CHANGES, Refusal, Seating, endpoint, models_for, resolved,
};
// What runs the bridges: a native build's only.
#[cfg(not(target_arch = "wasm32"))]
use baylee_client_core::llmseat::door::{Admission, admission_for, ticket_request};
#[cfg(not(target_arch = "wasm32"))]
use baylee_client_core::llmseat::seating::{Launch, Running, Step, bridge_args};
use baylee_client_core::llmseat::{CliTool, Profile, SeatSettings};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

/// The room a reconcile is about: what the lobby lists of it.
pub(crate) struct Room<'a> {
    /// Its id.
    pub(crate) id: &'a str,
    /// The gateway's address.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // read where bridges run
    pub(crate) gateway: &'a str,
    /// Waiting for players, or playing.
    pub(crate) phase: Phase,
    /// The chairs no one sits in and the host has left open.
    pub(crate) open: Vec<u32>,
    /// The host's session at the gateway, which asks for a chair's ticket
    /// (`baylee_client_core::llmseat::door`).
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // read where bridges run
    pub(crate) session: Option<&'a str>,
    /// Whether the host is a guest, who is handed no chair ticket.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // read where bridges run
    pub(crate) host_is_guest: bool,
    /// Whether the gateway takes guests, the bridge's door without one.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // read where bridges run
    pub(crate) guests: bool,
}

/// Chair tickets that came back, waiting to be taken: the chair, the plan
/// version asked for, and the status and body (`None` for no answer).
type Tickets = Arc<Mutex<Vec<(u32, u64, Option<(u16, String)>)>>>;

/// What the host can press for a language-model chair.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LlmPress {
    /// Play the profile at this place of [`TableSeats::profiles`].
    Profile(usize),
    /// Play the model at this place of [`TableSeats::models`].
    Model(usize),
    /// Think at the effort at this place of the model's efforts; `None` is
    /// the model's own.
    Effort(Option<usize>),
    /// No language model here any more (before the game).
    Remove,
    /// The house plays this chair from its next decision (during a debug
    /// build's game).
    House,
}

/// What the host can press in the sheet of a chair
/// (`lobby::room::chair`). Everything but [`ChairPress::Seat`] and
/// [`ChairPress::Remove`] changes the sheet's draft alone: no bridge is
/// started or stopped until the host seats the model.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ChairPress {
    /// Play the profile at this place of [`TableSeats::profiles`].
    Adapter(usize),
    /// Add this ready-made adapter to the settings file, and play it.
    Add(Preset),
    /// Play the model at this place of [`TableSeats::draft_models`].
    Model(usize),
    /// Think at the effort at this place of the model's efforts; `None` is
    /// the model's own.
    Effort(Option<usize>),
    /// Bring the account's deck at this place of the lobby's decks.
    AccountDeck(usize),
    /// Bring the acceptance deck at this place of [`DECKS`].
    AcceptanceDeck(usize),
    /// Keep the chosen model and effort as the profile's, in the file.
    Keep,
    /// Look for this machine's agent CLIs again.
    Recheck,
    /// Seat the model as chosen (or apply the changes to a seated one).
    Seat,
    /// No language model here any more.
    Remove,
    /// Put the caret in the adapter's key box.
    KeyFocus,
    /// Hand the typed key to this machine's credential store.
    KeyKeep,
    /// Forget the key kept for the adapter.
    KeyForget,
}

/// What [`TableSeats::seat_draft`] leaves the room to do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Seated {
    /// The chair.
    pub(crate) chair: u32,
    /// Whether the chair gained its model now: the room opens a chair the
    /// house holds.
    pub(crate) open_it: bool,
    /// The account's deck chosen for it, by its place in the lobby's decks.
    pub(crate) account_deck: Option<usize>,
}

/// What a look for one agent CLI on this machine came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CliSeen {
    /// The tool looked for.
    pub(crate) tool: CliTool,
    /// Where its program is; `None` where this machine has none.
    pub(crate) found: Option<Found>,
    /// The version it says it is, where it said one.
    pub(crate) version: Option<String>,
    /// The models it lists, encoded as `seatbin::discover_cli_models`
    /// returns them.
    pub(crate) models: Vec<String>,
}

/// Where the look for this machine's agent CLIs stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum CliLook {
    /// Not looked yet (and never, in a test or a browser).
    NotAsked,
    /// Out: some tools have not answered.
    Asking,
    /// Every tool answered.
    Done,
}

/// What a server on this machine said of its models, for the sheet's line
/// under an adapter that plays through one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Listing {
    /// Asked, and not answered yet.
    Asking,
    /// Answered, with this many models: none where nothing answered there.
    Listed(usize),
}

/// The looks that came back, waiting to be taken.
type Looks = Arc<Mutex<Vec<CliSeen>>>;

/// What listings came back, by address, waiting to be taken.
type Listings = Arc<Mutex<Vec<(String, Vec<String>)>>>;

/// The settings file as last read.
struct File {
    /// Named to the bridges, which a browser does not run.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    path: String,
    settings: Result<Option<SeatSettings>, String>,
}

/// Language-model chairs of the room this client hosts.
#[derive(Default)]
pub(crate) struct TableSeats {
    seating: Seating,
    file: Option<File>,
    /// Chairs the house plays now on a debug order.
    house_now: BTreeSet<u32>,
    /// What to say under a chair: a refusal, or what its bridge said last.
    said: BTreeMap<u32, String>,
    /// The password of the room this client opened last, for its bridges
    /// (handed over in their environment, never their arguments).
    password: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    bridges: BTreeMap<u32, (u64, crate::seatbin::Bridge)>,
    /// The plan versions whose bridge did not start: not tried again.
    #[cfg(not(target_arch = "wasm32"))]
    failed: BTreeMap<u32, u64>,
    /// What each bridge had printed, and whether it had ended, when the
    /// page was last told: a new line or an end is a change to draw.
    #[cfg(not(target_arch = "wasm32"))]
    heard: BTreeMap<u32, (usize, bool)>,
    /// What a server on this machine listed, by its listing's address.
    listed: BTreeMap<String, Vec<String>>,
    /// Listings asked for, answered or not.
    asked: BTreeSet<String>,
    answers: Listings,
    /// Chair tickets asked for and not answered yet.
    doors: Doors,
    /// Chair tickets answered, waiting to be taken.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    tickets: Tickets,
    /// What the open chair sheet is choosing, before Seat.
    draft: Option<ChairDraft>,
    /// What the sheet says of its last press: why an adapter was not added,
    /// that a choice was kept as the profile's.
    draft_said: Option<String>,
    /// The agent CLIs looked for on this machine, as each look came back.
    clis: Vec<CliSeen>,
    /// Whether the CLIs were looked for at all.
    looked: bool,
    /// How many looks are still out.
    looking: usize,
    /// The looks that came back, waiting to be taken.
    looks: Looks,
    /// Counts every change the in-game panel draws, so it rebuilds only on
    /// one.
    pub(crate) revision: u64,
    /// What a test says this client offers, over [`offer`] (a test opens
    /// no store, so it would always be `Absent`).
    #[cfg(test)]
    pub(crate) offer_in_test: Option<Offer>,
}

/// What a room's open chair offers for a language model.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Offer {
    /// Nothing: not a desktop build, or no settings store (a test), where
    /// no bridge could ever run.
    Absent,
    /// The control, drawn off with its reason: a desktop whose install
    /// lacks the bridge (beta.6's packages shipped none).
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Missing,
    /// The control, live. With no adapter in the settings file yet, its
    /// sheet says so and offers the ones to add.
    Ready,
}

impl Offer {
    /// The offer of a build that is or is not a desktop with its store
    /// open, and finds its bridge or not.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn of(desktop_with_store: bool, bridge: bool) -> Self {
        match (desktop_with_store, bridge) {
            (false, _) => Self::Absent,
            (true, false) => Self::Missing,
            (true, true) => Self::Ready,
        }
    }
}

/// What this client offers: a desktop, its store opened (never in a test),
/// and a bridge beside it.
pub(crate) fn offer() -> Offer {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::OnceLock;
        static FOUND: OnceLock<bool> = OnceLock::new();
        let desk = crate::seatpanel::DESKTOP && crate::settings::store_is_open();
        Offer::of(
            desk,
            desk && *FOUND.get_or_init(|| crate::seatbin::program().is_some()),
        )
    }
    #[cfg(target_arch = "wasm32")]
    Offer::Absent
}

/// Whether this client can seat a language model at all.
pub(crate) fn available() -> bool {
    offer() == Offer::Ready
}

/// The provider's address variable on this machine (the bridge inherits it).
fn env_base(profile: &Profile) -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        profile
            .provider
            .base_env()
            .and_then(|name| std::env::var(name).ok())
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = profile;
        None
    }
}

impl TableSeats {
    /// What an open chair of a room this client hosts offers.
    #[cfg_attr(not(test), allow(clippy::unused_self))]
    pub(crate) fn offer(&self) -> Offer {
        #[cfg(test)]
        if let Some(offer) = self.offer_in_test {
            return offer;
        }
        offer()
    }

    /// What the chair plays, when a language model is planned there.
    pub(crate) fn planned(&self, chair: u32) -> Option<&ChairModel> {
        self.seating.chair(chair).map(|p| &p.model)
    }

    /// The deck the chair brings.
    pub(crate) fn deck(&self, chair: u32) -> Option<&str> {
        self.seating.chair(chair).map(|p| p.deck.as_str())
    }

    /// Whether the house plays the chair now, on a debug order.
    pub(crate) fn house_now(&self, chair: u32) -> bool {
        self.house_now.contains(&chair)
    }

    /// Whether the panel lights `press` for `chair`: the house where it
    /// plays the chair now, else the profile, model and effort the chair
    /// plays; never both, so a chair the house took over shows no model.
    pub(crate) fn lit(&self, chair: u32, press: LlmPress) -> bool {
        let house = self.house_now(chair);
        if press == LlmPress::House {
            return house;
        }
        let Some(planned) = self.planned(chair).filter(|_| !house) else {
            return false;
        };
        match press {
            LlmPress::Profile(at) => self
                .profiles()
                .get(at)
                .is_some_and(|(name, _)| *name == planned.profile),
            LlmPress::Model(at) => self
                .models(chair)
                .get(at)
                .is_some_and(|m| m.id == planned.model),
            LlmPress::Effort(None) => planned.effort.is_none(),
            LlmPress::Effort(Some(at)) => self.current(chair).is_some_and(|current| {
                current.efforts.get(at).copied() == planned.effort.as_deref()
            }),
            _ => false,
        }
    }

    /// Every chair a language model is planned for.
    pub(crate) fn chairs(&self) -> Vec<u32> {
        self.seating.chairs().map(|(chair, _)| chair).collect()
    }

    /// No language model plays `chair` any more; its bridge stops before
    /// the game.
    pub(crate) fn unplan(&mut self, chair: u32) {
        if self.seating.chair(chair).is_some() {
            self.seating.unplan(chair);
            self.said.remove(&chair);
            self.revision += 1;
        }
    }

    /// Remembers the password of a room this client is opening.
    pub(crate) fn remember_password(&mut self, password: &str) {
        self.password = (!password.is_empty()).then(|| password.to_string());
    }

    /// Reads the settings file again.
    // Bridge settings files are desktop-only; method form keeps callers uniform on wasm.
    #[cfg_attr(target_arch = "wasm32", allow(clippy::unused_self))]
    pub(crate) fn read_file(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            use baylee_client_core::llmseat::store::{configured_path, load};
            use baylee_client_core::userdirs::{Os, real_env};
            // No test reads this machine's file: it holds what the test
            // said it does (`file_in_test`), whoever runs it.
            if cfg!(test) {
                return;
            }
            self.file = configured_path(Os::current(), &real_env).map(|path| File {
                settings: load(&path),
                path: path.display().to_string(),
            });
        }
    }

    /// The file's profiles, by name, in the file's order.
    pub(crate) fn profiles(&self) -> Vec<(&str, &Profile)> {
        match self.file.as_ref().map(|f| &f.settings) {
            Some(Ok(Some(settings))) => settings
                .profiles
                .iter()
                .map(|(name, profile)| (name.as_str(), profile))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Why the file gives no profile, for the line under the chair.
    pub(crate) fn file_refused(&self) -> Option<&str> {
        match self.file.as_ref().map(|f| &f.settings) {
            Some(Err(why)) => Some(why),
            _ => None,
        }
    }

    fn profile(&self, name: &str) -> Option<&Profile> {
        self.profiles()
            .into_iter()
            .find(|(n, _)| *n == name)
            .map(|(_, p)| p)
    }

    /// The models the chair is offered, its profile's endpoint's: known by
    /// this build, listed by a server on this machine, and the one it plays.
    pub(crate) fn models(&self, chair: u32) -> Vec<Resolved> {
        self.planned(chair)
            .map_or_else(Vec::new, |model| self.models_of(model))
    }

    /// The model the chair plays, resolved.
    pub(crate) fn current(&self, chair: u32) -> Option<Resolved> {
        self.current_of(self.planned(chair)?)
    }

    /// The models `model`'s profile offers, and `model`'s own wherever it
    /// is not among them.
    fn models_of(&self, model: &ChairModel) -> Vec<Resolved> {
        let Some(profile) = self.profile(&model.profile) else {
            return Vec::new();
        };
        let base = env_base(profile);
        let listed = self.listed_for(profile, base.as_deref());
        let mut out = models_for(profile, base.as_deref(), listed);
        if !out.iter().any(|m| m.id == model.model) {
            out.push(resolved(profile, base.as_deref(), &model.model, listed));
        }
        out
    }

    /// `model`, resolved over its profile.
    fn current_of(&self, model: &ChairModel) -> Option<Resolved> {
        let profile = self.profile(&model.profile)?;
        let base = env_base(profile);
        let listed = self.listed_for(profile, base.as_deref());
        Some(resolved(profile, base.as_deref(), &model.model, listed))
    }

    /// The settings file, where it reads and there is one.
    fn settings(&self) -> Option<&SeatSettings> {
        match self.file.as_ref().map(|f| &f.settings) {
            Some(Ok(Some(settings))) => Some(settings),
            _ => None,
        }
    }

    // ------------------------------------------------------ the chair's sheet

    /// What the open chair sheet is choosing.
    pub(crate) fn draft(&self) -> Option<&ChairDraft> {
        self.draft.as_ref()
    }

    /// Opens the sheet on `chair`: what the chair plays, else the file's
    /// first choice, read afresh; and looks, once, for the agent CLIs this
    /// machine has. Nothing is planned and no bridge starts until
    /// [`Self::seat_draft`].
    pub(crate) fn open_draft(&mut self, chair: u32) {
        self.read_file();
        self.draft = Some(ChairDraft::open(
            chair,
            self.seating.chair(chair),
            self.settings(),
        ));
        self.draft_said = None;
        self.look_for_clis(false);
        self.revision += 1;
    }

    /// Puts the sheet away, its choices with it.
    pub(crate) fn close_draft(&mut self) {
        if self.draft.take().is_some() {
            self.draft_said = None;
            self.revision += 1;
        }
    }

    /// The profile the draft plays.
    pub(crate) fn draft_profile(&self) -> Option<(&str, &Profile)> {
        let name = &self.draft.as_ref()?.model.as_ref()?.profile;
        self.profiles().into_iter().find(|(n, _)| n == name)
    }

    /// The models the draft's profile offers.
    pub(crate) fn draft_models(&self) -> Vec<Resolved> {
        self.draft
            .as_ref()
            .and_then(|draft| draft.model.as_ref())
            .map_or_else(Vec::new, |model| self.models_of(model))
    }

    /// The model the draft plays, resolved.
    pub(crate) fn draft_current(&self) -> Option<Resolved> {
        self.current_of(self.draft.as_ref()?.model.as_ref()?)
    }

    /// What the sheet says of its last press.
    pub(crate) fn draft_said(&self) -> Option<&str> {
        self.draft_said.as_deref()
    }

    /// Whether the draft's model and effort are its profile's own: nothing
    /// for *Keep as the profile's* to write.
    pub(crate) fn draft_is_the_profiles(&self) -> bool {
        let model = self.draft.as_ref().and_then(|draft| draft.model.as_ref());
        match (model, self.draft_profile()) {
            (Some(model), Some((_, profile))) => {
                model.model == profile.model && model.effort == profile.effort
            }
            _ => true,
        }
    }

    /// Whether Seat would change the chair: [`ChairDraft::changes`].
    pub(crate) fn draft_changes(&self) -> bool {
        self.draft
            .as_ref()
            .is_some_and(|draft| draft.changes(self.seating.chair(draft.chair)))
    }

    /// The ready-made adapters the sheet offers to add: the agent CLIs
    /// found on this machine that the file does not play yet, then the APIs
    /// it has no profile for ([`baylee_client_core::llmseat::chair::addable`]).
    pub(crate) fn addable(&self) -> Vec<Preset> {
        baylee_client_core::llmseat::chair::addable(self.settings(), &|tool| {
            self.cli(tool).is_some_and(|seen| seen.found.is_some())
        })
    }

    /// The agent CLI the draft's adapter plays through.
    pub(crate) fn draft_tool(&self) -> Option<CliTool> {
        self.draft_profile()
            .and_then(|(_, profile)| tool_of(profile))
    }

    /// Where the draft's adapter asks a server on this machine for its
    /// models, and what that said; `None` for a CLI and for an address
    /// elsewhere, whose listing would need the key.
    pub(crate) fn draft_server(&self) -> Option<(String, Listing)> {
        let (_, profile) = self.draft_profile()?;
        if profile.provider == baylee_client_core::llmseat::Provider::Cli {
            return None;
        }
        let base = env_base(profile);
        let url = listing_url(endpoint(profile, base.as_deref()))?;
        let listing = self
            .listed
            .get(&url)
            .map_or(Listing::Asking, |ids| Listing::Listed(ids.len()));
        Some((url, listing))
    }

    /// The entry the draft's adapter keeps its key under, for one that
    /// plays through an API and needs a key there; `None` for a CLI and for
    /// a server on this machine.
    pub(crate) fn draft_key_entry(&self) -> Option<baylee_client_core::llmseat::keys::KeyEntry> {
        use baylee_client_core::llmseat::keys;
        let (_, profile) = self.draft_profile()?;
        let base = env_base(profile);
        let address = keys::address(
            profile.provider,
            profile.base_url.as_deref(),
            base.as_deref(),
        )?;
        keys::needs_a_key(profile.provider, &address)
            .then(|| keys::entry(profile, base.as_deref()))
            .flatten()
    }

    /// Does what a press in the chair's sheet asks of its draft. Seat,
    /// Remove and the key box are the room's to carry out
    /// ([`Self::seat_draft`], `RoomPress::Chair`).
    pub(crate) fn draft_press(&mut self, press: ChairPress) {
        self.draft_said = None;
        self.revision += 1;
        match press {
            ChairPress::Adapter(at) => {
                let picked = self
                    .profiles()
                    .get(at)
                    .map(|(name, profile)| ((*name).to_string(), (*profile).clone()));
                if let (Some((name, profile)), Some(draft)) = (picked, self.draft.as_mut()) {
                    draft.pick(&name, &profile);
                }
            }
            ChairPress::Add(preset) => self.add_adapter(preset),
            ChairPress::Model(at) => {
                let choice = self.draft_models().into_iter().nth(at);
                let model = self.draft.as_mut().and_then(|draft| draft.model.as_mut());
                if let (Some(choice), Some(model)) = (choice, model) {
                    model.choose_model(&choice);
                }
            }
            ChairPress::Effort(at) => {
                let current = self.draft_current();
                let model = self.draft.as_mut().and_then(|draft| draft.model.as_mut());
                if let (Some(current), Some(model)) = (current, model) {
                    let effort = at.and_then(|at| current.efforts.get(at).copied());
                    model.choose_effort(&current, effort);
                }
            }
            ChairPress::AccountDeck(at) => {
                if let Some(draft) = self.draft.as_mut() {
                    draft.deck = DraftDeck::Account(at);
                }
            }
            ChairPress::AcceptanceDeck(at) => {
                if let Some(draft) = self.draft.as_mut()
                    && at < DECKS.len()
                {
                    draft.deck = DraftDeck::Acceptance(at);
                }
            }
            ChairPress::Keep => self.keep_draft(),
            ChairPress::Recheck => {
                // A server on this machine is asked again too: one started
                // since the sheet opened lists its models now.
                if let Some((url, _)) = self.draft_server() {
                    self.asked.remove(&url);
                }
                self.look_for_clis(true);
            }
            ChairPress::Seat
            | ChairPress::Remove
            | ChairPress::KeyFocus
            | ChairPress::KeyKeep
            | ChairPress::KeyForget => {}
        }
    }

    /// Makes the draft the chair's plan and puts the sheet away: a new
    /// chair is planned (its bridge starts once the room lists it open), a
    /// seated one is planned again only where its model or its acceptance
    /// deck changed, so Seat on an untouched sheet starts nothing anew.
    /// `None` while the draft has no profile to play.
    pub(crate) fn seat_draft(&mut self, phase: Phase, level: &str) -> Option<Seated> {
        let model = self.draft.as_ref()?.model.clone()?;
        let draft = self.draft.take()?;
        self.draft_said = None;
        self.revision += 1;
        let planned = self.seating.chair(draft.chair);
        let open_it = planned.is_none();
        let deck = match draft.deck {
            DraftDeck::Acceptance(at) => DECKS.get(at).copied(),
            DraftDeck::Kept | DraftDeck::Account(_) => None,
        };
        let again = planned.is_none_or(|planned| planned.model != model) || deck.is_some();
        if again {
            self.said.remove(&draft.chair);
            if open_it || phase == Phase::Waiting {
                if phase == Phase::Waiting {
                    self.seating.plan(draft.chair, model, deck);
                }
            } else {
                self.change(draft.chair, Some(model), phase, level);
            }
        }
        Some(Seated {
            chair: draft.chair,
            open_it: open_it && phase == Phase::Waiting,
            account_deck: match draft.deck {
                DraftDeck::Account(at) => Some(at),
                DraftDeck::Kept | DraftDeck::Acceptance(_) => None,
            },
        })
    }

    /// Adds `preset`'s profile to the settings file and plays it in the
    /// draft: a CLI found off `PATH` with its whole path as the profile's
    /// program. A file that cannot be used is left as it is, and the sheet
    /// says why.
    // Bridge settings files are desktop-only; method form keeps callers uniform on wasm.
    #[cfg_attr(target_arch = "wasm32", allow(clippy::unused_self))]
    fn add_adapter(&mut self, preset: Preset) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            use baylee_client_core::llmseat::chair::add;
            self.read_file();
            let found = preset
                .tool()
                .and_then(|tool| self.cli(tool))
                .and_then(|seen| seen.found.clone());
            let Some(file) = self.file.as_ref() else {
                self.draft_said = Some("this system names no configuration directory".into());
                return;
            };
            let mut settings = match &file.settings {
                Ok(Some(settings)) => settings.clone(),
                Ok(None) => SeatSettings::default(),
                Err(why) => {
                    self.draft_said = Some(why.clone());
                    return;
                }
            };
            let name = add(preset, &mut settings, found.as_ref());
            let path = std::path::PathBuf::from(&file.path);
            match baylee_client_core::llmseat::store::save(&path, &settings) {
                Ok(()) => {
                    self.read_file();
                    let profile = self.profile(&name).cloned();
                    if let (Some(profile), Some(draft)) = (profile, self.draft.as_mut()) {
                        draft.pick(&name, &profile);
                    }
                }
                Err(why) => self.draft_said = Some(why),
            }
        }
        #[cfg(target_arch = "wasm32")]
        let _ = preset;
    }

    /// Keeps the draft's model and effort as its profile's, in the file.
    // Bridge settings files are desktop-only; method form keeps callers uniform on wasm.
    #[cfg_attr(target_arch = "wasm32", allow(clippy::unused_self))]
    fn keep_draft(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(model) = self.draft.as_ref().and_then(|draft| draft.model.clone()) else {
                return;
            };
            self.read_file();
            let Some(File {
                path,
                settings: Ok(Some(settings)),
            }) = self.file.as_mut()
            else {
                self.draft_said = Some("the settings file could not be read".into());
                return;
            };
            let Some(profile) = settings.profiles.get_mut(&model.profile) else {
                self.draft_said = Some(format!("the file has no profile «{}»", model.profile));
                return;
            };
            model.save_into(profile);
            let path = std::path::PathBuf::from(&*path);
            if let Err(why) = baylee_client_core::llmseat::store::save(&path, settings) {
                self.draft_said = Some(why);
            }
            self.read_file();
        }
    }

    // ------------------------------------------------- this machine's CLIs

    /// What the look for `tool` came to, once it is back.
    pub(crate) fn cli(&self, tool: CliTool) -> Option<&CliSeen> {
        self.clis.iter().find(|seen| seen.tool == tool)
    }

    /// Where the look for this machine's agent CLIs stands.
    pub(crate) fn cli_look(&self) -> CliLook {
        if self.looking > 0 {
            CliLook::Asking
        } else if self.looked {
            CliLook::Done
        } else {
            CliLook::NotAsked
        }
    }

    /// Looks for every agent CLI this build speaks, each on a thread of its
    /// own (a look runs the tool for its version and its models): once, or
    /// `again` on the sheet's own button. What was found stands until its
    /// new look is back, so the sheet does not empty while it waits.
    // Programs are a desktop's; method form keeps callers uniform on wasm.
    #[cfg_attr(target_arch = "wasm32", allow(clippy::unused_self))]
    pub(crate) fn look_for_clis(&mut self, again: bool) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.looking > 0 || (self.looked && !again) || !crate::settings::store_is_open() {
                return;
            }
            self.looked = true;
            for tool in CliTool::ALL {
                self.looking += 1;
                // The look answers for the tool's listing too.
                self.asked.insert(format!("cli:{}", tool.name()));
                let looks = Arc::clone(&self.looks);
                std::thread::spawn(move || {
                    let seen = crate::seatbin::look_for_cli(tool);
                    looks
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(seen);
                });
            }
            self.revision += 1;
        }
        #[cfg(target_arch = "wasm32")]
        let _ = again;
    }

    /// Takes the looks that came back.
    fn land_looks(&mut self) {
        let landed =
            std::mem::take(&mut *self.looks.lock().unwrap_or_else(PoisonError::into_inner));
        for seen in landed {
            self.looking = self.looking.saturating_sub(1);
            self.note_cli(seen);
        }
    }

    /// Notes what a look came to: the tool as found, and its models as its
    /// listing. A tool not found leaves its listing to a profile that names
    /// a program of its own ([`Self::ask_listings`]).
    fn note_cli(&mut self, seen: CliSeen) {
        let key = format!("cli:{}", seen.tool.name());
        if seen.found.is_some() {
            self.listed.insert(key, seen.models.clone());
        } else {
            self.asked.remove(&key);
        }
        self.clis.retain(|known| known.tool != seen.tool);
        self.clis.push(seen);
        self.revision += 1;
    }

    /// What a test says this machine has: no test looks for a program.
    #[cfg(test)]
    pub(crate) fn seen_in_test(&mut self, seen: CliSeen) {
        self.looked = true;
        self.note_cli(seen);
    }

    /// The settings file a test says this machine has: no test reads one.
    #[cfg(test)]
    pub(crate) fn file_in_test(&mut self, settings: Option<SeatSettings>) {
        self.file = Some(File {
            path: String::new(),
            settings: Ok(settings),
        });
    }

    fn listed_for(&self, profile: &Profile, base: Option<&str>) -> &[String] {
        let ep = endpoint(profile, base);
        if profile.provider == baylee_client_core::llmseat::Provider::Cli {
            return ep
                .tool
                .and_then(|tool| self.listed.get(&format!("cli:{}", tool.name())))
                .map_or(&[], Vec::as_slice);
        }
        listing_url(ep)
            .and_then(|url| self.listed.get(&url))
            .map_or(&[], Vec::as_slice)
    }

    /// What to say under the chair.
    pub(crate) fn said(&self, chair: u32) -> Option<String> {
        if let Some(said) = self.said.get(&chair) {
            return Some(said.clone());
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((_, bridge)) = self.bridges.get(&chair) {
            return bridge.last_line();
        }
        None
    }

    /// Does what a press on chair `chair` asks: the in-game panel's changes
    /// of a seated chair's mind (a debug build), and the sheet's Remove.
    /// What a chair plays before the game is chosen in its sheet, as a draft
    /// ([`Self::seat_draft`]).
    pub(crate) fn press(&mut self, chair: u32, press: LlmPress, phase: Phase, level: &str) {
        self.said.remove(&chair);
        self.revision += 1;
        match press {
            LlmPress::Profile(at) => {
                let picked = self
                    .profiles()
                    .get(at)
                    .map(|(name, profile)| ChairModel::of(name, profile));
                if let Some(model) = picked {
                    self.change(chair, Some(model), phase, level);
                }
            }
            LlmPress::Model(at) => {
                let models = self.models(chair);
                if let (Some(choice), Some(mut model)) =
                    (models.get(at), self.planned(chair).cloned())
                {
                    model.choose_model(choice);
                    self.change(chair, Some(model), phase, level);
                }
            }
            LlmPress::Effort(at) => {
                if let (Some(current), Some(mut model)) =
                    (self.current(chair), self.planned(chair).cloned())
                {
                    let effort = at.and_then(|at| current.efforts.get(at).copied());
                    if model.choose_effort(&current, effort) {
                        self.change(chair, Some(model), phase, level);
                    }
                }
            }
            LlmPress::Remove => {
                if phase == Phase::Waiting {
                    self.seating.unplan(chair);
                }
            }
            LlmPress::House => self.change(chair, None, phase, level),
        }
    }

    /// Changes what the chair plays: a new plan before the game, an order
    /// to its bridge during a debug build's.
    fn change(&mut self, chair: u32, to: Option<ChairModel>, phase: Phase, level: &str) {
        let house = to.is_none();
        match self.seating.change(chair, to, level, phase, LIVE_CHANGES) {
            Ok(Change::Reseat) => {}
            Ok(Change::Order(order)) => {
                #[cfg(not(target_arch = "wasm32"))]
                let sent = self
                    .bridges
                    .get_mut(&chair)
                    .ok_or_else(|| "no bridge plays this chair".to_string())
                    .and_then(|(_, bridge)| bridge.order(&order.line()));
                #[cfg(target_arch = "wasm32")]
                let sent: Result<(), String> = Err(format!("{order:?}"));
                match sent {
                    Ok(()) if house => {
                        self.house_now.insert(chair);
                    }
                    Ok(()) => {
                        self.house_now.remove(&chair);
                    }
                    Err(why) => {
                        self.said.insert(chair, why);
                    }
                }
            }
            Err(Refusal::NotLive) => {
                self.said.insert(
                    chair,
                    "a release build changes no mind during a game".to_string(),
                );
            }
            Err(Refusal::NotOurs) => {
                self.said
                    .insert(chair, "no language model of this client plays here".into());
            }
        }
    }

    /// Compares the room with the plan: enters or leaves it, starts the
    /// bridges a chair waits for and stops those whose plan moved on, and
    /// asks a server on this machine what it lists. `None` is no room of
    /// this client's: every bridge stops.
    pub(crate) fn reconcile(&mut self, room: Option<Room<'_>>) {
        self.land_listings();
        self.land_looks();
        let Some(room) = room else {
            if self.seating.room().is_some() {
                self.seating.leave();
                self.house_now.clear();
                self.said.clear();
                self.draft = None;
                self.draft_said = None;
                self.revision += 1;
            }
            self.doors = Doors::default();
            self.run(Phase::Waiting, &[], None);
            return;
        };
        if self.seating.room() != Some(room.id) {
            self.seating.enter(room.id);
            self.house_now.clear();
            self.said.clear();
            self.read_file();
            self.revision += 1;
        }
        self.ask_listings();
        self.land_tickets(&room);
        self.run(room.phase, &room.open, Some(&room));
    }

    /// Notes what the bridges said since the last look. A bridge's last line
    /// stands under its chair, in the room and on a debug build's in-game
    /// panel: one more line, or its end, is a change to draw
    /// ([`Self::revision`]); a quiet bridge rebuilds nothing.
    pub(crate) fn listen(&mut self) {
        self.land_listings();
        self.land_looks();
        if self.seating.room().is_some() {
            self.ask_listings();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let heard: BTreeMap<u32, (usize, bool)> = self
                .bridges
                .iter_mut()
                .map(|(chair, (_, bridge))| (*chair, (bridge.heard(), bridge.exited())))
                .collect();
            if heard != self.heard {
                self.heard = heard;
                self.revision += 1;
            }
        }
    }

    /// Starts and stops what [`Seating::steps`] says.
    // Bridge processes are desktop-only; method form keeps callers uniform on wasm.
    #[cfg_attr(target_arch = "wasm32", allow(unused_variables, clippy::unused_self))]
    fn run(&mut self, phase: Phase, open: &[u32], room: Option<&Room<'_>>) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut running: Vec<Running> = self
                .bridges
                .iter_mut()
                .map(|(chair, (version, bridge))| Running {
                    chair: *chair,
                    version: *version,
                    exited: bridge.exited(),
                })
                .collect();
            self.listen();
            // A bridge that did not start counts as one that ended: not
            // started again for that plan, and forgotten with it.
            self.failed.retain(|chair, version| {
                self.seating
                    .chair(*chair)
                    .is_some_and(|planned| planned.version == *version)
            });
            running.extend(self.failed.iter().map(|(chair, version)| Running {
                chair: *chair,
                version: *version,
                exited: true,
            }));
            // A chair waiting for its ticket is as good as started.
            running.extend(self.doors.running());
            for step in self.seating.steps(phase, open, &running) {
                self.revision += 1;
                match step {
                    Step::Stop(chair) => {
                        self.bridges.remove(&chair);
                        self.doors.forget(chair);
                    }
                    Step::Launch(chair) => {
                        if let Some(room) = room {
                            self.admit(chair, room);
                        }
                    }
                }
            }
        }
    }

    /// How `chair`'s bridge is to get in: a host signed in to an account
    /// asks the gateway for a chair ticket first, and the bridge starts when
    /// it comes ([`Self::land_tickets`]); a guest host's bridge goes in as a
    /// guest, where the gateway takes guests.
    #[cfg(not(target_arch = "wasm32"))]
    fn admit(&mut self, chair: u32, room: &Room<'_>) {
        let Some(version) = self.seating.chair(chair).map(|p| p.version) else {
            return;
        };
        match admission_for(room.host_is_guest, room.guests) {
            Ok(Some(admission)) => self.launch(chair, room.id, room.gateway, &admission),
            Ok(None) => {
                let Some(session) = room.session else {
                    self.said
                        .insert(chair, "sign in to seat a language model".into());
                    self.failed.insert(chair, version);
                    return;
                };
                self.doors.ask(chair, version);
                let url = format!(
                    "{}{}",
                    room.gateway.trim_end_matches('/'),
                    ticket_request(room.id, chair)
                );
                let mut request = ehttp::Request::post(url, b"{}".to_vec());
                request.headers = ehttp::Headers::new(&[
                    ("Accept", "application/json"),
                    ("Content-Type", "application/json"),
                ]);
                request
                    .headers
                    .insert("Authorization", format!("Bearer {session}"));
                let tickets = Arc::clone(&self.tickets);
                crate::transport::fetch(request, move |result| {
                    let answer = result
                        .ok()
                        .map(|r| (r.status, r.text().map_or_default(str::to_string)));
                    tickets
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push((chair, version, answer));
                });
            }
            Err(why) => {
                self.said.insert(chair, why);
                self.failed.insert(chair, version);
            }
        }
    }

    /// Takes the chair tickets that came back: a bridge starts on each one
    /// still waited for, or on a guest's door where the gateway took no
    /// ticket and takes guests; otherwise the chair says why it is empty.
    // Bridge processes are desktop-only; method form keeps callers uniform on wasm.
    #[cfg_attr(target_arch = "wasm32", allow(clippy::unused_self))]
    fn land_tickets(&mut self, room: &Room<'_>) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let landed =
                std::mem::take(&mut *self.tickets.lock().unwrap_or_else(PoisonError::into_inner));
            for (chair, version, answer) in landed {
                let answer = answer
                    .as_ref()
                    .map(|(status, body)| (*status, body.as_str()));
                match self.doors.answered(chair, version, answer, room.guests) {
                    None => {}
                    Some(Ok(admission)) => {
                        let current = self.seating.chair(chair).map(|p| p.version);
                        if current == Some(version) && room.phase == Phase::Waiting {
                            self.launch(chair, room.id, room.gateway, &admission);
                        }
                    }
                    Some(Err(why)) => {
                        self.said.insert(chair, why);
                        self.failed.insert(chair, version);
                    }
                }
                self.revision += 1;
            }
        }
        #[cfg(target_arch = "wasm32")]
        let _ = room;
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn launch(&mut self, chair: u32, room: &str, gateway: &str, admission: &Admission) {
        let Some(planned) = self.seating.chair(chair) else {
            return;
        };
        let (version, model, deck) = (planned.version, planned.model.clone(), planned.deck.clone());
        let Some(file) = &self.file else {
            return;
        };
        let Some(profile) = self.profile(&model.profile).cloned() else {
            self.said.insert(
                chair,
                format!("the file has no profile «{}»", model.profile),
            );
            return;
        };
        let level = "steady";
        let args = bridge_args(
            &Launch {
                room,
                gateway,
                chair,
                config: &file.path,
                deck: &deck,
                level,
                chair_ticket: admission.on_ticket(),
            },
            &model,
            &profile,
        );
        let ticket = admission.stdin();
        match crate::seatbin::Bridge::start(&args, self.password.as_deref(), ticket.as_deref()) {
            Ok(bridge) => {
                self.said.remove(&chair);
                self.bridges.insert(chair, (version, bridge));
            }
            Err(why) => {
                // Not started again for this plan: a bridge that is not
                // there would be asked for every frame.
                self.said.insert(chair, why);
                self.failed.insert(chair, version);
            }
        }
    }

    /// Asks each planned chair's server or CLI tool on this machine what it
    /// lists, once per address or CLI tool.
    fn ask_listings(&mut self) {
        // Every planned chair's profile, and the one the open sheet shows.
        let playing: Vec<&str> = self
            .seating
            .chairs()
            .map(|(_, planned)| planned.model.profile.as_str())
            .chain(
                self.draft
                    .as_ref()
                    .and_then(|draft| draft.model.as_ref())
                    .map(|model| model.profile.as_str()),
            )
            .collect();
        let urls: Vec<String> = playing
            .iter()
            .filter_map(|name| {
                let profile = self.profile(name)?;
                let base = env_base(profile);
                listing_url(endpoint(profile, base.as_deref()))
            })
            .filter(|url| !self.asked.contains(url))
            .collect();
        for url in urls {
            self.asked.insert(url.clone());
            let answers = Arc::clone(&self.answers);
            let request = ehttp::Request::get(&url);
            crate::transport::fetch(request, move |result| {
                let ids = result
                    .ok()
                    .filter(|r| r.ok)
                    .and_then(|r| r.text().map(str::to_string))
                    .and_then(|body| parse_listing(&body).ok())
                    .unwrap_or_default();
                answers
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push((url, ids));
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        if crate::settings::store_is_open() {
            let cli_tools: Vec<(String, CliTool, Option<String>)> = playing
                .iter()
                .filter_map(|name| {
                    let profile = self.profile(name)?;
                    let tool = endpoint(profile, None).tool?;
                    let key = format!("cli:{}", tool.name());
                    (!self.asked.contains(&key)).then(|| (key, tool, profile.command.clone()))
                })
                .collect();
            for (key, tool, cmd) in cli_tools {
                self.asked.insert(key.clone());
                let answers = Arc::clone(&self.answers);
                std::thread::spawn(move || {
                    let ids = crate::seatbin::discover_cli_models(tool, cmd.as_deref());
                    answers
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push((key, ids));
                });
            }
        }
    }

    fn land_listings(&mut self) {
        let landed =
            std::mem::take(&mut *self.answers.lock().unwrap_or_else(PoisonError::into_inner));
        for (url, ids) in landed {
            self.listed.insert(url, ids);
            self.revision += 1;
        }
    }
}

/// Compares the room this client hosts with its language-model chairs,
/// every frame the lobby is up. Through `bypass_change_detection`, so a
/// quiet frame rebuilds nothing; the room page is rebuilt only when a
/// bridge was started or stopped or a listing landed.
pub(crate) fn reconcile(mut state: bevy::prelude::ResMut<crate::lobby::LobbyState>) {
    use bevy::prelude::DetectChangesMut as _;
    if !available() {
        return;
    }
    let lobby_state = state.bypass_change_detection();
    let before = lobby_state.llm.revision;
    // The room waited in, or the game it became (`Lobby::table`): the seat
    // is handed over the moment the table starts, frames before the duel
    // opens, and a room that vanished then stopped every bridge just as its
    // game began.
    let hosted = lobby_state
        .lobby
        .table()
        .filter(|_| !lobby_state.lobby.offline())
        .and_then(|handover| {
            lobby_state
                .lobby
                .games()
                .iter()
                .find(|g| g.id == handover.game_id && g.yours)
        })
        .map(|game| {
            let phase = if game.state == "waiting" {
                Phase::Waiting
            } else {
                Phase::Playing
            };
            let open: Vec<u32> = game
                .seats
                .iter()
                .filter(|s| !s.taken && s.kind == baylee_client_core::lobby::SeatKind::Human)
                .map(|s| s.seat)
                .collect();
            (game.id.clone(), phase, open)
        });
    let gateway = lobby_state.gateway.clone();
    let session = lobby_state.lobby.token().map(str::to_string);
    let host_is_guest = lobby_state.lobby.guest();
    let guests = lobby_state.lobby.guests_enabled();
    let room = hosted.as_ref().map(|(id, phase, open)| Room {
        id,
        gateway: &gateway,
        phase: *phase,
        open: open.clone(),
        session: session.as_deref(),
        host_is_guest,
        guests,
    });
    lobby_state.llm.reconcile(room);
    if lobby_state.llm.revision != before {
        state.set_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A desktop always offers the chair: live with its bridge, off (with
    /// its reason) without; a build with no store never.
    #[test]
    fn a_desktop_offers_the_chair_whether_or_not_its_bridge_is_there() {
        assert_eq!(Offer::of(true, true), Offer::Ready);
        assert_eq!(Offer::of(true, false), Offer::Missing);
        assert_eq!(Offer::of(false, true), Offer::Absent);
        assert_eq!(Offer::of(false, false), Offer::Absent);
    }

    /// A chair planned to play the file's one profile.
    fn planned() -> TableSeats {
        let settings: SeatSettings = serde_json::from_str(
            r#"{"profiles": {"sonnet": {"provider": "anthropic",
                                        "model": "claude-sonnet-5-5"}}}"#,
        )
        .unwrap();
        let mut seats = TableSeats {
            file: Some(File {
                path: String::new(),
                settings: Ok(Some(settings)),
            }),
            ..TableSeats::default()
        };
        let profile = seats.profile("sonnet").cloned().unwrap();
        seats
            .seating
            .plan(1, ChairModel::of("sonnet", &profile), None);
        seats
    }

    /// Everything the in-game panel offers chair 1, lit or not.
    fn lit(seats: &TableSeats) -> Vec<LlmPress> {
        let efforts = seats.current(1).map_or(0, |m| m.efforts.len());
        [
            LlmPress::House,
            LlmPress::Profile(0),
            LlmPress::Effort(None),
        ]
        .into_iter()
        .chain((0..seats.models(1).len()).map(LlmPress::Model))
        .chain((0..efforts).map(|at| LlmPress::Effort(Some(at))))
        .filter(|press| seats.lit(1, *press))
        .collect()
    }

    /// While the house plays a language model's chair, the panel lights the
    /// house alone: no profile, model or effort says a model still plays.
    #[test]
    fn a_chair_the_house_took_over_lights_no_model() {
        let mut seats = planned();
        let at = seats
            .models(1)
            .iter()
            .position(|m| m.id == "claude-sonnet-5-5")
            .unwrap();
        let playing = lit(&seats);
        assert_eq!(
            playing,
            [
                LlmPress::Profile(0),
                LlmPress::Effort(None),
                LlmPress::Model(at)
            ]
        );
        seats.house_now.insert(1);
        assert_eq!(lit(&seats), [LlmPress::House]);
        seats.house_now.remove(&1);
        assert_eq!(lit(&seats), playing);
    }
}
