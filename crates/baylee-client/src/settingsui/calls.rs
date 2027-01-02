//! The settings' Calls: what one talks, hears and films with, what is done to
//! the voice, the ring tone, and who may call at all. The devices' names and
//! the microphone's level come from the call itself (`social::call::state`);
//! what is chosen is this device's, and the last two rows are the account's.

use baylee_client_core::calls::Callers;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::settings_map::{Row, Section};
use bevy::prelude::*;

use super::View;
use super::rows::{Out, Volume};
use super::sections::{index, labels};
use crate::lobby::{LobbyState, Press, SettingsPress, SharedPress, menus::ShellMenu};
use crate::shellkit::controls::{self, Live, Weight};
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::tokens;
use crate::social::call::{
    self,
    state::{Devices, Kind, Press as Ask},
};

/// A press on this page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum CallsPress {
    /// Use a device: the system's own choice first, then those of the list.
    Pick(Kind, u8),
    /// Show the microphone's level, or stop.
    Listen,
    QuietNoise,
    Headphones,
    Ring,
    Callers(Callers),
    Relayed,
}

/// What the page holds besides the settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Page {
    /// The devices that are there, as they were drawn.
    devices: Devices,
    /// The microphone's level is shown.
    listening: bool,
    /// What a press asked for that the lobby cannot reach itself.
    asked: Option<CallsPress>,
}

/// Whether the page is on the glass.
pub(crate) fn shown(state: &LobbyState) -> bool {
    state.settings_open()
        && state.settings_section() == Section::Calls
        && state.settings_query().is_empty()
}

const fn press(what: CallsPress) -> Press {
    Press::Settings(SettingsPress::Call(what))
}

pub(crate) fn calls(out: &mut Out, view: &View) {
    let lang = out.lang;
    let settings = view.settings.map_or_default(|s| s.calls.clone());
    let page = &view.state.settings_view.calls;
    out.caption_rule(Phrase::SettingsCallDevices.text(lang));
    for (kind, row, id) in [
        (Kind::Microphone, Row::Microphone, "call-microphone"),
        (Kind::Speaker, Row::Speaker, "call-speaker"),
        (Kind::Camera, Row::Camera, "call-camera"),
    ] {
        let control = devices(out, view, kind, call::chosen(&settings, kind), id);
        out.row(row, control);
        if kind == Kind::Microphone {
            let control = test(out, page.listening);
            out.row(Row::MicTest, control);
        }
    }
    out.caption_rule(Phrase::SettingsCallVoice.text(lang));
    let control = out.toggle(
        "call-noise",
        settings.quiet_noise,
        press(CallsPress::QuietNoise),
    );
    out.row(Row::QuietNoise, control);
    let control = out.toggle(
        "call-headphones",
        settings.headphones,
        press(CallsPress::Headphones),
    );
    out.row(Row::Headphones, control);
    out.caption_rule(Phrase::SettingsCallRing.text(lang));
    let control = out.toggle("call-ring", settings.ring, press(CallsPress::Ring));
    out.row(Row::Ring, control);
    let control = out.slider("call-ring-volume", settings.ring_volume, Volume::Ring);
    out.row(Row::RingVolume, control);
    out.caption_rule(Phrase::SettingsAccountRule.text(lang));
    let all = [Callers::Friends, Callers::Nobody];
    let names = labels(lang, &[Phrase::CallersFriends, Phrase::CallersNobody]);
    let control = out.seg(
        "call-callers",
        &names,
        index(&all, &view.prefs.chat.callers),
        |i| press(CallsPress::Callers(all[i])),
    );
    out.row(Row::Callers, control);
    let control = out.toggle(
        "call-relayed",
        view.prefs.chat.calls_relayed,
        press(CallsPress::Relayed),
    );
    out.row(Row::CallsRelayed, control);
}

/// The devices of a kind as one control, its list hung from it while open.
fn devices(
    out: &mut Out,
    view: &View,
    kind: Kind,
    chosen: Option<&str>,
    id: &'static str,
) -> Entity {
    let lang = out.lang;
    let all = view.state.settings_view.calls.devices.of(kind);
    let menu = ShellMenu::CallDevice(kind);
    let open = view.state.menu == Some(menu);
    let face = controls::select(
        out.commands,
        out.kit,
        None,
        &call::name(all, chosen, lang),
        open,
        Live::Yes,
        (
            Press::Shared(SharedPress::OpenMenu(menu)),
            super::rows::stop(id),
        ),
    );
    out.beside(face);
    if open {
        let pick = |at: usize| press(CallsPress::Pick(kind, u8::try_from(at).unwrap_or(u8::MAX)));
        let lit = chosen.map_or(Some(0), |id| {
            all.iter()
                .position(|device| device.id == id)
                .map(|at| at + 1)
        });
        out.menu = Some(super::rows::Menu {
            under: face,
            items: std::iter::once(call::name(all, None, lang))
                .chain(all.iter().map(|device| device.name.clone()))
                .enumerate()
                .map(|(at, name)| (name, pick(at)))
                .collect(),
            lit: lit.map(pick),
        });
    }
    face
}

/// The bar that fills with the voice.
#[derive(Component)]
pub(crate) struct Meter;

/// The level of the microphone beside the button that opens it.
fn test(out: &mut Out, listening: bool) -> Entity {
    let m = out.kit.m;
    let bar = out
        .commands
        .spawn((
            Node {
                height: px_fixed(m.scaled(8.)),
                flex_grow: 1.,
                min_width: px_fixed(0.),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(tokens::INK.with_alpha(0.14)),
            Pickable::IGNORE,
            children![(
                Meter,
                Node {
                    width: percent(0.),
                    height: percent(100.),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(tokens::GAIN),
                Pickable::IGNORE,
            )],
        ))
        .id();
    let words = if listening {
        Phrase::MicTestStop
    } else {
        Phrase::MicTestStart
    };
    let button = out.button(
        "call-test",
        words.text(out.lang),
        Weight::Secondary,
        press(CallsPress::Listen),
    );
    let holder = out
        .commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: m.px(14.),
                flex_grow: 1.,
                min_width: px_fixed(0.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[bar, button])
        .id();
    out.beside(holder);
    holder
}

/// Carries out what a press on the page asked for, closes the microphone once
/// the page is left, and draws the page anew when a device comes or goes.
pub(crate) fn carry_out(
    state: Option<ResMut<LobbyState>>,
    devices: Option<Res<Devices>>,
    settings: Option<ResMut<crate::settings::ClientSettings>>,
    asked: Option<MessageWriter<Ask>>,
) {
    let (Some(mut state), Some(devices), Some(mut asked)) = (state, devices, asked) else {
        return;
    };
    let here = shown(&state);
    let page = &state.settings_view.calls;
    if !here {
        if page.listening {
            asked.write(Ask::Listen(false));
            state
                .bypass_change_detection()
                .settings_view
                .calls
                .listening = false;
        }
        return;
    }
    // The row that was pressed, in the list as it was drawn.
    let picked = match page.asked {
        Some(CallsPress::Pick(kind, at)) => match usize::from(at).checked_sub(1) {
            None => Some((kind, None)),
            Some(at) => {
                let device = page.devices.of(kind).get(at);
                device.map(|device| (kind, Some(device.id.clone())))
            }
        },
        _ => None,
    };
    let same = |kind| page.devices.of(kind) == devices.of(kind);
    if ![Kind::Microphone, Kind::Speaker, Kind::Camera]
        .into_iter()
        .all(same)
    {
        state.settings_view.calls.devices = Devices {
            level: None,
            wanted: false,
            ..devices.clone()
        };
    }
    if state.settings_view.calls.asked.is_none() {
        return;
    }
    if state.settings_view.calls.asked.take() == Some(CallsPress::Listen) {
        let on = !state.settings_view.calls.listening;
        state.settings_view.calls.listening = on;
        asked.write(Ask::Listen(on));
    }
    if let (Some((kind, id)), Some(mut settings)) = (picked, settings) {
        call::choose(&mut settings, kind, id);
    }
}

/// Fills the bar. It jumps up with the voice and sinks slowly, as a meter
/// does, and nothing is written while it stands.
pub(crate) fn level(
    devices: Option<Res<Devices>>,
    time: Res<Time<Real>>,
    mut meters: Query<&mut Node, With<Meter>>,
    mut at: Local<f32>,
) {
    let Ok(mut node) = meters.single_mut() else {
        return;
    };
    let now = devices.and_then(|d| d.level).unwrap_or(0.).clamp(0., 1.);
    *at = now.max(*at - time.delta_secs() * 1.6);
    let width = percent((*at * 200.).round() / 2.);
    if node.width != width {
        node.width = width;
    }
}

impl CallsPress {
    /// What the lobby does with it: a switch is written here, and the rest
    /// waits for [`carry_out`]. Says whether the page is to be drawn anew.
    pub(crate) fn handle(
        self,
        page: &mut Page,
        prefs: &mut crate::prefs::Prefs,
        settings: Option<&mut crate::settings::ClientSettings>,
    ) -> bool {
        match self {
            Self::Callers(who) => {
                if prefs.all().chat.callers != who {
                    prefs.edit().chat.callers = who;
                }
                return false;
            }
            Self::Relayed => {
                let mut edit = prefs.edit();
                edit.chat.calls_relayed = !edit.chat.calls_relayed;
                return false;
            }
            Self::Pick(..) | Self::Listen => {
                page.asked = Some(self);
                return true;
            }
            Self::QuietNoise | Self::Headphones | Self::Ring => {}
        }
        let Some(settings) = settings else {
            return false;
        };
        let switch = match self {
            Self::QuietNoise => &mut settings.calls.quiet_noise,
            Self::Headphones => &mut settings.calls.headphones,
            _ => &mut settings.calls.ring,
        };
        *switch = !*switch;
        settings.save();
        true
    }
}
