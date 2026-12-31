//! One soundtrack follows the player through the whole app. The conductor
//! (`client-core::music::direct`, a pure function of the screen and the
//! `PlayerView`) chooses its scene; the audio player never restarts at a
//! screen change. Important gameplay cues can briefly lower the music
//! independently of the user's volume. The recordings are decoded on a worker
//! thread; the browser build plays the same files through the browser, by what
//! [`Heard`] and [`Gain`] say.
use crate::lobby::{LobbyState, home};
use crate::standalone::opening::FirstPaint;
use crate::ui_button::UiButton;
use crate::{Duel, DuelPhase, settings::ClientSettings};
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
        atomic::{AtomicU8, Ordering},
    },
    time::Duration,
};

#[cfg(target_arch = "wasm32")]
mod page;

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
        // The recordings are decoded on a worker of their own; the audio
        // thread only takes their frames (`Tune::streaming`).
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

/// What the music's amplitude is multiplied by this frame: the player's
/// levels and mutes, eased, under the duck of an important cue. The native
/// player is set to it, and so are the browser's.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Gain(pub f32);

/// How the recording that should play is coming to a browser. A native build
/// holds every one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Coming {
    /// It is there, or nothing is to play.
    There,
    /// The browser is fetching it.
    Fetched,
    /// It did not come, and is not asked for again.
    GivenUp,
}

static COMING: AtomicU8 = AtomicU8::new(if cfg!(target_arch = "wasm32") {
    Coming::Fetched as u8
} else {
    Coming::There as u8
});

/// How far the recording that should play is, which the music's row in the
/// settings says.
#[must_use]
pub fn coming() -> Coming {
    match COMING.load(Ordering::Relaxed) {
        0 => Coming::There,
        1 => Coming::Fetched,
        _ => Coming::GivenUp,
    }
}

/// The browser's player says so.
pub fn say(coming: Coming) {
    COMING.store(coming as u8, Ordering::Relaxed);
}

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

/// Install the soundtrack and the screen-independent quick-settings controls.
pub fn install(app: &mut App) {
    crate::ui_button::know::<MusicAction>(app.world_mut());
    if app.world().contains_resource::<Installed>() {
        return;
    }
    app.insert_resource(Installed)
        .init_resource::<Heard>()
        .init_resource::<Gain>()
        .init_resource::<Duck>();
    app.add_systems(Update, show_level)
        .add_observer(fill_the_menu);
    if !app.is_plugin_added::<AudioPlugin>() {
        return;
    }
    let control = Arc::new(ScoreControl::default());
    app.add_audio_source::<LobbyTune>();
    let handle = app
        .world_mut()
        .resource_mut::<Assets<LobbyTune>>()
        .add(LobbyTune(control.clone()));
    #[cfg(target_arch = "wasm32")]
    let perform = (perform, page::perform).chain();
    app.insert_resource(Conductor { handle, control })
        .add_systems(
            Update,
            perform
                .after(crate::sound::play_the_cues)
                .run_if(not(resource_exists::<FirstPaint>)),
        )
        .add_systems(
            PostUpdate,
            (
                navigation,
                crate::settingsui::keys::preview_channel,
                crate::settingsui::keys::follow_music,
            ),
        );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Hub(crate::lobby::Hub),
    /// One of the lobby's painted tables, with no page over it.
    Painted(baylee_client_core::lobby::home::View),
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
            Screen::Table if home::painted(&state) => Page::Painted(home::view_of(&state)),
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
        // The thing that was pressed there has sounded.
        (Page::Painted(view), Page::Painted(_) | Page::Hub(_))
            if home::opened_from(view, &state) => {}
        (Page::Settings(_), Page::Settings(_))
        | (Page::Hub(_) | Page::Painted(_), Page::Hub(_) | Page::Painted(_)) => {
            effects.navigate(false);
        }
        (Page::Settings(_), _)
        | (_, Page::Settings(_))
        | (Page::Editor, Page::Hub(_) | Page::Painted(_))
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

/// Where the player is, as the music's director reads it: a duel's phase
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
/// director in client-core — the same for a hosted game and a `LocalHost`
/// game, which fill `Duel::view` alike.
#[allow(clippy::too_many_arguments)] // pure director inputs including post-login lobby state
fn direction(
    phase: DuelPhase,
    screen: Option<&Screen>,
    entered_lobby: bool,
    journey_active: bool,
    duel: Option<&Duel>,
    memory: &mut Memory,
    dt: f32,
    tower_run: bool,
) -> ScoreRequest {
    let view = duel.and_then(|duel| duel.view.as_ref());
    let ending = duel.and_then(|duel| {
        let result = duel.ending()?;
        let view = duel.view.as_ref()?;
        Some(Ending::of(
            baylee_client_core::interaction::outcome(
                &duel.result_for(view.seat, *result),
                view.seat,
                duel.my_team(),
            )
            .won(),
        ))
    });
    music::direct(
        place(phase, screen, entered_lobby, journey_active, tower_run),
        view,
        ending,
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
    (mut heard, mut gain): (ResMut<Heard>, ResMut<Gain>),
    mut duck: ResMut<Duck>,
    mut memory: Local<Memory>,
    adventure: Option<Res<AdventureMix>>,
    holidays: Option<Res<crate::lobby::season::Holidays>>,
    #[cfg(feature = "dev-control")] audition: Option<Res<Audition>>,
) {
    let dt = time.delta_secs();
    let entered_lobby = lobby_entered(lobby.as_deref());
    let journey_active = journey
        .as_deref()
        .is_some_and(crate::arrival::Journey::active);
    let phase = phase.map_or(DuelPhase::Closed, |p| *p.get());
    let screen = lobby.as_deref().map(|lobby| lobby.lobby.screen());
    let adventure = adventure
        .filter(|_| phase == DuelPhase::Closed && !matches!(screen, Some(Screen::Seated(_))));
    let request = if let Some(place) = adventure.as_ref().and_then(|mix| mix.place) {
        music::direct(place, None, None, &mut memory, dt)
    } else {
        direction(
            phase,
            screen,
            entered_lobby,
            journey_active,
            duel.as_deref(),
            &mut memory,
            dt,
            lobby.as_deref().is_some_and(LobbyState::in_tower_run),
        )
    };
    // The lobby and deck building play the season's own list.
    let request = holidays
        .as_deref()
        .map_or(request, |holidays| ScoreRequest {
            scene: request.scene.in_season(holidays.season.look),
            opening: holidays.opening(),
            ..request
        });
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
        gain.set_if_neq(Gain(playing.gain * duck));
        if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(gain.0));
            // Silent music stops being decoded: a paused sink stops pulling
            // frames, where one at volume 0 still did the whole work
            // (`docs/dev/perf-baseline.md`, 08.10.2026). It resumes where
            // it stood.
            match (sounding(target, playing.gain), sink.is_paused()) {
                (false, false) => sink.pause(),
                (true, true) => sink.play(),
                _ => {}
            }
        }
    }
    if !any {
        info!(
            "music player created at zero gain after {:?}",
            time.elapsed()
        );
        let mut player = commands.spawn(Playing { gain: 0.0 });
        // PLATFORM(browser): its own players follow the gain (`page`).
        if cfg!(not(target_arch = "wasm32")) {
            player.insert((
                AudioPlayer(conductor.handle.clone()),
                PlaybackSettings::ONCE.with_volume(Volume::Linear(0.0)),
            ));
        }
    }
}

/// Below this gain the music is inaudible: a sink that has faded to it and
/// is asked for nothing louder is paused.
const SILENT_GAIN: f32 = 1e-4;

/// Whether the music has to be rendered: it is asked to be heard, or it is
/// still fading out.
fn sounding(target: f32, gain: f32) -> bool {
    target > 0.0 || gain > SILENT_GAIN
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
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
    duel: Option<Res<crate::Duel>>,
) {
    use baylee_client_core::tableview::TableFrame;
    let Some(fonts) = fonts else {
        return;
    };
    let lang = settings.map_or(baylee_client_core::i18n::Lang::En, |s| {
        baylee_client_core::i18n::Lang::of(&s.lang)
    });
    // On a phone every row of the menu is one kind of button.
    let keys = duel.is_some_and(|duel| duel.canvas_frame == Some(TableFrame::Phone));
    let (text, small, tap, pad, gap) = crate::hud::menu_sizes();
    let metrics = crate::lobby::Metrics {
        frame: crate::lobby::Frame::Compact,
        text,
        head: text,
        small,
        tap,
        field: (tap, pad),
        pad,
        gap,
        finger: false,
        hour: crate::shellkit::look::Hour::Dusk,
    };
    controls_on(&mut commands, add.entity, &fonts, (metrics, keys), lang);
}

/// The music's accessible controls (on and off, and the level), built on
/// `root`.
fn controls_on(
    commands: &mut Commands,
    root: Entity,
    fonts: &crate::hud::UiFonts,
    (metrics, keys): (crate::lobby::Metrics, bool),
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
        (metrics, keys),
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
    let down = control_button(
        commands,
        fonts,
        (metrics, keys),
        "−",
        MusicAction::Adjust(-1),
    );
    let up = control_button(
        commands,
        fonts,
        (metrics, keys),
        "+",
        MusicAction::Adjust(1),
    );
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
    (metrics, keys): (crate::lobby::Metrics, bool),
    label: &str,
    action: MusicAction,
) -> Entity {
    let label = if matches!(action, MusicAction::Toggle) {
        ""
    } else {
        label
    };
    let id = if keys {
        crate::hud::menu_key(commands, fonts, label)
    } else {
        let press = crate::lobby::Press::Shared(crate::lobby::SharedPress::PickerNothing);
        let ground = crate::hud::palette::PANEL;
        let id = crate::lobby::button(commands, fonts, metrics, label, press, ground, true);
        commands
            .entity(id)
            .remove::<crate::lobby::Press>()
            .insert(crate::shellkit::sheen::Sheen);
        id
    };
    commands
        .entity(id)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.min_width = bevy::ui::px(metrics.tap);
            if keys {
                node.justify_content = JustifyContent::Center;
            }
        });
    commands.entity(id).insert((UiButton, action)).observe(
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
    use baylee_client_core::music::Scene;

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

    /// The music waits for the first picture, then starts at zero gain.
    #[test]
    fn the_music_waits_for_the_first_picture() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Conductor {
                handle: Handle::default(),
                control: Arc::new(ScoreControl::default()),
            })
            .init_resource::<Heard>()
            .init_resource::<Gain>()
            .init_resource::<Duck>()
            .init_resource::<FirstPaint>()
            .add_systems(Update, perform.run_if(not(resource_exists::<FirstPaint>)));
        let mut players = app.world_mut().query::<&Playing>();
        app.update();
        assert!(players.iter(app.world()).next().is_none());
        app.world_mut().remove_resource::<FirstPaint>();
        app.update();
        assert!(players.single(app.world()).unwrap().gain.abs() < f32::EPSILON);
        app.update();
        assert!(players.single(app.world()).is_ok(), "one player");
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
            .init_resource::<Gain>()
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
            "muted music that has faded out is paused, not rendered at volume 0"
        );
        app.world_mut()
            .resource_mut::<ClientSettings>()
            .music
            .set_muted(false);
        for _ in 0..20 {
            app.update();
        }
        assert!(app.world().get::<Playing>(entity).unwrap().gain > 0.24);
    }
    /// Muting fades out first and pauses once silent; any gain asked for,
    /// however small, renders again.
    #[test]
    fn the_music_is_rendered_only_while_it_can_be_heard() {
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

    /// A Tower run's screens outside a duel play the Tower's bed.
    #[test]
    fn a_tower_run_has_its_own_music() {
        let tower = direction(
            DuelPhase::Closed,
            Some(&Screen::Table),
            true,
            false,
            None,
            &mut Memory::default(),
            0.05,
            true,
        );
        assert_eq!(tower.scene, Scene::Tower);
    }

    #[test]
    fn lobby_music_starts_immediately_after_login_before_gateway_selection() {
        let sign_in = Screen::SignIn { registering: false };
        let mut memory = Memory::default();
        let mut scene = |screen: &Screen, entered: bool| {
            direction(
                DuelPhase::Closed,
                Some(screen),
                entered,
                false,
                None,
                &mut memory,
                0.05,
                false,
            )
            .scene
        };
        // Signed out: the front door.
        let state = LobbyState::from_settings(ClientSettings::default());
        assert!(matches!(state.lobby.screen(), Screen::SignIn { .. }));
        assert_eq!(
            scene(&sign_in, lobby_entered(Some(&state))),
            Scene::FrontDoor
        );
        // Signed in at Central, before a gateway is chosen: the lobby.
        assert_eq!(scene(&sign_in, true), Scene::Lobby);
        // Choosing one changes nothing.
        assert_eq!(scene(&Screen::Table, true), Scene::Lobby);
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
            .init_resource::<Gain>()
            .init_resource::<Duck>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(50),
            ))
            .add_systems(Update, perform);
        app
    }

    #[test]
    fn perform_switches_to_lobby_music_on_central_login_and_offline_mode() {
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
    fn regional_music_obeys_the_same_master_slider_and_mute() {
        let mut app = music_app();
        app.insert_resource(AdventureMix {
            place: Some(Place::Gorge),
            speech: 0.0,
        });
        {
            let mut settings = app.world_mut().resource_mut::<ClientSettings>();
            settings.audio.set_master(0.5);
            settings.music.set_volume(0.5);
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
        app.world_mut()
            .resource_mut::<ClientSettings>()
            .music
            .toggle();
        app.world_mut().resource_mut::<AdventureMix>().place = Some(Place::Bloom);
        assert!(settle(&mut app) < SILENT_GAIN);
        assert_eq!(control.get().scene, Scene::Bloom);
        app.world_mut()
            .resource_mut::<ClientSettings>()
            .music
            .toggle();
        assert!((settle(&mut app) - 0.0625).abs() < SILENT_GAIN);
    }

    #[test]
    fn adventure_hands_the_same_player_to_a_duel_and_back_to_the_lobby() {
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
        use baylee_client_core::test_support::ViewBuilder;
        let mut memory = Memory::default();
        let duel = Duel {
            view: Some(ViewBuilder::new(2).build()),
            ..Default::default()
        };
        let mut scene = |phase, cover_active| {
            direction(
                phase,
                Some(&Screen::Table),
                true,
                cover_active,
                Some(&duel),
                &mut memory,
                0.05,
                false,
            )
            .scene
        };
        assert_eq!(scene(DuelPhase::Closed, false), Scene::Lobby);
        // The table is up, but its loading cover still stands: silence.
        assert_eq!(scene(DuelPhase::Opening, true), Scene::Opening);
        assert_eq!(scene(DuelPhase::Playing, true), Scene::Opening);
        assert_eq!(scene(DuelPhase::Playing, false), Scene::Table);
    }

    #[test]
    fn results_choose_the_matching_ending() {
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
