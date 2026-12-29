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
    pub(crate) fn stage_gateways(&mut self, staged: &[Staged], open: &str) {
        let lobby = open == "header";
        // A client started for a test has its own address in the field.
        self.lobby.set_field(Field::Gateway, "");
        if !lobby {
            central::close(self);
            self.left_central = LeftCentral::No;
        }
        self.gateways.clear();
        self.probes.clear();
        self.picker = Picker::default();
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
                    version: "0.5.5".to_owned(),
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
    }
}
