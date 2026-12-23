//! The update card: in the lobby's corner, the restart offer at a table,
//! and the table menu's line (`docs/client.md` §"Updating").
//!
//! One card on the shell's kit for every state the updater can be in. It
//! names the version in its title, beside a mark in the accent, and says
//! the rest under it:
//!
//! - **downloading**: a slim bar, the share beside "Downloading…", and
//!   "45 of 150 MB · 3.2 MB/s · about 30 s left" under it;
//! - **verifying**, **unpacking**: the full bar, "Verifying…" over "150 MB
//!   downloaded", then "Unpacking…" over "Signature verified";
//! - **ready**: "Restart to update" (the screen's one primary), "Later"
//!   (it installs when the client quits) and the release notes;
//! - **failed**: why, that the next check tries again, and "Try again";
//! - **only a link** (installing off, a development build, a folder this
//!   user cannot write): why, the move where one helps, the release notes.
//!
//! Every card but the ready one has a close mark, which hides it for the
//! session ("Later" does that for the ready one); news brings it back
//! ([`UpdateNotice::show`]). Nothing here makes a sound, takes the keyboard
//! or covers the screen, and at a table only the ready card stands, at the
//! top, never in the middle of the player's own question ([`RestartOffer`]);
//! the menu's line says the rest there.
//!
//! The card is rebuilt only when what it says changes: its state, the
//! place, the language, the text step. A download's readings write the
//! bar's width and its two numbers in place ([`show_progress`]), four times
//! a second at most, so a download relays nothing else out.

mod draw;
mod look;
pub(super) mod transfer;

use super::{
    Asked, Fetch, Folds, Offered, Progress, Retrying, Shown, UpdateButton, UpdateNotice,
    UpdatePlace, words,
};
use crate::hud::{UiFonts, palette, tf};
use crate::settings::ClientSettings;
use crate::shellkit::controls::Kit;
use crate::shellkit::{InputClass, Platform, ShellMetrics, TextSize, Viewport, px_fixed, tokens};
use crate::ui_button::UiButton;
use crate::{DuelPhase, lobby};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::notices::Kind;
use baylee_client_core::resume::RestartOffer;
use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use bevy::ui::{percent, px};
use draw::spawn_card;
use look::Card;

/// The card's root.
#[derive(Component)]
pub struct UpdateToast;

/// Where the card stands: at a table (`true`, top centre, clear of the
/// hand), else in the lobby's bottom-right corner; the lobby's toast lane
/// stands on top of it there (`lobby::header::LaneRest`).
#[derive(Component)]
pub(super) struct ToastPlacement(pub(super) bool);

/// The card's width and padding at the text step it was drawn at: a small
/// window may only make it narrower ([`fit_toasts`]).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct CardSize {
    width: f32,
    pad: f32,
}

/// The text and actions scroll independently when a small window needs it.
#[derive(Component)]
pub(super) struct ToastScroll;

/// Scroll a just-opened section into view once. Progress and subsequent
/// resizes must not chase the reader up and down the release notes.
#[derive(Component)]
pub(super) struct RevealSection;

/// The card's row of actions, which stays in view while the text scrolls.
#[derive(Component)]
pub(super) struct ToastActions;

/// The bar's fill, as wide as the share that has arrived.
#[derive(Component)]
pub(super) struct ProgressFill;

/// The share that has arrived, beside the stage ("45%").
#[derive(Component)]
pub(super) struct ProgressPercent;

/// The line under the bar ("45 of 150 MB · 3.2 MB/s · about 30 s left").
#[derive(Component)]
pub(super) struct ProgressLine;

/// The statistics or retry line beside the speed graph.
#[derive(Component)]
pub(super) struct ProgressStats;

/// One bar of the speed graph, by its slot (0..`Speeds::LEN`, oldest first).
#[derive(Component, Clone, Copy)]
pub(super) struct SparkBar(pub(super) usize);

/// The table menu's line, which follows a download's share.
#[derive(Component)]
pub(super) struct MenuLine;

/// The air between the card and the window's edges.
pub(super) const TOAST_GAP: f32 = 16.0;
/// The card's hairline border.
pub(super) const TOAST_BORDER: f32 = 1.0;
/// The gap between the card's rows, and between the lines of its text.
pub(super) const ROW_GAP: f32 = 6.0;
/// Over a table the card stands above the HUD's own layers, as it always
/// did; in the lobby it takes the kit's toast band.
const TABLE_Z: i32 = 40;

/// What the card was last drawn from. Not the window's size: a resize
/// fits the drawn card ([`fit_toasts`]) and rebuilds nothing.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Drawn {
    shown: Option<Shown>,
    place: UpdatePlace,
    /// A failed card's retry, while one is under way or after it failed.
    retrying: Option<Asked>,
    /// What was offered (notes, target, archive size): rebuilding once
    /// notes arrive shows "What's new".
    offered: Option<Offered>,
    current: String,
    folds: Folds,
    copied: bool,
    lang: Lang,
    at_table: bool,
    /// The text step, the input and the big-screen step it was drawn at.
    size: (TextSize, InputClass, i32),
}

/// The kit's metrics for the card: the window in the UI's units, the
/// device's text step and input, and over a table the HUD's own scale taken
/// out (`ShellMetrics::under`), so the card is the same size in both places.
pub(crate) fn metrics(
    window: Option<&Window>,
    ui: Option<&UiScale>,
    settings: Option<&ClientSettings>,
    input: Option<&InputClass>,
) -> ShellMetrics {
    let (width, height) = window.map_or((1280.0, 800.0), |w| (w.width(), w.height()));
    ShellMetrics::under(
        Viewport {
            width,
            height,
            platform: Platform::current(),
            input: input.copied().unwrap_or_default(),
        },
        settings.map_or_else(TextSize::default, |s| s.text_size),
        ui.map_or(1.0, |ui| ui.0),
    )
}

/// Keeps the card in step with the notice: in the lobby's corner while there
/// is something to say and it was not hidden, and once hidden gone. At a
/// table only a ready update's restart offer stands, at the top, and never
/// appears in the middle of a question of this player's ([`RestartOffer`]):
/// it waits for the answer and appears after it, and then stays. At a
/// networked table it waits for the game's end unless the restart would bring
/// the seat back (`resume::restart_keeps_a_networked_seat`). The menu's line
/// says the rest there.
#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::type_complexity
)] // one card, drawn from everything it depends on
pub(super) fn show_toast(
    mut commands: Commands,
    notice: Res<UpdateNotice>,
    destination: Option<Res<State<crate::lobby::destination::Destination>>>,
    place: Res<UpdatePlace>,
    phase: Option<Res<State<DuelPhase>>>,
    duel: Option<Res<crate::Duel>>,
    (host, lobby, prefs): (
        Option<Res<crate::InstalledHost>>,
        Option<Res<crate::LobbyState>>,
        Option<Res<crate::prefs::Prefs>>,
    ),
    fonts: Option<Res<UiFonts>>,
    settings: Option<Res<ClientSettings>>,
    input: Option<Res<InputClass>>,
    ui: Option<Res<UiScale>>,
    windows: Query<&Window>,
    mut parts: draw::Parts,
    mut drawn: Local<Option<Drawn>>,
    mut offer: Local<RestartOffer>,
) {
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let in_lobby = phase.is_none_or(|p| *p.get() == DuelPhase::Closed);
    // Switched off in Settings › Notifications: the bell and Updates say it.
    let wanted = prefs.is_none_or(|p| p.all().chat.notices.of(Kind::Updates).shows());
    let ready = wanted
        && match &notice.shown {
            Some(Shown::Ready { version, .. }) => {
                restart_keeps_the_seat(version, host.as_deref(), lobby.as_deref())
            }
            _ => false,
        };
    let at_table = if in_lobby {
        *offer = RestartOffer::default();
        false
    } else {
        offer.step(
            ready,
            notice.hidden,
            duel.as_deref().and_then(crate::notices::asked),
        )
    };
    let in_corner = in_lobby
        && wanted
        && !crate::lobby::destination::away(destination)
        && !notice.hidden
        && (notice.shown.is_some() || place.moved.is_some());
    let m = metrics(
        windows.iter().next(),
        ui.as_deref(),
        settings.as_deref(),
        input.as_deref(),
    );
    let retrying = notice
        .asked
        .filter(|_| matches!(notice.shown, Some(Shown::Failed { .. })));
    let size = (m.step, m.input, (m.scale * 8.0).round() as i32);
    // Offered precedes Found. Do not mix the next release's notes or
    // archive size into the previous version while its card is still up.
    let offered = notice.offered.as_ref().filter(|details| {
        notice
            .shown
            .as_ref()
            .is_some_and(|shown| shown.version() == details.version)
    });
    // The full release notes can be several pages. Borrow them for a
    // comparison on a quiet frame; snapshot them only when drawing.
    let visible = in_corner || at_table;
    if !visible && parts.toasts.is_empty() {
        *drawn = None;
        return;
    }
    let retained = visible
        && !parts.toasts.is_empty()
        && drawn.as_ref().is_some_and(|last| {
            last.lang == lang
                && last.size == size
                && last.at_table == at_table
                && last.retrying == retrying
                && last.current == notice.running()
                && last.shown == notice.shown
                && last.place == *place
                && last.offered.as_ref() == offered
        });
    if retained
        && drawn
            .as_ref()
            .is_some_and(|last| last.folds == notice.folds && last.copied == notice.copied)
    {
        return;
    }
    let mut offset = ScrollPosition::default();
    if !retained {
        // A stage change or a new scale can redraw a page of release
        // notes mid-read. Keep its scroll offset for this release only.
        if visible
            && drawn.as_ref().is_some_and(|last| {
                last.at_table == at_table
                    && last.shown.as_ref().map(Shown::version)
                        == notice.shown.as_ref().map(Shown::version)
            })
            && let Ok(position) = parts.body.single()
        {
            offset.clone_from(position);
        }
        for toast in &parts.toasts {
            commands.entity(toast).despawn();
        }
        *drawn = visible.then(|| Drawn {
            shown: notice.shown.clone(),
            place: place.clone(),
            retrying,
            offered: offered.cloned(),
            current: notice.running().to_owned(),
            folds: notice.folds,
            copied: notice.copied,
            lang,
            at_table,
            size,
        });
    }
    let (Some(want), Some(fonts)) = (drawn.as_mut(), fonts) else {
        return;
    };
    let kit = Kit {
        fonts: &fonts,
        m,
        language: want.lang,
    };
    let reading = notice.displayed_progress();
    let card = Card {
        shown: want.shown.as_ref(),
        place: &want.place,
        retrying: want.retrying,
        progress: reading.as_ref(),
        speeds: &notice.speeds,
        retry: notice.retry.as_ref(),
        offered: want.offered.as_ref(),
        folds: notice.folds,
        copied: notice.copied,
        current: notice.running(),
        at_table: want.at_table,
    };
    if retained {
        parts.refresh(&mut commands, kit, &card, want.folds, want.copied);
        want.folds = notice.folds;
        want.copied = notice.copied;
        return;
    }
    let toast = spawn_card(&mut commands, kit, want.lang, &card, offset);
    if want.at_table {
        commands.entity(toast).insert((
            ToastPlacement(true),
            UiTransform::from_translation(Val2::percent(-50.0, 0.0)),
            GlobalZIndex(TABLE_Z),
        ));
    }
}

/// What the bar and its two numbers say for `stage`: the bar's fill, the
/// share beside the stage, and the line under the bar.
pub(super) fn meter(
    stage: Fetch,
    progress: Option<&Progress>,
    lang: Lang,
) -> (f32, String, String) {
    match stage {
        Fetch::Downloading if progress.is_none_or(|p| p.total == 0) => (
            0.0,
            String::new(),
            Phrase::UpdateConnecting.text(lang).to_owned(),
        ),
        Fetch::Downloading => progress.map_or((0.0, String::new(), String::new()), |p| {
            (
                words::fill(p),
                words::percent_text(lang, p),
                words::line(lang, p),
            )
        }),
        Fetch::Paused => progress.map_or((0.0, String::new(), String::new()), |p| {
            (
                words::fill(p),
                words::percent_text(lang, p),
                words::bytes_of(lang, p.received, p.total),
            )
        }),
        Fetch::Verifying => (
            1.0,
            String::new(),
            progress.map_or_default(|p| {
                Phrase::UpdateDownloaded.fill(lang, &[&words::size(lang, p.total)])
            }),
        ),
        Fetch::Unpacking => (
            1.0,
            String::new(),
            Phrase::UpdateSignatureVerified.text(lang).to_owned(),
        ),
    }
}

/// What stands beside the speed graph: a retry in progress takes priority,
/// else the download's average, peak, connections and resumed offset.
pub(super) fn stats_text(
    progress: Option<&Progress>,
    retry: Option<&Retrying>,
    lang: Lang,
) -> String {
    if let Some(retry) = retry {
        words::retrying(lang, retry)
    } else if let Some(progress) = progress {
        words::stats(lang, progress)
    } else {
        String::new()
    }
}

/// One bar of the speed graph as a height, in tenths of a percent: 0 before
/// that slot has a sample, at least 8 % once it does so a quiet line still
/// draws a floor.
pub(super) fn bar_height(share: u16) -> Val {
    if share == 0 {
        percent(0.0)
    } else {
        percent((f32::from(share) / 10.0).clamp(8.0, 100.0))
    }
}

/// The bar's fill as a width, in tenths of a percent: finer than a pixel
/// on any card, coarse enough that a reading which moves nothing writes
/// nothing.
fn fill_width(fill: f32) -> Val {
    percent((fill.clamp(0.0, 1.0) * 1000.0).round() / 10.0)
}

/// Writes a download's reading into the drawn card: the bar's width, the
/// share, the line under it, the statistics / retry line and the speed
/// graph's bars, each only when it differs. Nothing runs unless the notice
/// changed or a card was just drawn.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // disjoint parts of one card
pub(super) fn show_progress(
    notice: Res<UpdateNotice>,
    settings: Option<Res<ClientSettings>>,
    time: Option<Res<Time<Real>>>,
    mut countdown: Local<transfer::Countdown>,
    fresh: Query<(), Added<ProgressFill>>,
    mut fills: Query<&mut Node, (With<ProgressFill>, Without<SparkBar>)>,
    mut bars: Query<(&SparkBar, &mut Node), Without<ProgressFill>>,
    mut shares: Query<
        &mut Text,
        (
            With<ProgressPercent>,
            Without<ProgressLine>,
            Without<ProgressStats>,
        ),
    >,
    mut lines: Query<
        &mut Text,
        (
            With<ProgressLine>,
            Without<ProgressPercent>,
            Without<ProgressStats>,
        ),
    >,
    mut stats: Query<
        (&mut Text, &mut TextColor),
        (
            With<ProgressStats>,
            Without<ProgressPercent>,
            Without<ProgressLine>,
        ),
    >,
) {
    let tick = countdown.tick(
        notice.retry.as_ref(),
        time.as_deref().map_or_default(Time::elapsed),
    );
    if fills.is_empty() || (!tick && !notice.is_changed() && fresh.is_empty()) {
        return;
    }
    let Some(Shown::Fetching { stage, .. }) = &notice.shown else {
        return;
    };
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let reading = notice.displayed_progress();
    let (fill, share, line) = meter(*stage, reading.as_ref(), lang);
    let width = fill_width(fill);
    for mut node in &mut fills {
        if node.width != width {
            node.width = width;
        }
    }
    for mut text in &mut shares {
        if text.0 != share {
            text.0.clone_from(&share);
        }
    }
    for mut text in &mut lines {
        if text.0 != line {
            text.0.clone_from(&line);
        }
    }
    let said = countdown.text(notice.progress.as_ref(), lang);
    let tint = if notice.retry.is_some() {
        tokens::GOLD
    } else {
        tokens::INK.with_alpha(0.86)
    };
    for (mut text, mut color) in &mut stats {
        if text.0 != said {
            text.0.clone_from(&said);
        }
        if color.0 != tint {
            color.0 = tint;
        }
    }
    if !bars.is_empty() {
        let heights = notice.speeds.bars();
        for (slot, mut node) in &mut bars {
            let height = bar_height(heights.get(slot.0).copied().unwrap_or(0));
            if node.height != height {
                node.height = height;
            }
        }
    }
}

/// Fit the card to the bottom-right corner of the window, or to the table
/// between the report corner and the hand/decision ledge.
/// Read UI units, including `UiScale`, and compare before writing: neither a
/// resize nor a taller footer requires rebuilding the card or its buttons.
#[allow(clippy::type_complexity)] // disjoint root and actions nodes
pub(super) fn fit_toasts(
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    slide: Option<Res<crate::social::drawer::DrawerSlide>>,
    zoom: Option<Res<crate::social::zoom::Zoom>>,
    mut toasts: Query<
        (&ToastPlacement, &CardSize, &mut Node),
        (With<UpdateToast>, Without<ToastActions>),
    >,
    mut actions: Query<(&ChildOf, &mut Node), (With<ToastActions>, Without<UpdateToast>)>,
) {
    if toasts.is_empty() {
        return;
    }
    let Some(window) = crate::hud::scale::window_space(&windows, ui.as_deref()) else {
        return;
    };
    let drawer_room = slide.map_or(0.0, |s| s.room(zoom.map_or(1.0, |z| z.0)));
    for (placement, size, mut node) in &mut toasts {
        let top = if placement.0 {
            crate::hud::TOP_CLEAR
        } else {
            TOAST_GAP
        };
        let bottom = if placement.0 {
            crate::hud::HAND_ZONE_H + TOAST_GAP
        } else {
            TOAST_GAP
        };
        let tight = window.y - top - bottom < 160.0;
        let next = Node {
            left: if placement.0 { percent(50) } else { Val::Auto },
            right: if placement.0 {
                Val::Auto
            } else {
                // In a narrow window the tray may not have room for the
                // whole card. Never move a card's actions off the left edge.
                let spare = (window.x - size.width - 2.0 * TOAST_GAP).max(0.0);
                px_fixed(TOAST_GAP + drawer_room.min(spare))
            },
            top: if placement.0 { px(top) } else { Val::Auto },
            bottom: if placement.0 { Val::Auto } else { px(bottom) },
            width: px((window.x - 2.0 * TOAST_GAP).clamp(0.0, size.width)),
            max_height: px((window.y - top - bottom).max(0.0)),
            padding: UiRect::all(px(if tight { size.pad.min(8.0) } else { size.pad })),
            ..node.clone()
        };
        node.set_if_neq(next);
    }
    for (parent, mut node) in &mut actions {
        let Ok((_, _, toast)) = toasts.get(parent.parent()) else {
            continue;
        };
        let Val::Px(height) = toast.max_height else {
            continue;
        };
        let Val::Px(padding) = toast.padding.top else {
            continue;
        };
        // Keep one line of the offer readable above the actions, even when
        // a short table needs to scroll a second row of German buttons.
        let max_height = px((height - 2.0 * (padding + TOAST_BORDER) - ROW_GAP - 24.0).max(0.0));
        if node.max_height != max_height {
            node.max_height = max_height;
        }
    }
}

/// The layout engine clamps the *drawn* scroll amount. Keep its input in
/// range too, so that closing a long section or making the window bigger
/// never leaves the first wheel ticks scrolling through invisible space.
pub(super) fn keep_reading_position(
    mut commands: Commands,
    sections: Query<(Entity, &ChildOf, &ComputedNode, &UiGlobalTransform), With<RevealSection>>,
    mut panels: Query<
        (
            Entity,
            &mut ScrollPosition,
            &ComputedNode,
            &UiGlobalTransform,
        ),
        With<ToastScroll>,
    >,
) {
    for (entity, mut position, node, at) in &mut panels {
        let view = node.size().y;
        if view <= 0. {
            continue;
        }
        let scale = node.inverse_scale_factor();
        let mut by = 0.0;
        for (group, parent, section, location) in &sections {
            if parent.parent() != entity {
                continue;
            }
            // Bring the whole group into view if it fits. For a page of
            // notes align its header instead of jumping to its final line.
            let top = location.translation.y - at.translation.y + (view - section.size().y) * 0.5;
            by = (top + section.size().y - view).max(0.).min(top) * scale;
            commands.entity(group).remove::<RevealSection>();
        }
        let next = crate::hud::scrolled(position.y, by, view, node.content_size().y, scale);
        if (next - position.y).abs() > f32::EPSILON {
            position.y = next;
        }
    }
}

/// Overflow is useful only with input: wheel messages climb from a button
/// or a text run to the card's nearest scrolling part, in either context.
pub(super) fn scroll_toasts(
    mut wheels: MessageReader<PointerScroll>,
    parents: Query<&ChildOf>,
    mut panels: Query<(&mut ScrollPosition, &ComputedNode), With<ToastScroll>>,
) {
    for wheel in wheels.read() {
        let by = -wheel.y
            * match wheel.unit {
                MouseScrollUnit::Line => lobby::WHEEL_LINE,
                MouseScrollUnit::Pixel => 1.0,
            };
        let mut current = Some(wheel.entity);
        while let Some(entity) = current {
            if let Ok((mut position, node)) = panels.get_mut(entity) {
                let next = crate::hud::scrolled(
                    position.y,
                    by,
                    node.size().y,
                    node.content_size().y,
                    node.inverse_scale_factor(),
                );
                if (position.y - next).abs() > f32::EPSILON {
                    position.y = next;
                }
                break;
            }
            current = parents.get(entity).ok().map(ChildOf::parent);
        }
    }
}

/// Whether restarting into `ready` keeps this client at its table: always at
/// a game it hosts itself, which resumes from its record; at a networked one
/// only when the gateway already runs that release in this client's protocol
/// (`resume::restart_keeps_a_networked_seat`), and never at a LAN party.
fn restart_keeps_the_seat(
    ready: &str,
    host: Option<&crate::InstalledHost>,
    lobby: Option<&crate::LobbyState>,
) -> bool {
    use baylee_client_core::lobby::gateway_info::Probe;
    if lobby.is_some_and(crate::lobby::lan::at_a_party) {
        return false;
    }
    if host.is_none_or(|host| matches!(host.0.link(), crate::host::LinkState::Local)) {
        return true;
    }
    if host.is_some_and(|host| host.0.at_a_party()) {
        return false;
    }
    let gateway = lobby.and_then(|lobby| match lobby.probes.get(&lobby.gateway) {
        Some(Probe::Known(info)) => Some(info),
        _ => None,
    });
    baylee_client_core::resume::restart_keeps_a_networked_seat(
        ready,
        gateway,
        baylee_protocol::PROTOCOL_VERSION,
    )
}

/// The notice in one line of the table's menu: the headline and, while it
/// downloads, how far.
pub(super) fn menu_text(notice: &UpdateNotice, lang: Lang) -> String {
    match (&notice.shown, &notice.displayed_progress()) {
        (
            Some(
                shown @ Shown::Fetching {
                    stage: Fetch::Downloading | Fetch::Paused,
                    ..
                },
            ),
            Some(progress),
        ) => format!(
            "{} · {}",
            shown.headline(lang),
            words::percent_text(lang, progress)
        ),
        (Some(shown), _) => shown.headline(lang),
        (None, _) => String::new(),
    }
}

/// The settings' status line while there is something under way or gone
/// wrong: the download's whole line, or the stage, or the failure.
pub(super) fn status_text(notice: &UpdateNotice, lang: Lang) -> Option<String> {
    match (&notice.shown, &notice.displayed_progress()) {
        (
            Some(
                shown @ Shown::Fetching {
                    stage: Fetch::Downloading,
                    ..
                },
            ),
            Some(progress),
        ) => Some(format!(
            "{} · {}",
            shown.headline(lang),
            words::line(lang, progress)
        )),
        (
            Some(
                shown @ Shown::Fetching {
                    stage: Fetch::Paused,
                    ..
                },
            ),
            Some(progress),
        ) => Some(format!(
            "{} · {}",
            shown.headline(lang),
            words::bytes_of(lang, progress.received, progress.total)
        )),
        (Some(shown @ (Shown::Fetching { .. } | Shown::Failed { .. })), _) => {
            Some(shown.headline(lang))
        }
        _ => None,
    }
}

/// The notice as one line of the table's menu, if there is one to show.
/// Pressing it opens the release page.
#[cfg(test)]
pub(crate) fn menu_line(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    notice: Option<&UpdateNotice>,
    size: f32,
) -> Option<Entity> {
    notice?.shown.as_ref()?;
    let line = commands.spawn_empty().id();
    line_on(commands, line, fonts, lang, notice?, size);
    Some(line)
}

/// The line, built on `line` from a notice that says something.
fn line_on(
    commands: &mut Commands,
    line: Entity,
    fonts: &UiFonts,
    lang: Lang,
    notice: &UpdateNotice,
    size: f32,
) {
    commands.entity(line).insert((
        UiButton,
        MenuLine,
        Node {
            width: percent(100),
            ..default()
        },
        Text::new(menu_text(notice, lang)),
        tf(fonts, size),
        TextColor(palette::DIALOG_INK),
    ));
    if let Some(page) = notice.shown.as_ref().and_then(Shown::page) {
        commands
            .entity(line)
            .insert(UpdateButton::Open(page.to_owned()));
    }
}

/// What the game menu's updater row ([`crate::hud::UpdateSlot`]) was
/// filled from, so a change in what the notice says fills it again.
#[derive(Component)]
pub(super) struct FilledFrom(Option<Shown>);

/// Fills the game menu's updater row when the menu draws it, and again when
/// what the notice says changes; with nothing to say the row stays hidden.
/// Its words follow a download from there ([`follow_the_menu_line`]).
pub(super) fn keep_the_menu_line(
    mut commands: Commands,
    notice: Option<Res<UpdateNotice>>,
    fonts: Option<Res<UiFonts>>,
    settings: Option<Res<ClientSettings>>,
    slots: Query<(Entity, Option<&FilledFrom>), With<crate::hud::UpdateSlot>>,
) {
    if slots.is_empty() {
        return;
    }
    let shown = notice.as_ref().and_then(|n| n.shown.clone());
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    for (slot, filled) in &slots {
        if filled.is_some_and(|f| f.0 == shown) {
            continue;
        }
        commands
            .entity(slot)
            .remove::<(UiButton, MenuLine, Text, UpdateButton)>()
            .insert(Node {
                display: Display::None,
                ..default()
            });
        if let (Some(notice), Some(_), Some(fonts)) = (notice.as_deref(), &shown, fonts.as_deref())
        {
            line_on(
                &mut commands,
                slot,
                fonts,
                lang,
                notice,
                crate::hud::menu_sizes().1,
            );
        }
        commands.entity(slot).insert(FilledFrom(shown.clone()));
    }
}

/// Keeps the menu's line in step with a download, while the menu stands.
/// A line is drawn from the notice as it is, so only a change moves it;
/// the menu takes a line away itself when there is nothing to say.
pub(super) fn follow_the_menu_line(
    notice: Res<UpdateNotice>,
    settings: Option<Res<ClientSettings>>,
    mut lines: Query<&mut Text, With<MenuLine>>,
) {
    if lines.is_empty() || !notice.is_changed() || notice.shown.is_none() {
        return;
    }
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let said = menu_text(&notice, lang);
    for mut text in &mut lines {
        if text.0 != said {
            text.0.clone_from(&said);
        }
    }
}
