//! The front door, lobby and settings share only public presentation data.
//! The installed client's program keeps the sealed records and system replies.
use super::{Field, LobbyState, Press, Screen, SharedPress};
use crate::shellkit::{
    controls::{self, Kit, Live, Weight},
    px_fixed, tokens,
};
use baylee_account::device::{DeviceInfo, DevicePlatform};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // Independent controls on the form, lobby and account page.
pub(crate) struct View {
    pub(crate) scope: Arc<AtomicBool>,
    pub(crate) method: Option<Phrase>,
    pub(crate) names: Vec<String>,
    pub(crate) focus: bool,
    pub(crate) devices: Vec<DeviceInfo>,
    pub(crate) here: Option<[u8; 16]>,
    pub(crate) offer: bool,
    pub(crate) waiting: bool,
    pub(crate) notice: Option<Phrase>,
    pub(crate) intent: Option<Act>,
    pub(crate) proof_open: bool,
    pub(crate) renew: bool,
    pub(crate) at_table: bool,
    pub(crate) unproven: bool,
}

impl Drop for View {
    fn drop(&mut self) {
        self.scope.store(true, Ordering::Release);
    }
}

impl LobbyState {
    pub(crate) fn quick(&self) -> Option<&View> {
        self.central.as_ref().map(|state| &state.quick)
    }
}

pub(crate) fn platform_name(platform: DevicePlatform, lang: Lang) -> &'static str {
    match platform {
        DevicePlatform::Android => "Android",
        DevicePlatform::Macos => "Mac",
        DevicePlatform::Windows => "Windows",
        DevicePlatform::Other => Phrase::QuickHere.text(lang),
    }
}

fn name(row: &DeviceInfo, lang: Lang) -> &str {
    if row.label.is_empty()
        || [Phrase::QuickTouch, Phrase::QuickHello, Phrase::QuickFace]
            .iter()
            .any(|phrase| row.label == phrase.text(lang))
    {
        platform_name(row.platform, lang)
    } else {
        &row.label
    }
}

impl View {
    pub(crate) fn device_label(&self, row: &DeviceInfo, lang: Lang) -> String {
        let label = name(row, lang);
        let same = self
            .devices
            .iter()
            .filter(|other| name(other, lang) == label);
        if label == platform_name(row.platform, lang) || same.clone().nth(1).is_some() {
            let before = same
                .filter(|other| (other.added_at, other.id) < (row.added_at, row.id))
                .count();
            format!("{label} {}", before + 1)
        } else {
            label.to_owned()
        }
    }

    pub(crate) fn selected(&self, name: &str) -> bool {
        self.names.iter().any(|saved| saved == name)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Act {
    CheckAdministration,
    Login,
    Next,
    Enable,
    Later,
    Remove(Option<[u8; 16]>),
}

impl Act {
    pub(crate) const fn press(self) -> Press {
        Press::Shared(SharedPress::Quick(self))
    }
}

pub(super) fn press(state: &mut LobbyState, action: Act) {
    let Some(central) = &mut state.central else {
        return;
    };
    let view = &mut central.quick;
    if (view.method.is_none() && action != Act::CheckAdministration) || view.proof_open {
        return;
    }
    match action {
        Act::Next if !view.names.is_empty() => {
            let at = view
                .names
                .iter()
                .position(|name| name == state.lobby.field(Field::Username))
                .map_or(0, |i| (i + 1) % view.names.len());
            state.lobby.set_field(Field::Password, "");
            state.lobby.set_field(Field::Username, &view.names[at]);
            view.focus = true;
        }
        Act::Next => {}
        Act::Later => {
            view.offer = false;
            view.notice = None;
        }
        _ if !view.waiting && view.intent.is_none() => {
            view.intent = Some(action);
            view.notice = None;
            view.offer = false;
        }
        _ => {}
    }
}

pub(super) fn offer(commands: &mut Commands, root: Entity, state: &LobbyState, kit: Kit) {
    let Some(view) = state.quick() else { return };
    let Some(method) = view.method else { return };
    if !state.central_ready()
        || !matches!(state.lobby.screen(), Screen::SignIn { .. } | Screen::Table)
        || state.settings_open()
        || view.proof_open
        || view.renew
        || view.at_table
        || state.terms.up()
        || !(view.offer || view.notice.is_some())
    {
        return;
    }
    let lang = kit.language;
    let text = view.notice.map_or_else(
        || Phrase::QuickOffer.fill(lang, &[method.text(lang)]),
        |p| p.text(lang).into(),
    );
    let row = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: kit.m.px(60.0),
                max_width: percent(96),
                align_self: AlignSelf::Center,
                justify_self: JustifySelf::Center,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(12.0),
                padding: UiRect::axes(kit.m.px(14.0), kit.m.px(4.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(kit.look().plate.rest.with_alpha(0.98)),
            ZIndex(2),
        ))
        .id();
    let label = controls::label(commands, kit, &text, kit.m.small, kit.look().ink);
    commands.entity(row).add_child(label);
    if view.offer {
        let on = controls::button(
            commands,
            kit,
            Phrase::QuickEnable.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            Act::Enable.press(),
        );
        commands.entity(row).add_child(on);
    }
    let later = controls::button(
        commands,
        kit,
        if view.offer {
            Phrase::QuickLater
        } else {
            Phrase::ShellClose
        }
        .text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        Act::Later.press(),
    );
    commands.entity(row).add_child(later);
    commands.entity(root).add_child(row);
}
