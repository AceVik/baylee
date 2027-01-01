//! What the lobby keeps about the gateways: which one is chosen, in which
//! order they stand, and what each address said.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use baylee_client_core::deployment;

/// What the choice of the gateway keeps beside the addresses themselves.
#[derive(Default, Debug)]
pub(crate) struct Picker {
    /// The order the cards stand in, by address. Kept and not worked out anew
    /// at every answer: a card that moved under the pointer would be a card
    /// chosen by mistake ([`settle`]).
    pub(super) order: Vec<String>,
    /// How long each address's last answer took, in milliseconds.
    pub(crate) millis: std::collections::HashMap<String, u32>,
    /// The gateway the player put first, by address.
    pub(crate) default: Option<String>,
    /// The panel with the address field is open.
    pub(crate) adding: bool,
    /// A gateway saved just now, which the keyboard then stands on.
    pub(in crate::lobby) fresh: Option<String>,
    /// The gateways are laid out for a look ([`super::staged`]) and are not
    /// written down as this device's.
    #[cfg(feature = "dev-control")]
    pub(in crate::lobby) staged: bool,
}

impl Picker {
    /// Files how long an answer took. Whether that changes a card: the bars,
    /// not the number behind them.
    pub(in crate::lobby) fn timed(&mut self, url: &str, millis: Option<u32>) -> bool {
        use baylee_client_core::lobby::gateway_info::strength;
        let Some(millis) = millis else {
            return false;
        };
        let before = self.millis.insert(url.to_owned(), millis);
        before.map(strength) != Some(strength(millis))
    }
}

/// How long the list waits for those that have not answered before it puts
/// the others in their order.
const PATIENCE: f32 = 0.9;

/// Puts the cards in their order again: at once when a gateway came or went,
/// and otherwise when everybody has answered or [`PATIENCE`] has run out, but
/// never under a pointer or the keyboard's ring.
pub(super) fn settle(
    mut state: ResMut<LobbyState>,
    time: Res<Time>,
    cards: Query<&bevy::picking::hover::PickingInteraction, With<motion::OfGateway>>,
    ring: Option<Res<bevy::input_focus::InputFocusVisible>>,
    focus: Option<Res<bevy::input_focus::InputFocus>>,
    on: Query<(), With<motion::OfGateway>>,
    mut waited: Local<Option<f32>>,
) {
    if !state.is_changed() && waited.is_none() {
        return;
    }
    let wanted = state.arranged();
    if wanted == state.picker.order {
        *waited = None;
        return;
    }
    let waiting = waited.get_or_insert(0.0);
    *waiting += time.delta_secs();
    let same = wanted.len() == state.picker.order.len()
        && wanted.iter().all(|url| state.picker.order.contains(url));
    let asking = state
        .displayed_gateways()
        .iter()
        .any(|url| matches!(state.probes.get(url), None | Some(Probe::Asking)));
    let held = cards
        .iter()
        .any(|at| *at != bevy::picking::hover::PickingInteraction::None)
        || ring.is_some_and(|ring| ring.0)
            && focus
                .and_then(|focus| focus.get())
                .is_some_and(|at| on.contains(at))
        || state.menu.is_some();
    if same && (held || asking && *waiting < PATIENCE) {
        return;
    }
    *waited = None;
    state.picker.order = wanted;
}

impl LobbyState {
    pub(in crate::lobby) fn select_gateway(&mut self, index: usize) -> bool {
        if self.central_pending() {
            return false;
        }
        let Some(url) = self.displayed_gateways().get(index).cloned() else {
            return false;
        };
        self.gateway_epoch = self.gateway_epoch.wrapping_add(1);
        let lang = self.lobby.lang();
        // A fresh lobby, because nothing another gateway said is true of this
        // one. The username typed or remembered is the player's and not the
        // gateway's, so it comes along: without it the one launch-to-launch
        // convenience the sign-in form has was gone the moment a gateway was
        // chosen, which is now always before the form is seen.
        let username = self.lobby.field(Field::Username).to_string();
        let gateway_field = self.lobby.field(Field::Gateway).to_string();
        let settings_open = self.lobby.settings_open();
        let central_me = self
            .central_ready()
            .then(|| self.lobby.me().filter(|me| !me.guest).cloned())
            .flatten();
        let central_decks = self.central_ready().then(|| self.lobby.decks().to_vec());
        let central_house = self
            .central_ready()
            .then(|| self.lobby.library().house.clone());
        self.lobby = Lobby::new();
        self.lobby.set_lang(lang);
        self.lobby.set_settings_open(settings_open);
        self.lobby.set_field(Field::Username, &username);
        self.lobby.set_field(Field::Gateway, &gateway_field);
        if let Some(me) = central_me {
            self.lobby.set_me(me);
        }
        if let Some(decks) = central_decks
            && !decks.is_empty()
        {
            let _ = self.lobby.apply(LobbyEvent::Decks(decks));
        }
        if let Some(house) = central_house
            && !house.is_empty()
        {
            let _ = self.lobby.apply(LobbyEvent::Library(
                baylee_client_core::lobby::library::Reply::House(house),
            ));
        }
        self.art_cache = false;
        self.gateway = url;
        self.gateway_selected = true;
        if self.central_ready() {
            self.hub = Hub::Gateways;
        }
        self.left_central = LeftCentral::No;
        self.front_menu = false;
        self.picker.adding = false;
        self.lobby
            .keep_guest(self.guests.get(&self.gateway).cloned());
        self.lobby.set_gateway_ready(true);
        self.lobby.set_registration(Registration::Off);
        true
    }

    /// What the chosen gateway's `GET /auth/config` said about who it lets
    /// in. One that takes Baylee Central sign-ins turns the account form into
    /// Central's (`central::bound`) where the account can be held; every other
    /// gateway keeps its own, with the sign-up and guest doors it offers, and so
    /// does one that served this page: its player signs in there (`websign`).
    pub(in crate::lobby) fn auth_config(
        &mut self,
        registration: Registration,
        art_cache: bool,
        guests: bool,
        central: bool,
    ) {
        if self.central_pending() && !self.central_bound() {
            return;
        }
        self.lobby.set_registration(registration);
        self.lobby.set_guests_enabled(guests);
        self.art_cache = art_cache;
        if central && super::central::here() {
            super::central::bound(self);
        }
        if let Some(account) = &mut self.central {
            account.no_central_here = !central;
        }
    }

    /// Back from the create-account or guest face (`‹ Back`, Esc); `false`
    /// when none is up. Signed in at Central the guest's face came off the
    /// account's list, so that is what it goes back to.
    pub(in crate::lobby) fn back_a_face(&mut self) -> bool {
        let back = self.lobby.back_to_sign_in();
        if back && self.central_ready() {
            super::central::back_to_list(self);
        }
        back
    }

    /// Back from the account form to the gateway form.
    ///
    /// The epoch moves as it does on a new choice, so nothing the gateway
    /// left behind still answers into the form. Choosing the same gateway
    /// again is one tap, and the address typed into the form survives it.
    /// From Central's sign-in, which a gateway asked for, it is the way back
    /// to the device's own gateways (`central::leave`).
    pub(in crate::lobby) fn leave_gateway(&mut self) {
        // A served page reaches its own gateway and no other
        // (`docs/client/browser.md` §"Serving it at /play/"): there is no
        // list to go back to.
        #[cfg(target_arch = "wasm32")]
        if self.web.page {
            return;
        }
        if self.central_pending() {
            super::central::leave(self);
            return;
        }
        self.gateway_epoch = self.gateway_epoch.wrapping_add(1);
        self.gateway_selected = false;
        self.left_central = LeftCentral::No;
        self.front_menu = false;
        self.lobby.set_gateway_ready(false);
        // The list is off screen until now, so this is when a sign-in made
        // since it was last drawn may move a gateway up.
        self.open_the_list();
    }

    /// The list comes back on screen: in its order, and with its panel shut.
    pub(in crate::lobby) fn open_the_list(&mut self) {
        self.picker.order = self.arranged();
        self.picker.adding = false;
        self.lobby.set_field(Field::GatewaySearch, "");
    }

    /// The order the cards should stand in, by address
    /// ([`gateway_list::arrange`]).
    fn arranged(&self) -> Vec<String> {
        let gateways = self.displayed_gateways();
        let entries: Vec<gateway_list::Entry<'_>> = gateways
            .iter()
            .map(|url| gateway_list::Entry {
                url,
                probe: self.probes.get(url),
                millis: self.picker.millis.get(url).copied(),
            })
            .collect();
        gateway_list::arrange(
            &entries,
            self.picker.default.as_deref(),
            self.uses.latest(gateways).map(String::as_str),
            (baylee_protocol::PROTOCOL_VERSION, baylee_view::VIEW_VERSION),
        )
        .into_iter()
        .map(|at| gateways[at].clone())
        .collect()
    }

    /// The cards on show, as places in [`Self::displayed_gateways`], in the
    /// order they stand in. One saved since the order was settled comes last.
    #[must_use]
    pub(crate) fn gateway_cards(&self) -> Vec<usize> {
        let gateways = self.displayed_gateways();
        let mut cards: Vec<usize> = self
            .picker
            .order
            .iter()
            .filter_map(|url| gateways.iter().position(|saved| saved == url))
            .collect();
        for at in 0..gateways.len() {
            if !cards.contains(&at) {
                cards.push(at);
            }
        }
        if self.gateways_searched() {
            let query = self.lobby.field(Field::GatewaySearch);
            cards.retain(|at| {
                let url = &gateways[*at];
                gateway_list::matches_query(url, self.probes.get(url), query)
            });
        }
        cards
    }

    /// Whether there are enough gateways for a search.
    pub(in crate::lobby) fn gateways_searched(&self) -> bool {
        self.displayed_gateways().len() >= gateway_list::SEARCH_FROM
    }

    /// Whether the field for an address is on show: where nothing is saved
    /// yet, or when it was asked for.
    pub(in crate::lobby) fn asks_for_an_address(&self) -> bool {
        self.picker.adding || self.displayed_gateways().is_empty()
    }

    /// Opens or shuts the panel with the address field, and puts the caret
    /// into it or takes it out.
    pub(in crate::lobby) fn add_a_gateway(&mut self, open: bool) {
        self.picker.adding = open;
        self.lobby.clear_status();
        if open {
            self.lobby.focus_on(Field::Gateway);
        } else {
            self.lobby.park_caret();
        }
    }

    /// Puts a gateway first in the list, or takes the one that is out of
    /// there again.
    pub(in crate::lobby) fn make_default(&mut self, url: Option<String>) {
        self.picker.default = url;
        self.picker.order = self.arranged();
    }

    /// Removes a saved gateway, with what this device knew about it.
    /// The pinned gateway stays (`gateway_list::forget` refuses it).
    pub(in crate::lobby) fn forget_gateway(&mut self, url: &str) {
        if !gateway_list::forget(&mut self.gateways, url) {
            return;
        }
        self.probes.remove(url);
        self.uses.forget(url);
        self.picker.millis.remove(url);
        if self.picker.default.as_deref() == Some(url) {
            self.picker.default = None;
        }
    }

    /// Starts asking the typed address about itself, if it is an address.
    ///
    /// Answers the address to ask. Nothing is saved yet: that waits for
    /// [`Self::gateway_answered`], so an address nobody answers at is caught
    /// while the player is still looking at what they typed. Nothing while
    /// an answer is still owed: the Save button is disabled then, and Enter
    /// in the address field comes through here too. Nor for an empty field,
    /// whose button is grey: there is nothing wrong with not having typed.
    pub(in crate::lobby) fn check_gateway(&mut self) -> Option<String> {
        if self.adding.is_some() || self.lobby.field(Field::Gateway).trim().is_empty() {
            return None;
        }
        let Some(url) = normalize(self.lobby.field(Field::Gateway)) else {
            let why = if deployment::is_foreign(self.lobby.field(Field::Gateway)) {
                Phrase::GatewayOtherDeployment
            } else {
                Phrase::GatewayUrlInvalid
            };
            self.lobby.tell_refusal(why, &[]);
            self.lobby.focus_on(Field::Gateway);
            return None;
        };
        self.ask_gateway(url)
    }

    /// Starts asking an address about itself, typed or proposed by a link
    /// the player said yes to (`links`): the same question, the same
    /// answer, saved by [`Self::gateway_answered`] only when a gateway
    /// answered. Nothing while another answer is owed.
    pub(in crate::lobby) fn ask_gateway(&mut self, url: String) -> Option<String> {
        if self.adding.is_some() {
            return None;
        }
        self.lobby.tell(Phrase::GatewayChecking, &[&url]);
        self.probes.insert(url.clone(), Probe::Asking);
        self.adding = Some(url.clone());
        Some(url)
    }

    /// Takes over what the gateway in use says it opens; an open page gives
    /// up what is not among it.
    pub(in crate::lobby) fn follow_hosts(&mut self) {
        let hosts = match self.probes.get(&self.gateway) {
            Some(Probe::Known(info)) => info.hosts.clone(),
            Some(Probe::Older) => baylee_client_core::lobby::gateway_info::Hosts::default(),
            // It said before what it opens, or it has not been asked.
            _ => return,
        };
        if self.lobby.set_hosts(hosts)
            && let Some((draft, _)) = self.play.sheet.as_mut()
        {
            draft.only(&self.lobby.hosts());
        }
    }

    /// The harness's word for what the gateway in use said it opens: an opened
    /// page asks for that again.
    #[cfg(feature = "dev-control")]
    pub(crate) fn say_it_hosts(&mut self, hosts: &baylee_client_core::lobby::gateway_info::Hosts) {
        if let Some(Probe::Known(info)) = self.probes.get_mut(&self.gateway) {
            info.hosts.clone_from(hosts);
        }
    }

    /// Files what an address said. Answers whether that saved a new address,
    /// which is when the settings file has to be written.
    pub(in crate::lobby) fn gateway_answered(&mut self, url: String, probe: Probe) -> bool {
        let found = probe.is_gateway();
        self.probes.insert(url.clone(), probe);
        if self.adding.as_ref() != Some(&url) {
            return false;
        }
        self.adding = None;
        if !found {
            // The field keeps what was typed: the likeliest fix is one
            // character, and it is easier made than retyped.
            self.lobby.tell_refusal(Phrase::GatewayNotFound, &[&url]);
            return false;
        }
        self.lobby.tell(Phrase::GatewaySaved, &[&url]);
        // Emptied when it held this address; a link's gateway leaves what
        // the player was typing alone.
        if normalize(self.lobby.field(Field::Gateway)).as_ref() == Some(&url) {
            self.lobby.set_field(Field::Gateway, "");
        }
        self.picker.adding = false;
        // A search that does not find it would hide what was just saved.
        self.lobby.set_field(Field::GatewaySearch, "");
        self.picker.fresh = Some(url.clone());
        let list = self.list_of_the_player();
        if list.contains(&url) {
            return false;
        }
        list.push(url);
        true
    }

    /// The list a gateway joins: the one on screen, or this device's while
    /// Central's sign-in stands open behind offline play and keeps it aside.
    fn list_of_the_player(&mut self) -> &mut Vec<String> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(central) = self.central.as_mut().filter(|c| c.handle.is_none()) {
            return &mut central.local_gateways;
        }
        &mut self.gateways
    }

    /// The saved addresses nobody has asked yet, marked as being asked.
    pub(in crate::lobby) fn unasked_gateways(&mut self) -> Vec<String> {
        if self.central_pending() {
            return Vec::new();
        }
        let unasked: Vec<String> = self
            .gateways
            .iter()
            .filter(|url| !self.probes.contains_key(*url))
            .cloned()
            .collect();
        for url in &unasked {
            self.probes.insert(url.clone(), Probe::Asking);
        }
        unasked
    }
}
