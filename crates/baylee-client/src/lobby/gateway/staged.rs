//! Gateways laid out by hand, for a look at every state a card has:
//! `/seed {"gateways":[{"name":"Mondhain","players":12,"ranked":true}]}`.
//! None of their addresses is asked anything.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use baylee_client_core::lobby::gateway_info::GatewayInfo;

/// One of them. Every field is optional.
#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(crate) struct Staged {
    /// `https://<number>.gateway.invalid` unless given; `official` is the
    /// official gateway's.
    url: Option<String>,
    name: String,
    players: u32,
    rooms: u32,
    games: u32,
    ranked: bool,
    /// How long its answer took.
    millis: Option<u32>,
    /// `asking`, `silent`, `old` (it stands behind this client) or `new`
    /// (this client stands behind it).
    says: String,
    /// The one used last.
    last: bool,
    /// The one the player put first.
    first: bool,
}

impl LobbyState {
    /// Shows these gateways and no others at the front door. `open` is what
    /// stands open over them: `menu` (of the first card) or `add`. `header`
    /// instead opens the header's menu in the lobby that is there, at the
    /// first of them.
    ///
    /// Nothing, and `false`, where somebody is signed in: their account would
    /// save the made-up list as its own, and their session would be sent to
    /// the made-up address. The lobby a fixture stands up is nobody's.
    pub(crate) fn stage_gateways(&mut self, staged: &[Staged], open: &str) -> bool {
        let fixture = crate::lobby::ranked::visual_fixture::fixture_session(self);
        // A fixture's token is empty, and stays when its account is gone.
        let session = self.lobby.token().is_some_and(|token| !token.is_empty());
        if session || self.central_ready() && !fixture {
            return false;
        }
        let lobby = open == "header";
        // A client started for a test has its own address in the field.
        self.lobby.set_field(Field::Gateway, "");
        if !lobby {
            central::close(self);
            self.left_central = LeftCentral::No;
        }
        self.gateways.clear();
        self.probes.clear();
        self.picker = Picker {
            staged: true,
            ..Picker::default()
        };
        self.uses = baylee_client_core::lobby::gateway_use::GatewayUses::default();
        for (at, one) in staged.iter().enumerate() {
            let url = match one.url.as_deref() {
                Some("official") => gateway_list::PINNED.to_owned(),
                Some(url) => url.to_owned(),
                None => format!("https://{at}.gateway.invalid"),
            };
            let (protocol, view) = (baylee_protocol::PROTOCOL_VERSION, baylee_view::VIEW_VERSION);
            let known = |protocol_version, view_version| {
                Probe::Known(GatewayInfo {
                    name: Some(one.name.clone()).filter(|name| !name.is_empty()),
                    version: "0.6.0".to_owned(),
                    protocol_version,
                    view_version,
                    players_online: Some(one.players),
                    games_running: Some(one.games),
                    rooms_waiting: Some(one.rooms),
                    ranked: one.ranked,
                    ..Default::default()
                })
            };
            let probe = match one.says.as_str() {
                "asking" => Probe::Asking,
                "silent" => Probe::Silent,
                "ancient" => Probe::Older,
                "old" => known(protocol, view.saturating_sub(1)),
                "new" => known(protocol, view + 1),
                _ => known(protocol, view),
            };
            if let Some(millis) = one.millis {
                self.picker.millis.insert(url.clone(), millis);
            }
            if one.last {
                self.uses.record(&url);
            }
            if one.first {
                self.picker.default = Some(url.clone());
            }
            self.probes.insert(url.clone(), probe);
            self.gateways.push(url);
        }
        self.open_the_list();
        self.menu = None;
        match open {
            "menu" => {
                self.menu = self
                    .gateway_cards()
                    .first()
                    .map(|&at| menus::ShellMenu::Gateway(at));
            }
            "add" => self.add_a_gateway(true),
            "header" => {
                if let Some(first) = self.gateways.first() {
                    self.gateway.clone_from(first);
                }
                self.header_menu = Some(header::HeaderMenu::Gateway);
            }
            _ => {}
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: &str = "https://own.example";

    fn staged() -> Vec<Staged> {
        vec![Staged {
            name: "Mondhain".to_owned(),
            ..Default::default()
        }]
    }

    fn with_own() -> LobbyState {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        state.gateways = vec![OWN.to_owned()];
        state
    }

    /// An account's list is the account's: nothing is laid out over it, at the
    /// door or in the header, for the account would save it.
    #[test]
    fn nothing_is_laid_out_over_somebody_s_session() {
        for open in ["header", "", "menu"] {
            let mut state = with_own();
            central::enable(&mut state);
            central::restored_for_test(&mut state, vec![OWN.to_owned()]);
            state.gateway = OWN.to_owned();
            assert!(state.central_ready());
            assert!(!state.stage_gateways(&staged(), open), "{open:?}");
            assert_eq!((state.gateways.len(), state.gateway.as_str()), (1, OWN));
            assert_eq!(state.gateways[0], OWN);
            assert!(state.central_ready() && state.menu.is_none());
        }
        // Nor over a session at a gateway without an account behind it. A
        // fixture's has no token, and is laid out over again and again.
        for (token, laid) in [("tok", false), ("", true)] {
            let mut state = with_own();
            let _ = state.lobby.apply(LobbyEvent::LoggedIn {
                token: token.to_owned(),
                username: None,
            });
            assert_eq!(state.stage_gateways(&staged(), ""), laid, "{token:?}");
        }
    }

    /// Nobody signed in: they are shown, and this device's own list stays what
    /// the settings file has.
    #[test]
    fn what_is_laid_out_is_not_written_down() {
        let mut state = with_own();
        let mut settings = crate::settings::ClientSettings {
            gateways: vec![OWN.to_owned()],
            ..Default::default()
        };
        assert!(state.stage_gateways(&staged(), ""));
        assert_eq!(state.gateways, ["https://0.gateway.invalid"]);
        crate::lobby::systems::keep_gateways(&state, &mut settings);
        assert_eq!(settings.gateways, [OWN]);
    }
}
