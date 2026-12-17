//! One orchestra follows the player through the whole app. The conductor
//! (`client-core::music::direct`, a pure function of the screen and the
//! `PlayerView`) changes future notes; the audio player never restarts at a
//! screen change. Important gameplay cues can briefly lower the music
//! independently of the user's volume. The recorded soundtrack (the default
//! theme) plays inside the same stream, decoded on a worker thread, so the
//! volume, the mute, the pause and the duck reach it unchanged.
use crate::standalone::opening::FirstPaint;
use crate::ui_button::UiButton;
use crate::{Duel, DuelPhase, lobby::LobbyState, settings::ClientSettings};
use baylee_client_core::lobby::Screen;
use baylee_client_core::music::{self, Ending, Memory, Place, ScoreControl, ScoreRequest, Tune};
use bevy::audio::{
    AddAudioSource, AudioPlayer, AudioPlugin, AudioSink, AudioSinkPlayback, ChannelCount,
    Decodable, PlaybackSettings, Sample, SampleRate, Source, Volume,
};
use bevy::prelude::*;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

/// A shared conductor, held by the continuously playing audio asset.
#[derive(Asset, TypePath, Clone, Debug, Default)]
pub struct LobbyTune(Arc<ScoreControl>);
/// A [`Tune`] as rodio pulls it.
pub struct Stream(Tune);

impl Iterator for Stream {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        self.0.next()
    }
}

impl Source for Stream {
    /// Never changes: the same rate and channels for as long as it plays.
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::new(music::CHANNELS).unwrap_or(ChannelCount::MIN)
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(music::RATE).unwrap_or(SampleRate::MIN)
    }

    /// Endless: the loop plays on until the player is let go.
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

impl Decodable for LobbyTune {
    type Decoder = Stream;
    fn decoder(&self) -> Stream {
        // The recorded soundtrack decodes on a worker of its own; the audio
        // thread only takes its frames (`Tune::streaming`).
        Stream(Tune::streaming(self.0.clone()))
    }
}
#[derive(Resource)]
struct Conductor {
    handle: Handle<LobbyTune>,
    control: Arc<ScoreControl>,
}
#[derive(Component)]
struct Playing {
    gain: f32,
}

/// The last request the conductor sent, which `/state` reports as `score`
/// (dev-control): what the drivers decided, beside what a player hears.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Heard(pub ScoreRequest);

/// Adventure uses the same stream and controls as the lobby and table.
/// The desktop world supplies the relative level of audible speech (0 to 1).
#[derive(Resource, Clone, Copy, Default, PartialEq)]
pub(crate) struct AdventureMix {
    pub place: Option<Place>,
    pub speech: f32,
}

/// Temporary dev-control audition; removing it restores the game director.
#[cfg(feature = "dev-control")]
#[derive(Resource)]
pub(crate) struct Audition(pub ScoreRequest);

pub use crate::sound::Duck;

#[derive(Resource)]
struct Installed;

/// Warming the sample banks includes resampling the instruments. On desktop
/// this can overlap renderer setup. Keep it off both the UI and audio threads.
#[derive(Resource, Clone, Default)]
struct Instruments(Arc<AtomicBool>);

impl Instruments {
    fn prepare(&self) {
        music::prepare();
        self.0.store(true, Ordering::Release);
    }

    fn start() -> Self {
        let instruments = Self::default();
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        {
            let worker = instruments.clone();
            match std::thread::Builder::new()
                .name("baylee-orchestra".into())
                .spawn(move || worker.prepare())
            {
                Ok(_) => return instruments,
                Err(error) => warn!("Preparing the orchestra on the main thread: {error}"),
            }
        }
        instruments.prepare();
        instruments
    }
}

fn ready(paint: Option<Res<FirstPaint>>, instruments: Res<Instruments>) -> bool {
    paint.is_none() && instruments.0.load(Ordering::Acquire)
}

/// Install the orchestra and the screen-independent quick-settings controls.
pub fn install(app: &mut App) {
    if app.world().contains_resource::<Installed>() {
        return;
    }
    app.insert_resource(Installed)
        .init_resource::<Heard>()
        .init_resource::<Duck>();
    app.add_systems(Update, show_level)
        .add_observer(fill_the_menu);
    if !app.is_plugin_added::<AudioPlugin>() {
        return;
    }
    app.insert_resource(Instruments::start());
    let control = Arc::new(ScoreControl::default());
    app.add_audio_source::<LobbyTune>();
    let handle = app
        .world_mut()
        .resource_mut::<Assets<LobbyTune>>()
        .add(LobbyTune(control.clone()));
    app.insert_resource(Conductor { handle, control })
        .add_systems(
            Update,
            perform.after(crate::sound::play_the_cues).run_if(ready),
        )
        .add_systems(
            PostUpdate,
            (navigation, crate::settingsui::keys::preview_channel),
        );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Hub(crate::lobby::Hub),
    Editor,
    Settings(baylee_client_core::settings_map::Section),
    Other,
}

/// Follow real navigation, never hover, typing or rebuilding the UI. Ignore
/// startup, connection changes, replays and entering or leaving a game.
fn navigation(
    state: Option<Res<LobbyState>>,
    mut last: Local<Option<Page>>,
    mut effects: crate::sound::Effects,
) {
    let Some(state) = state.filter(DetectChanges::is_changed) else {
        return;
    };
    let page = if state.settings_open() {
        Page::Settings(state.settings_section())
    } else {
        match state.lobby.screen() {
            Screen::Table => Page::Hub(state.hub),
            Screen::Build => Page::Editor,
            _ => Page::Other,
        }
    };
    let Some(before) = last.replace(page) else {
        return;
    };
    if before == page {
        return;
    }
    match (before, page) {
        (Page::Settings(_), Page::Settings(_)) | (Page::Hub(_), Page::Hub(_)) => {
            effects.navigate(false);
        }
        (Page::Settings(_), _)
        | (_, Page::Settings(_))
        | (Page::Editor, Page::Hub(_))
        | (Page::Hub(_), Page::Editor) => effects.navigate(true),
        _ => {}
    }
}

/// Whether the player has already stepped past the front-door sign-in into the
/// lobby interior (`Vista::Interior` — Tavern Bard background and lobby chrome),
/// matching `lobby::front::show_scene`: Central sign-in is active
/// (`central_ready()`) or offline play was entered, even while `Screen::SignIn`
/// still presents the Gateway Hub before a gateway is selected.
fn lobby_entered(lobby: Option<&LobbyState>) -> bool {
    lobby.is_some_and(|state| state.central_ready() || state.lobby.offline())
}

/// Where the player is, as the score's drivers read it: a duel's phase
/// first, else the lobby's screen. Once authenticated at Central or offline,
/// `Screen::SignIn` (the Gateway Hub) is already inside `Place::Lobby` where
/// the Tavern Bard background begins. Sitting down (`Screen::Seated`), preparing
/// a table (`DuelPhase::Opening`), or waiting for the `arrival::Journey`
/// loading cover to clear on `DuelPhase::Playing` all hold `Place::Opening`
/// so table music begins only after the loading screen finishes. A Tower
/// run's own screens (`LobbyState::in_tower_run`) are `Place::Tower`; a duel
/// inside the run is a table like any other.
fn place(
    phase: DuelPhase,
    screen: Option<&Screen>,
    entered_lobby: bool,
    journey_active: bool,
    tower_run: bool,
) -> Place {
    match phase {
        DuelPhase::Opening => Place::Opening,
        DuelPhase::Playing if journey_active => Place::Opening,
        DuelPhase::Playing => Place::Table,
        DuelPhase::Finished => Place::Finished,
        DuelPhase::Closed => match screen {
            Some(Screen::SignIn { .. }) if entered_lobby => Place::Lobby,
            None | Some(Screen::SignIn { .. }) => Place::FrontDoor,
            Some(Screen::Build) => Place::Build,
            Some(Screen::Seated(_)) => Place::Opening,
            Some(Screen::Table) if tower_run => Place::Tower,
            Some(Screen::Table | Screen::Replay(_)) => Place::Lobby,
        },
    }
}

/// The request for this frame: the duel's view and result, through the pure
/// drivers in client-core — the same for a hosted game and a `LocalHost`
/// game, which fill `Duel::view` alike.
#[allow(clippy::too_many_arguments)] // pure score driver inputs including post-login lobby state
fn direction(
    phase: DuelPhase,
    screen: Option<&Screen>,
    entered_lobby: bool,
    journey_active: bool,
    duel: Option<&Duel>,
    theme: music::MusicTheme,
    memory: &mut Memory,
    dt: f32,
    tower_run: bool,
) -> ScoreRequest {
    let view = duel.and_then(|duel| duel.view.as_ref());
    let ending = duel.and_then(|duel| {
        let result = duel.ending()?;
        let view = duel.view.as_ref()?;
        Some(Ending::of(
            baylee_client_core::interaction::outcome(result, view.seat, duel.my_team()).won(),
        ))
    });
    music::direct(
        place(phase, screen, entered_lobby, journey_active, tower_run),
        view,
        ending,
        theme,
        memory,
        dt,
    )
}

#[allow(clippy::too_many_arguments)] // Bevy system: conductor, screen, arrival cover, game, settings and persistent player
fn perform(
    mut commands: Commands,
    time: Res<Time<Real>>,
    conductor: Res<Conductor>,
    phase: Option<Res<State<DuelPhase>>>,
    journey: Option<Res<crate::arrival::Journey>>,
    duel: Option<Res<Duel>>,
    lobby: Option<Res<LobbyState>>,
    settings: Option<Res<ClientSettings>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut players: Query<(&mut Playing, Option<&mut AudioSink>)>,
    mut heard: ResMut<Heard>,
    mut duck: ResMut<Duck>,
    mut memory: Local<Option<Memory>>,
    adventure: Option<Res<AdventureMix>>,
    #[cfg(feature = "dev-control")] audition: Option<Res<Audition>>,
) {
    let dt = time.delta_secs();
    // "Rotating" starts somewhere new each run of the client.
    let memory = memory.get_or_insert_with(|| Memory::seeded(seed()));
    let theme = settings
        .as_ref()
        .map_or_else(music::MusicTheme::default, |s| s.music.theme());
    let entered_lobby = lobby_entered(lobby.as_deref());
    let journey_active = journey
        .as_deref()
        .is_some_and(crate::arrival::Journey::active);
    let phase = phase.map_or(DuelPhase::Closed, |p| *p.get());
    let screen = lobby.as_deref().map(|lobby| lobby.lobby.screen());
    let adventure = adventure
        .filter(|_| phase == DuelPhase::Closed && !matches!(screen, Some(Screen::Seated(_))));
    let mut request = if let Some(place) = adventure.as_ref().and_then(|mix| mix.place) {
        music::direct(place, None, None, theme, memory, dt)
    } else {
        direction(
            phase,
            screen,
            entered_lobby,
            journey_active,
            duel.as_deref(),
            theme,
            memory,
            dt,
            lobby.as_deref().is_some_and(LobbyState::in_tower_run),
        )
    };
    request.samples = settings
        .as_ref()
        .map_or_else(music::SampleSet::default, |s| s.music.samples());
    #[cfg(feature = "dev-control")]
    let request = audition.as_ref().map_or(request, |preview| preview.0);
    conductor.control.set(request);
    if heard.0 != request {
        heard.0 = request;
    }
    let duck = duck.advance(dt);
    let focused = crate::quality::focused(&windows);
    // Let the same gain envelope ease into and out of a spoken line.
    let speech_gain = adventure.map_or(1.0, |mix| 1.0 - 0.55 * mix.speech);
    let target = speech_gain
        * settings.map_or_else(
            || music::MusicLevel::default().gain(),
            |s| s.music.gain() * s.audio.master_gain(focused),
        );
    let mut any = false;
    for (mut playing, sink) in &mut players {
        any = true;
        playing.gain += (target - playing.gain) * (1.0 - (-dt / 0.10).exp());
        if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(playing.gain * duck));
            // A silent orchestra stops being rendered: a paused sink stops
            // pulling the score, where one at volume 0 still synthesised
            // every voice on the audio thread (`docs/perf-baseline.md`,
            // 08.10.2026). It resumes where it stood.
            match (sounding(target, playing.gain), sink.is_paused()) {
                (false, false) => sink.pause(),
                (true, true) => sink.play(),
                _ => {}
            }
        }
    }
    if !any {
        info!(
            "orchestra player created at zero gain after {:?}",
            time.elapsed()
        );
        commands.spawn((
            AudioPlayer(conductor.handle.clone()),
            PlaybackSettings::ONCE.with_volume(Volume::Linear(0.0)),
            Playing { gain: 0.0 },
        ));
    }
}

/// Where the rotating theme starts: the clock's seconds, so two runs of the
/// client rarely start alike (`web_time`: the browser has no `SystemTime`).
fn seed() -> u8 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |since| (since.as_secs() % 5) as u8)
}

/// Below this gain the music is inaudible: a sink that has faded to it and
/// is asked for nothing louder is paused.
const SILENT_GAIN: f32 = 1e-4;

/// Whether the orchestra has to be rendered: it is asked to be heard, or
/// it is still fading out.
fn sounding(target: f32, gain: f32) -> bool {
    target > 0.0 || gain > SILENT_GAIN
}

#[derive(Component, Clone, Copy, Debug)]
pub(crate) enum MusicAction {
    Toggle,
    Adjust(i8),
}
#[derive(Component)]
struct MusicReadout;
#[derive(Component)]
struct MusicSwitch;

/// Fills the game menu's music row ([`crate::hud::MusicSlot`]) the moment
/// the menu draws it, at the menu's own sizes.
fn fill_the_menu(
    add: On<Add<crate::hud::MusicSlot>>,
    mut commands: Commands,
    fonts: Option<Res<crate::hud::UiFonts>>,
    settings: Option<Res<ClientSettings>>,
) {
    let Some(fonts) = fonts else {
        return;
    };
    let lang = settings.map_or(baylee_client_core::i18n::Lang::En, |s| {
        baylee_client_core::i18n::Lang::of(&s.lang)
    });
    let (text, small, tap, pad, gap) = crate::hud::menu_sizes();
    let metrics = crate::lobby::Metrics {
        frame: crate::lobby::Frame::Compact,
        text,
        head: text,
        small,
        tap,
        pad,
        gap,
    };
    controls_on(&mut commands, add.entity, &fonts, metrics, lang);
}

/// The music's accessible controls (on and off, and the level), built on
/// `root`.
fn controls_on(
    commands: &mut Commands,
    root: Entity,
    fonts: &crate::hud::UiFonts,
    metrics: crate::lobby::Metrics,
    lang: baylee_client_core::i18n::Lang,
) {
    use crate::hud::{palette, tf};
    use baylee_client_core::i18n::Phrase;
    use bevy::ui::{percent, px};
    commands.entity(root).insert((
        Node {
            width: percent(100),
            max_width: px(320),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            ..default()
        },
        Pickable::IGNORE,
    ));
    let toggle = control_button(
        commands,
        fonts,
        metrics,
        Phrase::MusicPlaying.text(lang),
        MusicAction::Toggle,
    );
    commands.entity(toggle).with_children(|parent| {
        parent.spawn((
            Text::new("\u{f001}"),
            crate::hud::icon_tf(fonts, metrics.small),
            TextColor(palette::DOCK_INK),
            Pickable::IGNORE,
        ));
        parent.spawn((
            Text::new(Phrase::MusicPlaying.text(lang)),
            tf(fonts, metrics.text),
            TextColor(palette::INK),
            MusicSwitch,
            Pickable::IGNORE,
        ));
    });
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(6),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let down = control_button(commands, fonts, metrics, "−", MusicAction::Adjust(-1));
    let up = control_button(commands, fonts, metrics, "+", MusicAction::Adjust(1));
    let label = commands
        .spawn((
            Text::new("50 %"),
            tf(fonts, metrics.text),
            TextColor(palette::INK),
            MusicReadout,
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_children(&[down, label, up]);
    commands.entity(root).add_children(&[toggle, row]);
}
fn control_button(
    commands: &mut Commands,
    fonts: &crate::hud::UiFonts,
    metrics: crate::lobby::Metrics,
    label: &str,
    action: MusicAction,
) -> Entity {
    let id = crate::lobby::button(
        commands,
        fonts,
        metrics,
        if matches!(action, MusicAction::Toggle) {
            ""
        } else {
            label
        },
        crate::lobby::Press::Shared(crate::lobby::SharedPress::PickerNothing),
        crate::hud::palette::PANEL,
        true,
    );
    commands
        .entity(id)
        .entry::<Node>()
        .and_modify(move |mut node| node.min_width = bevy::ui::px(metrics.tap));
    commands
        .entity(id)
        .remove::<crate::lobby::Press>()
        .insert((UiButton, crate::shellkit::sheen::Sheen, action))
        .observe(
            |mut click: On<PointerClick>,
             actions: Query<&MusicAction>,
             mut settings: ResMut<ClientSettings>| {
                let Ok(action) = actions.get(click.entity) else {
                    return;
                };
                click.propagate(false);
                match action {
                    MusicAction::Toggle => settings.music.toggle(),
                    MusicAction::Adjust(step) => {
                        let volume = settings.music.volume() + f32::from(*step) * 0.1;
                        settings.music.set_volume(volume);
                        if *step > 0 {
                            settings.music.set_muted(false);
                        }
                    }
                }
                settings.save();
            },
        );
    id
}
#[allow(clippy::type_complexity)] // two marker types share a text update query
fn show_level(
    settings: Option<Res<ClientSettings>>,
    mut labels: Query<
        (&mut Text, Has<MusicReadout>, Has<MusicSwitch>),
        Or<(With<MusicReadout>, With<MusicSwitch>)>,
    >,
) {
    use baylee_client_core::i18n::{Lang, Phrase};
    let Some(settings) = settings else {
        return;
    };
    let lang = Lang::of(&settings.lang);
    for (mut text, volume, switch) in &mut labels {
        let value = if volume {
            format!("{:.0} %", settings.music.volume() * 100.0)
        } else if switch {
            if settings.music.gain() > 0.0 {
                Phrase::MusicPlaying
            } else {
                Phrase::MusicSilent
            }
            .text(lang)
            .to_owned()
        } else {
            continue;
        };
        if **text != value {
            **text = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game menu's music row is filled the moment the menu draws it:
    /// the switch and the level, at the menu's own sizes.
    #[test]
    fn the_game_menus_music_row_is_filled_where_it_is_drawn() {
        let mut app = App::new();
        app.insert_resource(crate::hud::UiFonts::default());
        install(&mut app);
        let slot = app
            .world_mut()
            .spawn((crate::hud::MusicSlot, Node::default()))
            .id();
        app.update();
        let mut switches = app
            .world_mut()
            .query_filtered::<Entity, With<MusicSwitch>>();
        let switch = switches.single(app.world()).expect("the music's switch");
        let mut at = switch;
        while let Some(parent) = app.world().get::<ChildOf>(at).map(ChildOf::parent) {
            at = parent;
        }
        assert_eq!(at, slot, "the switch stands in the menu's row");
        assert_eq!(
            app.world().get::<Node>(slot).expect("a node").max_width,
            bevy::ui::px(320)
        );
    }
    #[test]
    fn the_orchestra_needs_both_a_visible_frame_and_ready_instruments() {
        for picture_first in [true, false] {
            let mut app = App::new();
            let instruments = Instruments::default();
            app.add_plugins(MinimalPlugins)
                .insert_resource(Conductor {
                    handle: Handle::default(),
                    control: Arc::new(ScoreControl::default()),
                })
                .init_resource::<Heard>()
                .init_resource::<Duck>()
                .init_resource::<FirstPaint>()
                .insert_resource(instruments.clone())
                .add_systems(Update, perform.run_if(ready));
            let mut players = app.world_mut().query::<&Playing>();
            app.update();
            assert!(players.iter(app.world()).next().is_none());
            for picture in [picture_first, !picture_first] {
                assert!(players.iter(app.world()).next().is_none());
                if picture {
                    app.world_mut().remove_resource::<FirstPaint>();
                } else {
                    instruments.0.store(true, Ordering::Release);
                }
                app.update();
            }
            assert!(players.single(app.world()).unwrap().gain.abs() < f32::EPSILON);
            app.update();
            assert!(players.single(app.world()).is_ok());
        }
    }

    #[test]
    fn one_player_survives_tables_endings_and_mute() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<DuelPhase>()
            .insert_resource(ClientSettings::default())
            .insert_resource(Conductor {
                handle: Handle::default(),
                control: Arc::new(ScoreControl::default()),
            })
            .init_resource::<Heard>()
            .init_resource::<Duck>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(100),
            ))
            .add_systems(Update, perform);
        app.update();
        let entity = app
            .world_mut()
            .query_filtered::<Entity, With<Playing>>()
            .single(app.world())
            .unwrap();
        for phase in [
            DuelPhase::Opening,
            DuelPhase::Playing,
            DuelPhase::Finished,
            DuelPhase::Closed,
        ] {
            app.world_mut()
                .resource_mut::<NextState<DuelPhase>>()
                .set(phase);
            for _ in 0..20 {
                app.update();
            }
            assert_eq!(
                app.world_mut()
                    .query_filtered::<Entity, With<Playing>>()
                    .single(app.world())
                    .unwrap(),
                entity
            );
        }
        app.world_mut()
            .resource_mut::<ClientSettings>()
            .music
            .set_muted(true);
        for _ in 0..20 {
            app.update();
        }
        let faded = app.world().get::<Playing>(entity).unwrap().gain;
        assert!(faded < 0.0001);
        assert!(
            !sounding(0.0, faded),
            "a muted orchestra that has faded out is paused, not rendered at volume 0"
        );
        app.world_mut()
            .resource_mut::<ClientSettings>()
            .music
            .set_muted(false);
        for _ in 0..20 {
            app.update();
        }
        assert!(app.world().get::<Playing>(entity).unwrap().gain > 0.24);
        // The theme is a setting: changed, the very next request carries it,
        // and the one player plays on (the score takes it at the next musical pulse).
        for theme in music::MusicTheme::ALL {
            app.world_mut()
                .resource_mut::<ClientSettings>()
                .music
                .set_theme(theme);
            app.update();
            let heard = app.world().resource::<Heard>().0.theme;
            if !matches!(theme, music::MusicTheme::Rotating | music::MusicTheme::Saga) {
                assert_eq!(heard, theme.pick(0), "{theme:?}");
            }
            assert_eq!(
                app.world_mut()
                    .query_filtered::<Entity, With<Playing>>()
                    .single(app.world())
                    .unwrap(),
                entity,
                "no restart for a theme"
            );
        }
    }
    /// Muting fades out first and pauses once silent; any gain asked for,
    /// however small, renders again.
    #[test]
    fn the_orchestra_is_rendered_only_while_it_can_be_heard() {
        assert!(sounding(0.5, 0.0), "unmuted: rendered from the first frame");
        assert!(sounding(0.0, 0.2), "muted but still fading out");
        assert!(!sounding(0.0, SILENT_GAIN * 0.5), "faded out: paused");
        assert!(!sounding(0.0, 0.0));
        assert!(sounding(0.01, 0.0), "a quiet volume is still a volume");
    }

    /// The screens and the phases name their places: a duel's phase wins
    /// over the lobby's screen, Lobby music starts immediately once Central
    /// login or offline mode opens the Lobby interior (even before gateway
    /// selection), and table music waits until the loading cover finishes.
    #[test]
    fn the_screens_and_phases_are_places() {
        let sign_in = Screen::SignIn { registering: false };
        assert_eq!(
            place(DuelPhase::Closed, None, false, false, false),
            Place::FrontDoor
        );
        assert_eq!(
            place(DuelPhase::Closed, None, false, true, false),
            Place::FrontDoor
        );
        assert_eq!(
            place(DuelPhase::Closed, Some(&sign_in), false, false, false),
            Place::FrontDoor,
            "before Central login or offline play, SignIn stays at FrontDoor"
        );
        assert_eq!(
            place(DuelPhase::Closed, Some(&sign_in), true, false, false),
            Place::Lobby,
            "immediately after Central login, Gateway Hub on SignIn plays Lobby music"
        );
        assert_eq!(
            place(DuelPhase::Closed, Some(&Screen::Table), false, false, false),
            Place::Lobby
        );
        assert_eq!(
            place(DuelPhase::Closed, Some(&Screen::Build), false, false, false),
            Place::Build
        );
        assert_eq!(
            place(DuelPhase::Opening, Some(&Screen::Build), true, false, false),
            Place::Opening
        );
        assert_eq!(
            place(DuelPhase::Playing, None, true, true, false),
            Place::Opening,
            "table music stays hushed while arrival loading cover is still active"
        );
        assert_eq!(
            place(DuelPhase::Playing, None, true, false, false),
            Place::Table
        );
        assert_eq!(
            place(DuelPhase::Finished, None, true, false, false),
            Place::Finished
        );
        // A Tower run's screens are the Tower; its duel is a table, its
        // loading an opening, and the builder stays the builder.
        assert_eq!(
            place(DuelPhase::Closed, Some(&Screen::Table), true, false, true),
            Place::Tower
        );
        assert_eq!(
            place(DuelPhase::Playing, Some(&Screen::Table), true, false, true),
            Place::Table
        );
        assert_eq!(
            place(DuelPhase::Opening, Some(&Screen::Table), true, false, true),
            Place::Opening
        );
        assert_eq!(
            place(DuelPhase::Closed, Some(&Screen::Build), true, false, true),
            Place::Build
        );
    }

    /// The Tower's scene plays the Tower's bed with the recorded theme and,
    /// with any synthesised theme, exactly what the lobby plays.
    #[test]
    fn the_tower_keeps_the_lobby_music_with_a_synth_theme() {
        use baylee_client_core::music::{Movement, Scene};
        let tower = |theme| {
            direction(
                DuelPhase::Closed,
                Some(&Screen::Table),
                true,
                false,
                None,
                theme,
                &mut Memory::default(),
                0.05,
                true,
            )
        };
        let saga = tower(music::MusicTheme::Saga);
        assert_eq!(saga.scene, Scene::Tower);
        assert_eq!(saga.recorded, music::RECORDED);
        for theme in music::MusicTheme::ALL {
            if theme.recorded() {
                continue;
            }
            let request = tower(theme);
            assert!(!request.recorded);
            let control = Arc::new(ScoreControl::default());
            control.set(request);
            let mut tune = Tune::with_control(control);
            let mut buf = vec![[0.0_f32; 2]; music::RATE as usize / 4];
            tune.render(&mut buf);
            assert_eq!(tune.position().movement, Movement::Lobby, "{theme:?}");
        }
    }

    #[test]
    fn lobby_music_starts_immediately_after_login_before_gateway_selection() {
        use baylee_client_core::music::{Movement, Scene};
        let sign_in = Screen::SignIn { registering: false };
        let mut memory = Memory::default();
        let control = Arc::new(ScoreControl::default());
        let mut tune = Tune::with_control(control.clone());
        let mut buf = vec![[0.0_f32; 2]; music::RATE as usize / 2];

        // 1. Unauthenticated FrontDoor (`Screen::SignIn`, `!central_ready && !offline`):
        let state = LobbyState::from_settings(ClientSettings::default());
        assert!(matches!(state.lobby.screen(), Screen::SignIn { .. }));
        assert!(!lobby_entered(Some(&state)));
        let req_login = direction(
            DuelPhase::Closed,
            Some(&sign_in),
            lobby_entered(Some(&state)),
            false,
            None,
            music::MusicTheme::Ember,
            &mut memory,
            0.05,
            false,
        );
        assert_eq!(req_login.scene, Scene::FrontDoor);
        control.set(req_login);
        tune.render(&mut buf);
        assert_eq!(tune.position().movement, Movement::Title);

        // 2. Immediately after Central login (`central_ready() == true`), while STILL on
        //    `Screen::SignIn` (Gateway Hub, before gateway selection), Lobby music starts!
        let req_post_login = direction(
            DuelPhase::Closed,
            Some(&sign_in),
            true,
            false,
            None,
            music::MusicTheme::Ember,
            &mut memory,
            0.05,
            false,
        );
        assert_eq!(req_post_login.scene, Scene::Lobby);
        control.set(req_post_login);
        tune.render(&mut buf);
        assert_eq!(tune.position().movement, Movement::Lobby);

        // 3. Selecting a gateway (`Screen::SignIn` -> `Screen::Table`) continues Lobby seamlessly.
        let req_gateway_chosen = direction(
            DuelPhase::Closed,
            Some(&Screen::Table),
            true,
            false,
            None,
            music::MusicTheme::Ember,
            &mut memory,
            0.05,
            false,
        );
        assert_eq!(req_gateway_chosen.scene, Scene::Lobby);
        control.set(req_gateway_chosen);
        tune.render(&mut buf);
        assert_eq!(tune.position().movement, Movement::Lobby);
    }

    fn music_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<DuelPhase>()
            .insert_resource(ClientSettings::default())
            .insert_resource(LobbyState::from_settings(ClientSettings::default()))
            .insert_resource(Conductor {
                handle: Handle::default(),
                control: Arc::new(ScoreControl::default()),
            })
            .init_resource::<Heard>()
            .init_resource::<Duck>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(50),
            ))
            .add_systems(Update, perform);
        app
    }

    #[test]
    fn perform_switches_to_lobby_music_on_central_login_and_offline_mode() {
        use baylee_client_core::music::Scene;
        let mut app = music_app();
        app.update();
        assert_eq!(app.world().resource::<Heard>().0.scene, Scene::FrontDoor);

        #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
        {
            let mut st = app.world_mut().resource_mut::<LobbyState>();
            crate::lobby::central::demo_central_lobby(&mut st);
            assert!(matches!(st.lobby.screen(), Screen::SignIn { .. }));
            assert!(st.central_ready());
            assert!(!st.lobby.gateway_chosen());
            app.update();
            assert_eq!(
                app.world().resource::<Heard>().0.scene,
                Scene::Lobby,
                "Central login starts Lobby music immediately before gateway selection"
            );
        }

        app.world_mut()
            .resource_mut::<LobbyState>()
            .lobby
            .play_offline();
        app.update();
        assert_eq!(app.world().resource::<Heard>().0.scene, Scene::Lobby);
    }

    #[test]
    fn regional_music_obeys_the_same_master_slider_mute_and_theme() {
        use baylee_client_core::music::{Movement, MusicTheme, Scene};
        let mut app = music_app();
        app.insert_resource(AdventureMix {
            place: Some(Place::Gorge),
            speech: 0.0,
        });
        {
            let mut settings = app.world_mut().resource_mut::<ClientSettings>();
            settings.audio.set_master(0.5);
            settings.music.set_volume(0.5);
            settings.music.set_theme(MusicTheme::Saga);
        }
        let settle = |app: &mut App| {
            for _ in 0..24 {
                app.update();
            }
            app.world_mut()
                .query::<&Playing>()
                .single(app.world())
                .unwrap()
                .gain
        };
        assert!((settle(&mut app) - 0.0625).abs() < SILENT_GAIN);
        let control = app.world().resource::<Conductor>().control.clone();
        assert_eq!(control.get().scene, Scene::Gorge);
        assert_eq!(control.get().recorded, music::RECORDED);
        app.world_mut()
            .resource_mut::<ClientSettings>()
            .music
            .toggle();
        app.world_mut().resource_mut::<AdventureMix>().place = Some(Place::Bloom);
        assert!(settle(&mut app) < SILENT_GAIN);
        assert_eq!(control.get().scene, Scene::Bloom);
        {
            let mut settings = app.world_mut().resource_mut::<ClientSettings>();
            settings.music.toggle();
            settings.music.set_theme(MusicTheme::Glass);
        }
        assert!((settle(&mut app) - 0.0625).abs() < SILENT_GAIN);
        assert!(!control.get().recorded);
        assert_eq!(control.get().theme, music::Theme::Glass);
        assert_eq!(
            Tune::with_control(control).position().movement,
            Movement::Lobby
        );
    }

    #[test]
    fn adventure_hands_the_same_player_to_a_duel_and_back_to_the_lobby() {
        use baylee_client_core::music::Scene;
        let mut app = music_app();
        app.world_mut()
            .resource_mut::<LobbyState>()
            .lobby
            .play_offline();
        app.insert_resource(AdventureMix {
            place: Some(Place::Adventure),
            speech: 0.0,
        });
        app.update();
        assert_eq!(app.world().resource::<Heard>().0.scene, Scene::Adventure);
        for (place, scene) in [
            (Place::Whisperwood, Scene::Whisperwood),
            (Place::EchoVault, Scene::EchoVault),
            (Place::Summit, Scene::Summit),
        ] {
            app.world_mut().resource_mut::<AdventureMix>().place = Some(place);
            app.update();
            assert_eq!(app.world().resource::<Heard>().0.scene, scene);
        }
        for (phase, scene) in [
            (DuelPhase::Opening, Scene::Opening),
            (DuelPhase::Playing, Scene::Table),
            (DuelPhase::Closed, Scene::Summit),
        ] {
            app.world_mut()
                .resource_mut::<NextState<DuelPhase>>()
                .set(phase);
            app.update();
            assert_eq!(app.world().resource::<Heard>().0.scene, scene);
        }
        app.world_mut().remove_resource::<AdventureMix>();
        app.update();
        assert_eq!(app.world().resource::<Heard>().0.scene, Scene::Lobby);
        let world = app.world_mut();
        assert_eq!(world.query::<&Playing>().iter(world).count(), 1);
    }

    #[test]
    fn table_music_starts_only_after_the_loading_screen_clears() {
        use baylee_client_core::{
            music::{Movement, Scene},
            test_support::ViewBuilder,
        };
        let mut memory = Memory::default();
        let control = Arc::new(ScoreControl::default());
        let mut tune = Tune::with_control(control.clone());
        let mut buf = vec![[0.0_f32; 2]; music::RATE as usize / 2];

        // 1. Lobby before sitting down: Lobby guitar suite plays.
        let req_lobby = direction(
            DuelPhase::Closed,
            Some(&Screen::Table),
            true,
            false,
            None,
            music::MusicTheme::Ember,
            &mut memory,
            0.05,
            false,
        );
        assert_eq!(req_lobby.scene, Scene::Lobby);
        control.set(req_lobby);
        tune.render(&mut buf);
        assert_eq!(tune.position().movement, Movement::Lobby);
        assert!(!tune.in_opening_hush());

        // 2. DuelPhase::Opening and DuelPhase::Playing while arrival::Journey is still active:
        //    must stay in Scene::Opening hush and NEVER start Movement::Standard!
        let duel = Duel {
            view: Some(ViewBuilder::new(2).build()),
            ..Default::default()
        };
        for (phase, cover_active) in [(DuelPhase::Opening, true), (DuelPhase::Playing, true)] {
            let req = direction(
                phase,
                Some(&Screen::Table),
                true,
                cover_active,
                Some(&duel),
                music::MusicTheme::Ember,
                &mut memory,
                0.05,
                false,
            );
            assert_eq!(req.scene, Scene::Opening);
            control.set(req);
            tune.render(&mut buf);
            assert!(tune.in_opening_hush());
            assert_ne!(tune.position().movement, Movement::Standard);
        }

        // 3. Loading cover finishes (`journey.active() == false` on `DuelPhase::Playing`):
        //    Table music begins cleanly at Bar 0!
        let req_table = direction(
            DuelPhase::Playing,
            Some(&Screen::Table),
            true,
            false,
            Some(&duel),
            music::MusicTheme::Ember,
            &mut memory,
            0.05,
            false,
        );
        assert_eq!(req_table.scene, Scene::Table);
        control.set(req_table);
        tune.render(&mut buf);
        assert!(!tune.in_opening_hush());
        assert_eq!(tune.position().movement, Movement::Standard);
        assert_eq!(tune.position().phrase_bar, 0);
    }

    #[test]
    fn results_choose_the_matching_ending() {
        use baylee_client_core::music::Scene;
        use baylee_client_core::{Interaction, test_support::ViewBuilder};
        use baylee_core::ids::PlayerId;
        use baylee_engine::{
            choice::Pending,
            win::{EndReason, GameResult, Victor},
        };
        for (winner, expected) in [
            (Some(Victor::Player(PlayerId::new(0))), Scene::Victory),
            (Some(Victor::Player(PlayerId::new(1))), Scene::Defeat),
            (None, Scene::Draw),
        ] {
            let duel = Duel {
                view: Some(ViewBuilder::new(2).build()),
                interaction: Some(Interaction::new(
                    Pending::GameOver(GameResult {
                        winner,
                        reason: if winner.is_some() {
                            EndReason::LastPlayerStanding
                        } else {
                            EndReason::Draw
                        },
                    }),
                    PlayerId::new(0),
                )),
                ..Default::default()
            };
            let request = direction(
                DuelPhase::Finished,
                None,
                true,
                false,
                Some(&duel),
                music::MusicTheme::Thorn,
                &mut Memory::default(),
                0.1,
                false,
            );
            assert_eq!(request.scene, expected);
        }
    }

    #[test]
    fn the_stream_remains_endless_stereo() {
        let stream = LobbyTune::default().decoder();
        assert_eq!(stream.channels().get(), music::CHANNELS);
        assert_eq!(stream.sample_rate().get(), music::RATE);
        assert_eq!(stream.total_duration(), None);
    }
}
