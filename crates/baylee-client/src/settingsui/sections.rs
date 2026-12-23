//! The settings sections that are rows of controls (`DESIGN-v5` §12):
//! Graphics, Audio, Display & Interface, Account, Network & Gateway,
//! Language models, Updates, Privacy & Data. Controls and Gameplay, whose
//! rows are lists, are `bindings` and `gameplay`.
//!
//! A row is drawn only where its mechanism exists (principle 5); the map
//! (`baylee_client_core::settings_map`) says which, and in what order.

use baylee_client_core::atmosphere::Atmosphere;
use baylee_client_core::audiomix::{AudioMix, Channel};
use baylee_client_core::bugreport::{Category, CrashConsent};
use baylee_client_core::cue::Loudness;
use baylee_client_core::graphics::{
    AntiAliasing, Backdrop, BackgroundLimit, DisplayMode, Effects, FrameLimit, Preset, RestLimit,
    VSync,
};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::prefs::MotionSpeed;
use baylee_client_core::settings_map::{self, Row, Section};
use baylee_client_core::sky::SkyMode;
use baylee_client_core::tableview::{Arrangement, RingLean, VisitCamera};
use bevy::prelude::*;

use crate::lobby::{Press, SettingsPress, SharedPress};
use crate::shellkit::TextSize;
use crate::shellkit::controls::Weight;
use crate::vista::Still;

use super::View;
use super::rows::{Out, Volume};

pub(super) fn labels(lang: Lang, phrases: &[Phrase]) -> Vec<&'static str> {
    phrases.iter().map(|p| p.text(lang)).collect()
}

/// The anti-aliasing row's segments, in [`AntiAliasing::ALL`]'s order: the
/// first is a word and so a [`Phrase`], the rest are names of methods.
fn anti_aliasing_names(lang: Lang) -> [&'static str; 4] {
    [Phrase::SwitchOff.text(lang), "FXAA", "2\u{d7}", "4\u{d7}"]
}

/// Segment labels for the built arrangements.
fn arrangement_names(lang: Lang) -> Vec<String> {
    Arrangement::ALL
        .iter()
        .map(|a| {
            let phrase = if *a == Arrangement::UprightRing {
                Phrase::ArrUprightRingShort
            } else {
                a.name()
            };
            phrase.text(lang).to_string()
        })
        .collect()
}

/// Compact buttons and full selection hints, in `MusicTheme::ALL` order.
fn music_theme_names(lang: Lang) -> [(&'static str, &'static str); 17] {
    [
        (Phrase::MusicThemeSagaShort, Phrase::MusicThemeSaga),
        (Phrase::MusicThemeEmber, Phrase::MusicThemeEmber),
        (Phrase::MusicThemeGlass, Phrase::MusicThemeGlass),
        (Phrase::MusicThemeThorn, Phrase::MusicThemeThorn),
        (Phrase::MusicThemeTide, Phrase::MusicThemeTide),
        (Phrase::MusicThemeStar, Phrase::MusicThemeStar),
        (Phrase::MusicThemeVelvetShort, Phrase::MusicThemeVelvet),
        (Phrase::MusicThemeCopperShort, Phrase::MusicThemeCopper),
        (Phrase::MusicThemeJuniperShort, Phrase::MusicThemeJuniper),
        (Phrase::MusicThemeLagoonShort, Phrase::MusicThemeLagoon),
        (Phrase::MusicThemeLanternShort, Phrase::MusicThemeLantern),
        (Phrase::MusicThemeNeonShort, Phrase::MusicThemeNeon),
        (Phrase::MusicThemeCircuitShort, Phrase::MusicThemeCircuit),
        (Phrase::MusicThemeMosaicShort, Phrase::MusicThemeMosaic),
        (Phrase::MusicThemeOrbitShort, Phrase::MusicThemeOrbit),
        (Phrase::MusicThemeIronShort, Phrase::MusicThemeIron),
        (Phrase::MusicThemeRotating, Phrase::MusicThemeRotating),
    ]
    .map(|(short, full)| (short.text(lang), full.text(lang)))
}

pub(super) fn index<T: PartialEq>(all: &[T], now: &T) -> Option<usize> {
    all.iter().position(|v| v == now)
}

/// Whether the map draws `row` in this build.
fn drawn(view: &View, row: Row) -> bool {
    settings_map::offered(row, view.builds)
}

/// Graphics: the device's rows, then the account's three under a rule.
#[allow(clippy::too_many_lines)] // one section, row after row as the map lists them
pub(crate) fn graphics(out: &mut Out, view: &View) {
    let lang = out.lang;
    out.caption_rule(Phrase::SettingsWindowAndQuality.text(lang));
    let g = view.graphics;
    // The preset, with Custom shown (never pressed) once a knob differs.
    let mut names = labels(
        lang,
        &[
            Phrase::QualityLow,
            Phrase::QualityMedium,
            Phrase::QualityHigh,
            Phrase::QualityUltra,
        ],
    );
    if g.preset == Preset::Custom {
        names.push(Phrase::QualityCustom.text(lang));
    }
    let at = if g.preset == Preset::Custom {
        Some(4)
    } else {
        index(&Preset::NAMED, &g.preset)
    };
    let control = out.seg("preset", &names, at, |i| {
        Press::Settings(SettingsPress::GraphicsPreset(
            Preset::NAMED.get(i).copied().unwrap_or(Preset::Custom),
        ))
    });
    out.row(Row::Preset, control);
    if drawn(view, Row::DisplayMode) {
        let names = labels(
            lang,
            &[
                Phrase::DisplayWindowed,
                Phrase::DisplayBorderless,
                Phrase::DisplayFullscreen,
            ],
        );
        let control = out.seg(
            "display-mode",
            &names,
            index(&DisplayMode::ALL, &g.display_mode),
            |i| Press::Settings(SettingsPress::DisplayMode(DisplayMode::ALL[i])),
        );
        out.row(Row::DisplayMode, control);
        if let Some(left) = view.trial {
            let keep = out.button(
                "keep",
                Phrase::KeepIt.text(lang),
                Weight::Primary,
                Press::Settings(SettingsPress::KeepDisplay(true)),
            );
            let revert = out.button(
                "revert",
                Phrase::RevertIt.text(lang),
                Weight::Secondary,
                Press::Settings(SettingsPress::KeepDisplay(false)),
            );
            let line = out.line(
                &Phrase::KeepDisplayMode.fill(lang, &[&left.to_string()]),
                None,
                &[keep, revert],
            );
            out.commands.entity(line).insert(super::keys::TrialLine);
            out.commands.entity(out.column).add_child(line);
        }
    }
    let control = if view.builds.phone {
        out.words(Phrase::AntiAliasingLocked.text(lang), true)
    } else {
        let names = anti_aliasing_names(lang);
        out.seg(
            "anti-aliasing",
            &names,
            index(&AntiAliasing::ALL, &g.anti_aliasing),
            |i| Press::Settings(SettingsPress::AntiAliasing(AntiAliasing::ALL[i])),
        )
    };
    out.row(Row::AntiAliasing, control);
    out.caption_rule(Phrase::SettingsFramePacing.text(lang));
    if drawn(view, Row::VSync) {
        let names = [
            Phrase::SwitchOn.text(lang),
            Phrase::VSyncAdaptive.text(lang),
            Phrase::SwitchOff.text(lang),
        ];
        let control = out.seg("vsync", &names, index(&VSync::ALL, &g.vsync), |i| {
            Press::Settings(SettingsPress::VSync(VSync::ALL[i]))
        });
        out.row(Row::VSync, control);
    }
    if drawn(view, Row::FrameLimit) {
        let names = ["30", "60", "120", Phrase::Unlimited.text(lang)];
        let control = out.seg(
            "frame-limit",
            &names,
            index(&FrameLimit::ALL, &g.frame_limit),
            |i| Press::Settings(SettingsPress::FrameLimit(FrameLimit::ALL[i])),
        );
        out.row(Row::FrameLimit, control);
    }
    if drawn(view, Row::BackgroundLimit) {
        let names = ["5", "15", "30", "60"];
        let control = out.seg(
            "background-limit",
            &names,
            index(&BackgroundLimit::ALL, &g.background_limit),
            |i| Press::Settings(SettingsPress::BackgroundLimit(BackgroundLimit::ALL[i])),
        );
        out.row(Row::BackgroundLimit, control);
    }
    if drawn(view, Row::RestLimit) {
        let names = ["30", "60"];
        let control = out.seg(
            "rest-limit",
            &names,
            index(&RestLimit::ALL, &g.rest_limit),
            |i| Press::Settings(SettingsPress::RestLimit(RestLimit::ALL[i])),
        );
        out.row(Row::RestLimit, control);
    }
    let control = out.toggle(
        "show-frame-rate",
        g.show_frame_rate,
        Press::Settings(SettingsPress::ShowFrameRate),
    );
    out.row(Row::ShowFrameRate, control);
    out.caption_rule(Phrase::SettingsGameAtmosphere.text(lang));
    let names = labels(
        lang,
        &[
            Phrase::BackdropPainting,
            Phrase::BackdropDimmed,
            Phrase::BackdropPlain,
        ],
    );
    let control = out.seg(
        "backdrop",
        &names,
        index(&Backdrop::ALL, &g.backdrop),
        |i| Press::Settings(SettingsPress::Backdrop(Backdrop::ALL[i])),
    );
    out.row(Row::Backdrop, control);
    if let Some(still) = view.stands_still
        && g.backdrop != Backdrop::Plain
    {
        let why = match still {
            Still::NoDecoder => Phrase::BackdropStandsStill,
            Still::SavingData => Phrase::BackdropSavesData,
            Still::LessMotion => Phrase::BackdropLessMotion,
        };
        let why = out.words(why.text(lang), true);
        out.commands.entity(out.column).add_child(why);
    }
    let names = labels(
        lang,
        &[
            Phrase::AmbientStill,
            Phrase::AmbientSoft,
            Phrase::AmbientFull,
        ],
    );
    let control = out.seg("ambient", &names, index(&Effects::ALL, &g.effects), |i| {
        Press::Settings(SettingsPress::Ambient(Effects::ALL[i]))
    });
    out.row(Row::Ambient, control);
    // The table's shot (DESIGN-v7 D20, D21): this device's, beside the
    // other knobs that are about the screen.
    let table = view.settings.map_or_default(|s| s.table);
    let names = labels(lang, &[Phrase::LeanSteep, Phrase::LeanGentle]);
    let control = out.seg(
        "table-lean",
        &names,
        index(&RingLean::ALL, &table.lean),
        |i| Press::Settings(SettingsPress::TableLean(RingLean::ALL[i])),
    );
    out.caption_rule(Phrase::SettingsTableCamera.text(lang));
    out.row(Row::TableLean, control);
    let names = labels(
        lang,
        &[
            Phrase::VisitAuto,
            Phrase::VisitBehind,
            Phrase::VisitBehindDial,
            Phrase::VisitAcross,
        ],
    );
    let control = out.seg(
        "visit-camera",
        &names,
        index(&VisitCamera::ALL, &table.visit),
        |i| Press::Settings(SettingsPress::VisitCamera(VisitCamera::ALL[i])),
    );
    out.row(Row::VisitCamera, control);
    arrangement_rows(out, &table);
    out.caption_rule(Phrase::SettingsAccountRule.text(lang));
    let names = labels(
        lang,
        &[
            Phrase::AtmosphereOff,
            Phrase::AtmosphereSoft,
            Phrase::AtmosphereFull,
        ],
    );
    let control = out.seg(
        "atmosphere",
        &names,
        index(&Atmosphere::ALL, &view.prefs.atmosphere),
        |i| Press::Settings(SettingsPress::PickAtmosphere(Atmosphere::ALL[i])),
    );
    out.row(Row::Atmosphere, control);
    let control = out.toggle(
        "hold-still",
        view.prefs.reduce_motion,
        Press::Settings(SettingsPress::ToggleMotion),
    );
    out.row(Row::HoldStill, control);
    let control = out.seg(
        "motion-speed",
        match lang {
            Lang::De | Lang::Es | Lang::Fr | Lang::It | Lang::PtBr | Lang::Ru => {
                &["0,5×", "1×", "1,5×", "2×"]
            }
            _ => &["0.5×", "1×", "1.5×", "2×"],
        },
        index(&MotionSpeed::ALL, &view.prefs.motion_speed),
        |i| Press::Settings(SettingsPress::MotionSpeed(MotionSpeed::ALL[i])),
    );
    out.row(Row::MotionSpeed, control);
    let names = labels(lang, &[Phrase::SkyAuto, Phrase::SkyDay, Phrase::SkyNight]);
    let control = out.seg("sky", &names, index(&SkyMode::ALL, &view.prefs.sky), |i| {
        Press::Settings(SettingsPress::PickSky(SkyMode::ALL[i]))
    });
    out.row(Row::Sky, control);
}

/// The arrangement rows (DESIGN-v8 §2.4): the default as one button per
/// arrangement (an arrangement not built yet is drawn dead), *Tisch folgt
/// dem Zug*, and the per-count memory, a stepper per seat count.
#[allow(clippy::too_many_lines)] // three rows of one setting, read top to bottom
fn arrangement_rows(out: &mut Out, table: &baylee_client_core::tableview::TableView) {
    use baylee_client_core::tableview::BySeats;
    let lang = out.lang;
    // The kit's segmented control, as every other one-of-n row (4K pass,
    // 09.10.2026: eight buttons in a button's larger, bolder face stood
    // out of the section). Every arrangement is built now; the menu still
    // greys one that is not ([`Arrangement::built`]).
    debug_assert!(Arrangement::ALL.iter().all(|a| a.built()));
    let texts = arrangement_names(lang);
    let names: Vec<&str> = texts.iter().map(String::as_str).collect();
    let chosen = Arrangement::ALL
        .iter()
        .position(|a| *a == table.arrangement);
    let control = out.seg("arrangement", &names, chosen, |i| {
        Press::Settings(SettingsPress::Arrangement(Arrangement::ALL[i]))
    });
    out.block(Row::Arrangement, &[control]);
    let control = out.toggle(
        "follow-turn",
        table.follow,
        Press::Settings(SettingsPress::FollowTurn),
    );
    out.row(Row::FollowTurn, control);
    let control = out.toggle(
        "follow-control",
        table.follow_control,
        Press::Settings(SettingsPress::FollowControl),
    );
    out.row(Row::FollowControl, control);
    let mut lines = Vec::new();
    // The widest value a seat count's stepper can show: it keeps that room,
    // so its `+` never moves and its value is never cut.
    let names: Vec<&str> = Arrangement::ALL
        .iter()
        .map(|a| a.name().text(lang))
        .chain([Phrase::ArrAsDefault.text(lang)])
        .collect();
    let widest = names
        .iter()
        .copied()
        .max_by_key(|n| n.chars().count())
        .unwrap_or_default();
    for seats in BySeats::FIRST..=BySeats::LAST {
        let shown = table
            .arrangement_by_seats
            .get(seats)
            .map_or(Phrase::ArrAsDefault.text(lang), |a| a.name().text(lang));
        let n = u8::try_from(seats).unwrap_or(u8::MAX);
        let i = (seats - BySeats::FIRST) * 2;
        let stepper = crate::shellkit::controls::stepper_room(
            out.commands,
            out.kit,
            shown,
            widest,
            (
                Press::Settings(SettingsPress::ArrangementForSeats(n, -1)),
                super::rows::item("arrangement-seats", i),
            ),
            (
                Press::Settings(SettingsPress::ArrangementForSeats(n, 1)),
                super::rows::item("arrangement-seats", i + 1),
            ),
        );
        let label = out.words(&Phrase::ArrSeats.fill(lang, &[&seats.to_string()]), false);
        // The seat counts in one column, so their steppers stand in one.
        let column = out.kit.m.px(90.0);
        out.commands
            .entity(label)
            .entry::<Node>()
            .and_modify(move |mut node| node.min_width = column);
        let line = out
            .commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: out.kit.m.px(12.0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&[label, stepper])
            .id();
        lines.push(line);
    }
    out.block(Row::ArrangementBySeats, &lines);
}

/// A volume, 0 to 1, as a slider's 0 to 100.
fn percent(volume: f32) -> u8 {
    // Clamped into 0..=100 first.
    (volume.clamp(0.0, 1.0) * 100.0).round() as u8
}

/// Each event uses one fader under the combined effect level.
pub(crate) fn audio(out: &mut Out, view: &View) {
    let lang = out.lang;
    out.caption_rule(Phrase::SettingsOutput.text(lang));
    let mix = view.settings.map_or_else(AudioMix::default, |s| s.audio);
    let music = view.settings.map_or(0.5, |s| s.music.volume());
    let control = out.toggle(
        "mute-audio",
        mix.muted,
        Press::Settings(SettingsPress::MuteAudio),
    );
    out.row(Row::MuteAudio, control);
    let control = out.slider("master", percent(mix.master()), Volume::Master);
    out.row(Row::Master, control);
    let control = out.toggle(
        "mute-unfocused",
        mix.mute_in_background,
        Press::Settings(SettingsPress::MuteUnfocused),
    );
    out.row(Row::MuteUnfocused, control);
    out.caption_rule(Phrase::SettingsChannels.text(lang));
    let control = out.slider("effects", percent(mix.effects()), Volume::Effects);
    out.row(Row::Effects, control);
    for (row, id, channel) in [
        (Row::InterfaceLevel, "interface-level", Channel::Interface),
        (Row::ChatLevel, "chat-level", Channel::Chat),
        (
            Row::BattlefieldLevel,
            "battlefield-level",
            Channel::Battlefield,
        ),
        (
            Row::AtmosphereLevel,
            "atmosphere-level",
            Channel::Atmosphere,
        ),
    ] {
        let slider = out.slider(id, percent(mix.channel(channel)), Volume::Channel(channel));
        out.row(row, slider);
    }
    let control = out.toggle(
        "priority-cue",
        mix.priority_cue,
        Press::Settings(SettingsPress::PriorityCue),
    );
    out.row(Row::PriorityCue, control);
    out.caption_rule(Phrase::SettingsSoundtrack.text(lang));
    let control = out.slider("music", percent(music), Volume::Music);
    out.row(Row::Music, control);
    let control = out.toggle(
        "lower-music",
        mix.lower_music,
        Press::Settings(SettingsPress::LowerMusic),
    );
    out.row(Row::LowerMusic, control);
    music_selection(out, view);
    out.caption_rule(Phrase::SettingsAccountRule.text(lang));
    let names = labels(
        lang,
        &[Phrase::SoundOff, Phrase::SoundHalf, Phrase::SoundFull],
    );
    let all = [Loudness::Off, Loudness::Half, Loudness::Full];
    let control = out.seg(
        "table-sounds",
        &names,
        index(&all, &view.prefs.sound),
        |i| Press::Settings(SettingsPress::PickSound(all[i])),
    );
    out.row(Row::TableSounds, control);
}

/// The recorded soundtrack, fifteen suites, rotation, and the independent
/// recorded sound bank of the suites.
fn music_selection(out: &mut Out, view: &View) {
    let lang = out.lang;
    let themes = baylee_client_core::music::MusicTheme::ALL;
    let chosen = view
        .settings
        .map_or_else(baylee_client_core::music::MusicTheme::default, |s| {
            s.music.theme()
        });
    let descriptions = music_theme_names(lang);
    let names = descriptions.map(|(short, _)| short);
    let selected = index(&themes, &chosen);
    let control = out.choices("music-theme", &names, selected, |i| {
        Press::Settings(SettingsPress::PickMusicTheme(themes[i]))
    });
    // Genre belongs in prose, outside the buttons' fixed text budget.
    if let Some(at) = selected.filter(|&at| descriptions[at].0 != descriptions[at].1) {
        let hint = out.words(descriptions[at].1, true);
        out.block(Row::MusicTheme, &[control, hint]);
    } else {
        out.block(Row::MusicTheme, &[control]);
    }
    let samples = baylee_client_core::music::SampleSet::ALL;
    let chosen = view
        .settings
        .map_or_else(baylee_client_core::music::SampleSet::default, |s| {
            s.music.samples()
        });
    let names = labels(
        lang,
        &[Phrase::MusicSamplesStudio, Phrase::MusicSamplesOriginal],
    );
    let control = out.seg("music-samples", &names, index(&samples, &chosen), |i| {
        Press::Settings(SettingsPress::PickMusicSamples(samples[i]))
    });
    out.row(Row::MusicSamples, control);
}

/// Display & Interface: the language, the text size, the preview.
pub(crate) fn display(out: &mut Out, view: &View) {
    let lang = out.lang;
    let names: Vec<&str> = Lang::ALL.iter().map(|l| l.name()).collect();
    let control = if Lang::ALL.len() > 2 {
        out.choices("language", &names, index(&Lang::ALL, &lang), |i| {
            Press::Shared(SharedPress::PickLang(Lang::ALL[i]))
        })
    } else {
        out.seg("language", &names, index(&Lang::ALL, &lang), |i| {
            Press::Shared(SharedPress::PickLang(Lang::ALL[i]))
        })
    };
    out.row(Row::Language, control);
    let step = view
        .settings
        .map_or_else(TextSize::default, |s| s.text_size);
    let names = TextSize::ALL.map(TextSize::name);
    let control = out.seg("text-size", &names, index(&TextSize::ALL, &step), |i| {
        Press::Settings(SettingsPress::TextSize(TextSize::ALL[i]))
    });
    out.row(Row::TextSize, control);
    let scale = view.settings.map_or(1.0, |s| s.preview_scale);
    let shown = format!("{} %", percent(scale / 2.0) * 2);
    // Room for the widest a preview can say ("200 %"): the value never
    // breaks under itself (owner, 09.10.2026).
    let control = crate::shellkit::controls::stepper_room(
        out.commands,
        out.kit,
        &shown,
        "200 %",
        (
            Press::Settings(SettingsPress::PreviewSize(-1)),
            super::rows::item("preview-size", 0),
        ),
        (
            Press::Settings(SettingsPress::PreviewSize(1)),
            super::rows::item("preview-size", 1),
        ),
    );
    out.row(Row::PreviewSize, control);
    let on = view.settings.is_some_and(|s| s.prefer_text_view);
    let control = out.toggle("text-face", on, Press::Settings(SettingsPress::TextFace));
    out.row(Row::TextFace, control);
}

/// Account: the handle, signing out, deleting the account.
pub(crate) fn account(out: &mut Out, view: &View) {
    let lang = out.lang;
    let handle = view.state.lobby.me().map_or_default(|me| me.handle.clone());
    let copy = out.button(
        "copy-handle",
        Phrase::CopyHandle.text(lang),
        Weight::Secondary,
        Press::Settings(SettingsPress::CopyHandle),
    );
    let shown = out.words(&handle, false);
    let both = out.wrap(&[shown, copy]);
    out.row(Row::Handle, both);
    // An account of Central's ends on baylee.app, and no page can ask for it.
    if cfg!(target_arch = "wasm32") && view.state.lobby.central_bound() {
        return;
    }
    let delete = out.button(
        "delete-account",
        Phrase::DeleteAccount.text(lang),
        Weight::Danger,
        Press::Settings(SettingsPress::AskToDeleteAccount),
    );
    out.row(Row::DeleteAccount, delete);
}

/// Network & Gateway: where, which version, the way back, diagnostics.
pub(crate) fn network(out: &mut Out, view: &View) {
    let lang = out.lang;
    let state = view.state;
    let facts = if state.lobby.offline() {
        Phrase::NetworkOffline.text(lang).to_string()
    } else {
        crate::lobby::gateway_facts(state, lang)
    };
    let shown = out.words(&facts, false);
    // The gateway operator's legal notice, where it names one (`/info`
    // `impressum`): a link with the host it opens in sight.
    let shown = match crate::lobby::front::impressum_link(state).filter(|_| !state.lobby.offline())
    {
        Some((_, host)) => {
            let link = out.button(
                "impressum",
                Phrase::ImpressumAction.text(lang),
                Weight::Ghost,
                Press::Settings(SettingsPress::OpenImpressum),
            );
            let destination = out.words(&host, true);
            out.wrap(&[shown, link, destination])
        }
        None => shown,
    };
    out.row(Row::Gateway, shown);
    if !state.one_gateway() {
        let switch = out.button(
            "switch-gateway",
            Phrase::ShellSwitchGateway.text(lang),
            Weight::Secondary,
            Press::Settings(SettingsPress::SwitchGateway),
        );
        out.row(Row::SwitchGateway, switch);
    }
    let copy = out.button(
        "copy-diagnostics",
        Phrase::CopyAsText.text(lang),
        Weight::Secondary,
        Press::Settings(SettingsPress::CopyDiagnostics),
    );
    let text = out.words(&crate::lobby::diagnostics(state), true);
    let both = out.wrap(&[text, copy]);
    out.row(Row::Diagnostics, both);
    if drawn(view, Row::CardFill) {
        crate::lobby::card_fill::rows(out, view);
    }
}

/// Privacy & Data: the true list of what is kept and sent, report consent,
/// crash reports, the report form.
pub(crate) fn privacy(out: &mut Out, view: &View) {
    let lang = out.lang;
    let overview = out.words(Phrase::HelpWhatIsKept.text(lang), true);
    out.commands
        .entity(overview)
        .insert(super::rows::RowMark(Row::WhatIsKept));
    out.commands.entity(out.column).add_child(overview);
    let consent = view.settings.map_or_default(|s| s.reports.clone());
    let mut lines = Vec::new();
    for (i, category) in Category::ALL.into_iter().enumerate() {
        let toggle = crate::shellkit::controls::toggle(
            out.commands,
            out.kit,
            consent.allows(category),
            (
                Press::Settings(SettingsPress::Consent(category)),
                super::rows::item("consent", i),
            ),
        );
        let line = out.line(
            category.phrase().text(lang),
            Some(category.hint().text(lang)),
            &[toggle],
        );
        lines.push(line);
    }
    out.block(Row::ReportConsent, &lines);
    let names = labels(
        lang,
        &[Phrase::CrashAsk, Phrase::CrashSend, Phrase::CrashNever],
    );
    let all = [
        CrashConsent::Unasked,
        CrashConsent::Send,
        CrashConsent::Never,
    ];
    let control = out.seg("crash", &names, index(&all, &consent.crashes), |i| {
        Press::Settings(SettingsPress::Crash(all[i]))
    });
    out.row(Row::CrashReports, control);
    let usage = view.settings.is_none_or(|s| s.usage_count);
    let control = out.toggle(
        "usage-count",
        usage,
        Press::Settings(SettingsPress::UsageCount),
    );
    out.row(Row::UsageCount, control);
    let report = out.button(
        "report-problem",
        Phrase::ReportOpen.text(lang),
        Weight::Secondary,
        Press::Header(crate::lobby::HeaderPress::Report),
    );
    out.row(Row::ReportProblem, report);
    // The chat's own privacy (beta.8): its sheet, where a social session is.
    if view.state.chat_header.is_some() {
        let chat = out.button(
            "chat-privacy",
            Phrase::ShellChatPrivacy.text(lang),
            Weight::Secondary,
            Press::Header(crate::lobby::HeaderPress::ChatPrivacy),
        );
        out.row(Row::ChatPrivacy, chat);
    }
}

/// Language models: this machine's seat profiles, or one line where the
/// build has no seat.
pub(crate) fn models(out: &mut Out, view: &View) {
    let lang = out.lang;
    if !crate::seatpanel::DESKTOP {
        let line = out.words(Phrase::LanguageModelsElsewhere.text(lang), true);
        out.commands.entity(out.column).add_child(line);
        return;
    }
    let profiles = out.caption_rule(Phrase::RowProfiles.text(lang));
    out.commands
        .entity(profiles)
        .insert(super::rows::RowMark(Row::Profiles));
    crate::seatpanel::draw(
        out.commands,
        out.column,
        &view.state.seat,
        lang,
        out.kit.fonts,
        view.metrics,
    );
}

/// Updates (desktop builds): the updater's own controls.
pub(crate) fn updates(out: &mut Out, view: &View) {
    let lang = out.lang;
    // The updater draws its own switches (`update::controls`), the
    // `CheckAutomatically` row's among them; a settings row here as well
    // said the same words over an empty control (beta.6 QA).
    if let Some(controls) = crate::update::controls(out.commands, out.kit, view.metrics, lang) {
        out.commands.entity(out.column).add_child(controls);
    }
}

/// The section's rows.
pub(crate) fn draw(section: Section, out: &mut Out, view: &View) {
    match section {
        Section::Graphics => graphics(out, view),
        Section::Audio => audio(out, view),
        Section::Display => display(out, view),
        Section::Controls => super::bindings::controls(out, view),
        Section::Gameplay => super::gameplay::gameplay(out, view),
        Section::Account => account(out, view),
        Section::Network => network(out, view),
        Section::LanguageModels => models(out, view),
        Section::Updates => updates(out, view),
        Section::Privacy => privacy(out, view),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All options in both languages, including the letter on arrangements.
    #[test]
    fn settings_choice_labels_fit_their_unchanged_role_budgets() {
        use crate::shellkit::tokens::{BUTTON_BUDGET, CHIP_BUDGET};
        for lang in Lang::ALL {
            let german = lang == Lang::De;
            for phrase in [Phrase::ImpressumAction, Phrase::CopyHandle] {
                assert!(phrase.text(lang).chars().count() <= BUTTON_BUDGET.of(german));
            }
            let music = music_theme_names(lang);
            assert_eq!(
                music.len(),
                baylee_client_core::music::MusicTheme::ALL.len()
            );
            for (i, &(short, full)) in music.iter().enumerate() {
                assert!(
                    short.chars().count() <= BUTTON_BUDGET.of(german),
                    "{lang:?}: {short}"
                );
                assert!(full.starts_with(short), "{lang:?}: {full}");
                assert!(
                    !music[..i].iter().any(|(other, _)| *other == short),
                    "distinct suite names"
                );
            }
            for label in arrangement_names(lang).iter().map(String::as_str).chain([
                Phrase::MusicSamplesStudio.text(lang),
                Phrase::MusicSamplesOriginal.text(lang),
            ]) {
                assert!(
                    label.chars().count() <= CHIP_BUDGET.of(german),
                    "{lang:?}: {label}"
                );
            }
        }
        assert!(arrangement_names(Lang::De).iter().any(|s| s == "Aufrecht"));
        assert_eq!(Phrase::ArrUprightRing.text(Lang::De), "Aufrechter Ring");
    }

    #[test]
    fn compact_music_choices_keep_genres_and_sample_rates_in_hints() {
        for lang in Lang::ALL {
            let music = music_theme_names(lang);
            // The ten additional suites (after the recorded theme and the
            // first five) retain their genre in the displayed hint.
            for &(short, full) in &music[6..16] {
                assert!(
                    full.strip_prefix(short)
                        .is_some_and(|rest| rest.starts_with(" · "))
                );
            }
            let help = Phrase::HelpMusicSamples.text(lang);
            let (studio, original) = match lang {
                Lang::Ru => ("48 кГц", "44,1 кГц"),
                Lang::De | Lang::Fr | Lang::Es | Lang::It | Lang::PtBr => ("48 kHz", "44,1 kHz"),
                _ => ("48 kHz", "44.1 kHz"),
            };
            assert!(
                help.contains(studio) && help.contains(original),
                "{lang:?}: {help}"
            );
        }
    }

    /// The row's first segment is a word, and words are `Phrase`s: it read
    /// "Off" in a German Grafik section beside the `VSync` row's "aus"
    /// (beta.6 QA).
    #[test]
    fn the_anti_aliasing_segments_speak_the_interface_language() {
        for lang in [Lang::En, Lang::De] {
            assert_eq!(
                anti_aliasing_names(lang)[0],
                Phrase::SwitchOff.text(lang),
                "{lang:?}"
            );
        }
        assert_eq!(anti_aliasing_names(Lang::De).len(), AntiAliasing::ALL.len());
    }
}
