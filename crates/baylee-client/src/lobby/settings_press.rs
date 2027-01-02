//! The settings screen's presses: what each control `crate::settingsui`
//! and `crate::seatpanel` draw does when it is clicked.

use super::press::Cx;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;

/// A control of the settings screen: keys, automation, the table's
/// looks and sounds, the language-model seat's panel and the account's
/// deletion.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SettingsPress {
    /// A control of the language-model seat's panel on the settings screen.
    Seat(baylee_client_core::llmseat::panel::Act),
    /// A control of a profile's key box on that panel.
    SeatKey(crate::seatpanel::KeyPress),
    /// Open the settings screen.
    OpenSettings,
    /// Leave it.
    CloseSettings,
    /// Empty the search (its `×`), the caret staying in it.
    ClearSearch,
    /// Wait for a key and bind it to this action.
    Rebind(baylee_client_core::prefs::Action),
    /// Put one action back to its default key.
    ResetBinding(baylee_client_core::prefs::Action),
    /// Put every key back.
    ResetAllBindings,
    /// Flip one automation switch.
    ToggleAuto(baylee_client_core::prefs::AutoRule),
    /// Lets nobody on this network join a LAN party here any more.
    NoLanGuests,
    /// Forget every answer the account keeps (`recall`).
    ForgetAnswers,
    /// Goes on without asking when every pair of triggers is known.
    ToggleTriggerAccept,
    /// Says over the table when a rule has sorted triggers, or keeps quiet.
    ToggleTriggerNote,
    /// Answers an order of triggers that makes no difference by itself.
    ToggleTriggerSkip,
    /// How far a confirmed order of triggers reaches unless said otherwise.
    TriggerReach(baylee_client_core::triggerorder::rule::Reach),
    /// Forgets what the player taught about sorting triggers.
    ForgetTriggerOrders,
    /// Forget one of them, by its place in the store.
    ForgetAnswer(usize),
    /// Stop the table moving, or let it move again.
    ToggleMotion,
    /// Set how fast cards travel without affecting the turn timer.
    MotionSpeed(baylee_client_core::prefs::MotionSpeed),
    /// Make the player's own dice of something else.
    Dice(baylee_client_core::prefs::DiceMaterial),
    /// Make the player's own coin of something else.
    Coin(baylee_client_core::prefs::CoinMaterial),
    /// Show throws whole, in short or not at all.
    DiceThrows(baylee_client_core::prefs::DiceThrows),
    /// Put a sky behind the table, or let the clock choose one.
    PickSky(baylee_client_core::sky::SkyMode),
    /// Turn the table up, down, or off.
    PickSound(baylee_client_core::cue::Loudness),
    /// Put weather in the air over the table, or take it away.
    PickAtmosphere(baylee_client_core::atmosphere::Atmosphere),
    /// Turn one step of the phase rail red or green.
    ToggleRail(
        baylee_client_core::automation::RailSide,
        baylee_client_core::automation::RailRow,
    ),
    /// Put the whole rail to a preset.
    SetRail(baylee_client_core::automation::RailPreset),
    /// Open the confirmation that deletes the account (#292).
    AskToDeleteAccount,
    /// Send the deletion.
    ConfirmAccountDeletion,
    /// Close the confirmation, deleting nothing.
    CancelAccountDeletion,
    /// Show a section (the nav).
    Section(baylee_client_core::settings_map::Section),
    /// Show a search result's section.
    Jump(baylee_client_core::settings_map::Row),
    /// Put a section's rows back.
    ResetSection(baylee_client_core::settings_map::Section),
    /// Graphics: write a preset's knobs (the device's rows only).
    GraphicsPreset(baylee_client_core::graphics::Preset),
    /// Graphics: the window's mode (a trial of 15 s).
    DisplayMode(baylee_client_core::graphics::DisplayMode),
    /// Keep (`true`) or revert the display mode on trial.
    KeepDisplay(bool),
    /// Graphics: edge smoothing.
    AntiAliasing(baylee_client_core::graphics::AntiAliasing),
    /// How large the table's scene is drawn.
    SceneSize(baylee_client_core::graphics::SceneSize),
    /// Graphics: vsync.
    VSync(baylee_client_core::graphics::VSync),
    /// Graphics: the frame limit.
    FrameLimit(baylee_client_core::graphics::FrameLimit),
    /// Graphics: the background limit.
    BackgroundLimit(baylee_client_core::graphics::BackgroundLimit),
    /// Graphics: the frame rate of a table at rest.
    RestLimit(baylee_client_core::graphics::RestLimit),
    /// Graphics: the frame-rate counter.
    ShowFrameRate,
    /// Graphics: the backdrop.
    Backdrop(baylee_client_core::graphics::Backdrop),
    /// Graphics: ambient detail.
    Ambient(baylee_client_core::graphics::Effects),
    /// Audio: silent behind other windows.
    MuteUnfocused,
    /// Audio: silence all playback on this device.
    MuteAudio,
    /// Audio: the priority cue's own switch (D22).
    PriorityCue,
    /// Audio: make space for important events in the music.
    LowerMusic,
    /// Notifications: how loud a kind is.
    Notice(
        baylee_client_core::notices::Kind,
        baylee_client_core::notices::Level,
    ),
    /// Notifications: whether they quote the message.
    NoticeText,
    /// A control of the page about calls.
    Call(crate::settingsui::calls::CallsPress),
    /// Graphics: the ring's lean (D20).
    TableLean(baylee_client_core::tableview::RingLean),
    /// Controls: whether the interface is made for a finger or a mouse.
    InputLayout(baylee_client_core::controls::Layout),
    /// Controls: the pictures of a controller's buttons.
    PadPictures(baylee_client_core::controls::Pictures),
    /// Controls: the button of a controller that confirms.
    PadConfirms(baylee_client_core::controls::Confirms),
    /// Who proposes the lands a spell taps (a device row).
    ManaPayment(baylee_client_core::tableview::ManaPayment),
    /// Graphics: where a visit stands (D21).
    VisitCamera(baylee_client_core::tableview::VisitCamera),
    /// Graphics: the default arrangement (DESIGN-v8 §2.4).
    Arrangement(baylee_client_core::tableview::Arrangement),
    /// Graphics: *Tisch folgt dem Zug* (DESIGN-v8 §1.1).
    FollowTurn,
    /// Graphics: *Dem gesteuerten Spieler folgen* (CR 723.5).
    FollowControl,
    /// Graphics: a finger's tap on a land in the hand plays it at once.
    OneTapLands,
    /// Graphics: the arrangement remembered for a seat count, stepped by
    /// one through *Default* and the eight (DESIGN-v8 §2.6).
    ArrangementForSeats(u8, i8),
    /// Display: the text step.
    TextSize(crate::shellkit::TextSize),
    /// Display: the preview a tenth larger or smaller.
    PreviewSize(i8),
    /// Display: the text face.
    TextFace,
    /// Account: the handle onto the clipboard.
    CopyHandle,
    /// A control of the account page.
    Account(crate::account::AccountPress),
    /// Network: back to the gateway list.
    SwitchGateway,
    /// Network: the diagnostics onto the clipboard.
    CopyDiagnostics,
    /// Network: the gateway's legal notice (Impressum) in the browser.
    OpenImpressum,
    /// Network: a control of the card cache's fill.
    Fill(super::card_fill::FillPress),
    /// Privacy: what a report may carry.
    Consent(baylee_client_core::bugreport::Category),
    /// Privacy: the anonymous offline count on or off.
    UsageCount,
    /// Privacy: crash reports.
    Crash(baylee_client_core::bugreport::CrashConsent),
    /// Controls: wait for a key for this shortcut.
    RebindShell(baylee_client_core::shellkeys::ShellAction),
    /// Controls: a shortcut back to its default.
    ResetShell(baylee_client_core::shellkeys::ShellAction),
    /// Controls: take the refused key from its holder (the second request).
    TakeShell,
    /// Language models: this profile's sheet.
    OpenProfile(usize),
    /// Language models: the sheet put away.
    CloseProfile,
    /// Language models: the sheet's Advanced fields shown or hidden.
    ProfileAdvanced,
}

/// The device's graphics, starting from what is in force when the device
/// never chose, changed by `change` (`Graphics::adjust` names the preset).
fn graphics(
    state: &LobbyState,
    settings: &mut Option<ResMut<crate::settings::ClientSettings>>,
    change: impl FnOnce(&mut baylee_client_core::graphics::Graphics),
) -> bool {
    let Some(settings) = settings.as_mut() else {
        return false;
    };
    let mut g = settings.graphics.unwrap_or(state.settings_view.in_use);
    g.adjust(change);
    if settings.graphics == Some(g) {
        return false;
    }
    settings.graphics = Some(g);
    settings.save();
    true
}

/// A device setting, written and saved when it differs.
/// Privacy: the anonymous offline count on or off.
fn flip_usage_count(settings: &mut crate::settings::ClientSettings) -> bool {
    settings.usage_count = !settings.usage_count;
    true
}

fn device(
    settings: &mut Option<ResMut<crate::settings::ClientSettings>>,
    change: impl FnOnce(&mut crate::settings::ClientSettings) -> bool,
) -> bool {
    let Some(settings) = settings.as_mut() else {
        return false;
    };
    let changed = change(settings);
    if changed {
        settings.save();
    }
    changed
}

impl SettingsPress {
    /// A press on a device row (Graphics, Audio, Display, Privacy): the
    /// settings file written when it differs, and whether it changed —
    /// `None` for every other press.
    #[allow(clippy::too_many_lines)] // one arm per device row, read top to bottom
    fn on_device(
        self,
        state: &LobbyState,
        settings: &mut Option<ResMut<crate::settings::ClientSettings>>,
    ) -> Option<bool> {
        Some(match self {
            SettingsPress::GraphicsPreset(preset) => {
                graphics(state, settings, |g| *g = g.with_preset(preset))
            }
            SettingsPress::DisplayMode(mode) => {
                graphics(state, settings, |g| g.display_mode = mode)
            }
            SettingsPress::AntiAliasing(aa) => graphics(state, settings, |g| g.anti_aliasing = aa),
            SettingsPress::SceneSize(size) => graphics(state, settings, |g| g.scene_size = size),
            SettingsPress::VSync(vsync) => graphics(state, settings, |g| g.vsync = vsync),
            SettingsPress::FrameLimit(limit) => {
                graphics(state, settings, |g| g.frame_limit = limit)
            }
            SettingsPress::BackgroundLimit(limit) => {
                graphics(state, settings, |g| g.background_limit = limit)
            }
            SettingsPress::RestLimit(limit) => graphics(state, settings, |g| g.rest_limit = limit),
            SettingsPress::ShowFrameRate => {
                graphics(state, settings, |g| g.show_frame_rate = !g.show_frame_rate)
            }
            SettingsPress::Backdrop(backdrop) => {
                graphics(state, settings, |g| g.backdrop = backdrop)
            }
            SettingsPress::Ambient(effects) => graphics(state, settings, |g| g.effects = effects),
            SettingsPress::MuteAudio => device(settings, |s| {
                s.audio.muted = !s.audio.muted;
                true
            }),
            SettingsPress::MuteUnfocused => device(settings, |s| {
                s.audio.mute_in_background = !s.audio.mute_in_background;
                true
            }),
            SettingsPress::PriorityCue => device(settings, |s| {
                s.audio.priority_cue = !s.audio.priority_cue;
                true
            }),
            SettingsPress::LowerMusic => device(settings, |s| {
                s.audio.lower_music = !s.audio.lower_music;
                true
            }),
            SettingsPress::TableLean(lean) => device(settings, |s| {
                let differs = s.table.lean != lean;
                s.table.lean = lean;
                differs
            }),
            SettingsPress::InputLayout(layout) => device(settings, |s| {
                std::mem::replace(&mut s.controls.layout, layout) != layout
            }),
            SettingsPress::PadPictures(pictures) => device(settings, |s| {
                std::mem::replace(&mut s.controls.pictures, pictures) != pictures
            }),
            SettingsPress::PadConfirms(confirms) => device(settings, |s| {
                std::mem::replace(&mut s.controls.confirms, confirms) != confirms
            }),
            SettingsPress::ManaPayment(payment) => device(settings, |s| {
                let differs = s.mana_payment != payment;
                s.mana_payment = payment;
                differs
            }),
            SettingsPress::VisitCamera(visit) => device(settings, |s| {
                let differs = s.table.visit != visit;
                s.table.visit = visit;
                differs
            }),
            SettingsPress::Arrangement(arrangement) => device(settings, |s| {
                let differs = s.table.arrangement != arrangement;
                s.table.arrangement = arrangement;
                differs
            }),
            SettingsPress::FollowTurn => device(settings, |s| {
                s.table.follow = !s.table.follow;
                true
            }),
            SettingsPress::FollowControl => device(settings, |s| {
                s.table.follow_control = !s.table.follow_control;
                true
            }),
            SettingsPress::OneTapLands => device(settings, |s| {
                s.table.one_tap_lands = !s.table.one_tap_lands;
                true
            }),
            SettingsPress::ArrangementForSeats(seats, step) => device(settings, |s| {
                let seats = usize::from(seats);
                let now = s.table.arrangement_by_seats.get(seats);
                let next = crate::arrangement::step_remembered(seats, now, step);
                s.table.arrangement_by_seats.set(seats, next);
                next != now
            }),
            SettingsPress::TextSize(size) => device(settings, |s| {
                let differs = s.text_size != size;
                s.text_size = size;
                differs
            }),
            SettingsPress::PreviewSize(step) => device(settings, |s| {
                let next = (s.preview_scale + f32::from(step) * 0.1).clamp(0.6, 2.0);
                let differs = (next - s.preview_scale).abs() > f32::EPSILON;
                s.preview_scale = next;
                differs
            }),
            SettingsPress::TextFace => device(settings, |s| {
                s.prefer_text_view = !s.prefer_text_view;
                true
            }),
            SettingsPress::Consent(category) => device(settings, |s| {
                let now = s.reports.allows(category);
                s.reports.set(category, !now);
                true
            }),
            SettingsPress::UsageCount => device(settings, flip_usage_count),
            SettingsPress::Crash(crash) => device(settings, |s| {
                let differs = s.reports.crashes != crash;
                s.reports.crashes = crash;
                differs
            }),
            SettingsPress::Fill(press) if press.on_device() => {
                device(settings, |s| press.apply(&mut s.card_fill))
            }
            _ => return None,
        })
    }

    /// What a click on this control does.
    /// A press on the screen itself (its nav, Reset this section, the
    /// display trial, the copies, the shell keys): whether it was one.
    fn on_screen(
        self,
        state: &mut ResMut<LobbyState>,
        prefs: &mut ResMut<crate::prefs::Prefs>,
        scrolled: &mut ResMut<Scrolled>,
        mailbox: &Mailbox,
        settings: &mut Option<ResMut<crate::settings::ClientSettings>>,
    ) -> bool {
        match self {
            SettingsPress::Section(section) => {
                crate::settingsui::show(state, section);
                scrolled.set(List::Settings, 0.0);
            }
            SettingsPress::Jump(row) => {
                crate::settingsui::show(state, baylee_client_core::settings_map::of(row).section);
                scrolled.set(List::Settings, 0.0);
                state.settings_view.jump = Some(row);
            }
            SettingsPress::ResetSection(section) => {
                let signed_in = state.lobby.token().is_some();
                if crate::settingsui::section_has_editable_rows(
                    section,
                    signed_in,
                    crate::settingsui::builds(),
                ) {
                    state.confirmation =
                        Some(super::confirm::Destructive::ResetSettingsSection(section));
                }
            }
            SettingsPress::KeepDisplay(keep) => {
                state.settings_view.display_answer = Some(keep);
            }
            SettingsPress::OpenProfile(at) => {
                state
                    .seat
                    .act(baylee_client_core::llmseat::panel::Act::Select(at));
                state.settings_view.profile_sheet = true;
                scrolled.set(List::ProfileSheet, 0.0);
            }
            SettingsPress::CloseProfile => {
                state.seat.blur();
                state.settings_view.profile_sheet = false;
            }
            SettingsPress::ProfileAdvanced => {
                state.settings_view.profile_advanced = !state.settings_view.profile_advanced;
            }
            SettingsPress::CopyHandle => {
                if let Some(handle) = super::header::own_handle(state) {
                    state.settings_view.copy = Some(handle.to_owned());
                }
            }
            SettingsPress::Account(press) => press.handle(state),
            SettingsPress::NoLanGuests => state.lan.let_nobody_join(),
            SettingsPress::CopyDiagnostics => {
                state.settings_view.copy = Some(state.diagnostics());
            }
            SettingsPress::OpenImpressum => {
                super::source::open(super::front::FrontPress::OpenImpressum, state);
            }
            SettingsPress::Fill(press) if !press.on_device() => press.act(state),
            SettingsPress::SwitchGateway => {
                state.settings = SettingsPane::Closed;
                super::clicks::switch_gateway(state, prefs, scrolled, mailbox, settings, None);
            }
            SettingsPress::RebindShell(action) => {
                state.settings_view.refused = None;
                state.settings = if state.settings.capturing_shell() == Some(action) {
                    SettingsPane::Open
                } else {
                    SettingsPane::RebindingShell(action)
                };
            }
            SettingsPress::ResetShell(action) => {
                state.settings_view.refused = None;
                prefs.edit().shell_keys.reset(action);
            }
            SettingsPress::TakeShell => {
                if let Some((action, chord, _)) = state.settings_view.refused.take() {
                    let _ = prefs.edit().shell_keys.take(action, chord);
                    state.settings = SettingsPane::Open;
                }
            }
            SettingsPress::Seat(act) => {
                use baylee_client_core::llmseat::panel::Act;
                state.seat.act(act);
                // A new profile is filled in on its sheet; a removed one or
                // anything that leaves no profile selected closes the sheet.
                match act {
                    Act::Add | Act::AddPreset(_) | Act::Duplicate(_) => {
                        state.settings_view.profile_sheet = true;
                        scrolled.set(List::ProfileSheet, 0.0);
                    }
                    Act::Remove(_) => state.settings_view.profile_sheet = false,
                    _ => {}
                }
                if state
                    .seat
                    .panel()
                    .is_none_or(|panel| panel.selected().is_none())
                {
                    state.seat.blur();
                    state.settings_view.profile_sheet = false;
                }
            }
            _ => return false,
        }
        true
    }

    #[allow(clippy::too_many_lines)] // one arm per settings row, the device's listed as answered
    pub(super) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        let Cx {
            state,
            prefs,
            mailbox,
            settings,
            scrolled,
        } = cx;
        // A device row draws from the settings file, which is no rebuild by
        // itself: a press that changed one asks for the redraw.
        if let Some(changed) = self.on_device(state, settings) {
            if changed {
                state.set_changed();
            }
            return;
        }
        if self.on_screen(state, prefs, scrolled, mailbox, settings) {
            return;
        }
        match self {
            SettingsPress::OpenSettings if !state.settings.is_open() => {
                state.settings = SettingsPane::Open;
            }
            SettingsPress::CloseSettings if state.settings.is_open() => {
                if matches!(
                    state.confirmation,
                    Some(super::confirm::Destructive::ResetSettingsSection(_))
                ) {
                    state.confirmation = None;
                }
                state.settings = SettingsPane::Closed;
            }
            SettingsPress::ClearSearch => {
                state.set_settings_query(String::new());
                state.lobby.focus_on(Field::SettingsSearch);
            }
            SettingsPress::SeatKey(key) => state.seat.key_press(key),
            SettingsPress::AskToDeleteAccount => state.lobby.ask_to_delete_account(),
            SettingsPress::CancelAccountDeletion => state.lobby.cancel_account_deletion(),
            SettingsPress::ConfirmAccountDeletion => {
                let request = state.lobby.delete_account();
                dispatch(state, mailbox, request);
            }
            SettingsPress::Rebind(action) => {
                // Tapping the armed row again disarms it, so the chip is its
                // own cancel and there is no way to get stuck waiting.
                state.settings = if state.settings.capturing() == Some(action) {
                    SettingsPane::Open
                } else {
                    SettingsPane::Rebinding(action)
                };
            }
            SettingsPress::ResetBinding(action) => prefs.edit().keymap.reset(action),
            SettingsPress::ResetAllBindings => {
                prefs.edit().keymap = baylee_client_core::prefs::Keymap::standard();
            }
            SettingsPress::ForgetAnswers => prefs.edit().recall.clear(),
            SettingsPress::ForgetAnswer(at) => prefs.edit().recall.forget_at(at),
            SettingsPress::ToggleTriggerAccept => {
                let mut edit = prefs.edit();
                edit.trigger_order.accept_known = !edit.trigger_order.accept_known;
            }
            SettingsPress::ToggleTriggerNote => {
                let mut edit = prefs.edit();
                edit.trigger_order.unsaid = !edit.trigger_order.unsaid;
            }
            SettingsPress::ToggleTriggerSkip => {
                let mut edit = prefs.edit();
                edit.trigger_order.skip_same = !edit.trigger_order.skip_same;
            }
            SettingsPress::TriggerReach(reach) => prefs.edit().trigger_order.reach = reach,
            SettingsPress::ForgetTriggerOrders => {
                prefs.edit().trigger_order.forget();
                // The table's own are let go where the table is at hand.
                if state.settings_view.game_rules.count() > 0 {
                    state.settings_view.game_rules = super::GameRules::Forgets;
                }
            }
            SettingsPress::ToggleAuto(rule) => {
                let mut edit = prefs.edit();
                rule.toggle(&mut edit.auto);
            }
            SettingsPress::ToggleMotion => {
                let mut edit = prefs.edit();
                edit.reduce_motion = !edit.reduce_motion;
            }
            SettingsPress::Call(press) => {
                let page = &mut state.bypass_change_detection().settings_view.calls;
                if press.handle(page, prefs, settings.as_deref_mut()) {
                    state.set_changed();
                }
            }
            SettingsPress::NoticeText => {
                let mut edit = prefs.edit();
                edit.chat.toast_text = !edit.chat.toast_text;
            }
            // A choice already made is no edit: `edit` schedules a write-back
            // to the gateway as well as marking the preferences changed.
            SettingsPress::Notice(kind, level) if prefs.all().chat.notices.of(kind) != level => {
                prefs.edit().chat.notices.set(kind, level);
            }
            SettingsPress::MotionSpeed(speed) if prefs.all().motion_speed != speed => {
                prefs.edit().motion_speed = speed;
            }
            SettingsPress::Dice(material) if prefs.all().dice.material != material => {
                prefs.edit().dice.material = material;
            }
            SettingsPress::Coin(coin) if prefs.all().dice.coin != coin => {
                prefs.edit().dice.coin = coin;
            }
            SettingsPress::DiceThrows(throws) if prefs.all().dice.throws != throws => {
                prefs.edit().dice.throws = throws;
            }
            SettingsPress::PickSky(mode) if prefs.all().sky != mode => prefs.edit().sky = mode,
            SettingsPress::PickSound(level) if prefs.all().sound != level => {
                prefs.edit().sound = level;
            }
            SettingsPress::PickAtmosphere(air) if prefs.all().atmosphere != air => {
                prefs.edit().atmosphere = air;
            }
            SettingsPress::ToggleRail(side, row) => prefs.edit().orders.toggle(side, row),
            SettingsPress::SetRail(preset) => prefs.edit().orders.set_to(preset),
            // Device rows and the screen's own, answered above.
            SettingsPress::Section(_)
            | SettingsPress::Jump(_)
            | SettingsPress::ResetSection(_)
            | SettingsPress::KeepDisplay(_)
            | SettingsPress::OpenProfile(_)
            | SettingsPress::Seat(_)
            | SettingsPress::CloseProfile
            | SettingsPress::ProfileAdvanced
            | SettingsPress::CopyHandle
            | SettingsPress::NoLanGuests
            | SettingsPress::Account(_)
            | SettingsPress::CopyDiagnostics
            | SettingsPress::OpenImpressum
            | SettingsPress::Fill(_)
            | SettingsPress::SwitchGateway
            | SettingsPress::RebindShell(_)
            | SettingsPress::ResetShell(_)
            | SettingsPress::TakeShell
            | SettingsPress::GraphicsPreset(_)
            | SettingsPress::DisplayMode(_)
            | SettingsPress::AntiAliasing(_)
            | SettingsPress::SceneSize(_)
            | SettingsPress::VSync(_)
            | SettingsPress::FrameLimit(_)
            | SettingsPress::BackgroundLimit(_)
            | SettingsPress::RestLimit(_)
            | SettingsPress::ShowFrameRate
            | SettingsPress::Backdrop(_)
            | SettingsPress::Ambient(_)
            | SettingsPress::MuteAudio
            | SettingsPress::MuteUnfocused
            | SettingsPress::PriorityCue
            | SettingsPress::LowerMusic
            | SettingsPress::TableLean(_)
            | SettingsPress::ManaPayment(_)
            | SettingsPress::VisitCamera(_)
            | SettingsPress::InputLayout(_)
            | SettingsPress::PadPictures(_)
            | SettingsPress::PadConfirms(_)
            | SettingsPress::Arrangement(_)
            | SettingsPress::FollowTurn
            | SettingsPress::FollowControl
            | SettingsPress::OneTapLands
            | SettingsPress::ArrangementForSeats(..)
            | SettingsPress::TextSize(_)
            | SettingsPress::PreviewSize(_)
            | SettingsPress::TextFace
            | SettingsPress::Consent(_)
            | SettingsPress::Crash(_)
            | SettingsPress::UsageCount
            | SettingsPress::OpenSettings
            | SettingsPress::CloseSettings
            | SettingsPress::PickSky(_)
            | SettingsPress::Notice(..)
            | SettingsPress::MotionSpeed(_)
            | SettingsPress::Dice(_)
            | SettingsPress::Coin(_)
            | SettingsPress::DiceThrows(_)
            | SettingsPress::PickSound(_)
            | SettingsPress::PickAtmosphere(_) => {}
        }
    }
}
