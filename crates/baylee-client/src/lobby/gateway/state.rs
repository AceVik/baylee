//! What the lobby keeps about the gateways: which one is chosen, which are
//! shown, and what each address said.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;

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
        self.gateway_cursor = None;
        self.front_menu = false;
        self.lobby
            .keep_guest(self.guests.get(&self.gateway).cloned());
        self.lobby.set_gateway_ready(true);
        self.lobby.set_registration(Registration::Off);
        true
    }

    /// What the chosen gateway's `GET /auth/config` said about who it lets
    /// in. One that takes Baylee Central sign-ins turns a native client's
    /// account form into Central's (`central::bound`); every other gateway
    /// keeps its own, with the sign-up and guest doors it offers.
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
        if central {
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
        // (`docs/client.md` §"Serving it at /play/"): there is no list to go
        // back to.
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
        self.order_gateways();
    }

    /// Orders the saved gateways by use (see
    /// [`baylee_client_core::lobby::gateway_use::GatewayUses::order`]). Only
    /// while the list is not on screen: the rows are pressed by index.
    fn order_gateways(&mut self) {
        self.uses.order(&mut self.gateways);
        self.gateway_cursor = None;
    }

    /// Removes a saved gateway, with what this device knew about it.
    /// The pinned gateway stays (`gateway_list::forget` refuses it).
    pub(in crate::lobby) fn forget_gateway(&mut self, url: &str) {
        if !gateway_list::forget(&mut self.gateways, url) {
            return;
        }
        self.probes.remove(url);
        self.uses.forget(url);
        self.gateway_cursor = None;
    }

    /// The indices in [`Self::displayed_gateways`] currently visible on screen,
    /// in the grouped and sorted order the list draws them.
    #[must_use]
    pub(crate) fn visible_gateway_indices(&self) -> Vec<usize> {
        let gateways = self.displayed_gateways();
        let query = self.lobby.field(Field::GatewaySearch);
        let mut visible = Vec::new();
        for group in gateway_list::GatewayGroup::ALL {
            if !self.gateway_filter.matches(group) {
                continue;
            }
            if self.gateway_filter == gateway_list::GatewayFilter::All
                && self.gateway_collapsed[group.index()]
            {
                continue;
            }
            let mut indices: Vec<usize> = gateways
                .iter()
                .enumerate()
                .filter(|(_, url)| {
                    let probe = self.probes.get(*url);
                    group_of(probe) == group && gateway_list::matches_query(url, probe, query)
                })
                .map(|(index, _)| index)
                .collect();
            gateway_list::sort_indices(
                &mut indices,
                gateways,
                |u| self.probes.get(u),
                self.gateway_sort,
            );
            visible.extend(indices);
        }
        visible
    }

    /// Moves the arrow keys' row one down, or up, across the currently
    /// visible (unfolded and matching) gateways. From none, down lands on
    /// the first visible row and up on the last; at either end it stays.
    pub(in crate::lobby) fn move_gateway_cursor(&mut self, down: bool) {
        let visible = self.visible_gateway_indices();
        let Some(last) = visible.len().checked_sub(1) else {
            self.gateway_cursor = None;
            return;
        };
        let pos = self
            .gateway_cursor
            .and_then(|cursor| visible.iter().position(|&idx| idx == cursor));
        let next = match (pos, down) {
            (None, true) => 0,
            (None, false) => last,
            (Some(at), true) => (at + 1).min(last),
            (Some(at), false) => at.saturating_sub(1),
        };
        self.gateway_cursor = Some(visible[next]);
    }

    /// Starts asking the typed address about itself, if it is an address.
    ///
    /// Answers the address to ask. Nothing is saved yet: that waits for
    /// [`Self::gateway_answered`], so an address nobody answers at is caught
    /// while the player is still looking at what they typed. Nothing while
    /// an answer is still owed: the Save button is disabled then, and Enter
    /// in the address field comes through here too.
    pub(in crate::lobby) fn check_gateway(&mut self) -> Option<String> {
        if self.adding.is_some() {
            return None;
        }
        let Some(url) = normalize(self.lobby.field(Field::Gateway)) else {
            self.lobby.tell_refusal(Phrase::GatewayUrlInvalid, &[]);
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
        if self.gateways.contains(&url) {
            return false;
        }
        self.gateways.push(url);
        true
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
