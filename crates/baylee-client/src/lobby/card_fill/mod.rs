//! What a player sees of the card cache's fill: the block in Settings ›
//! Network & Gateway, and the small mark in the header while it runs. What it
//! says is `client_core::cachefill::words`.
//!
//! The block is drawn with the screen and its readings written in place (the
//! update card's way): a bar's width and four texts, compared first, twice a
//! second. Only a change of which buttons stand rebuilds the screen.

#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::hud::glyph;
use crate::settingsui::rows::Out;
use crate::shellkit::controls::{self, Kit, Weight};
use crate::shellkit::{ShellMetrics, px_fixed, tokens};
use baylee_client_core::cachefill::{
    Budget, FillChoices, Pace, Progress, Reach, Status, Steering, Stop, Why, words,
};
use baylee_client_core::settings_map::Row;

#[cfg(any(test, feature = "dev-control"))]
pub(crate) mod fixture;

/// How often the fill's numbers are read.
const READ_EVERY: f64 = 0.5;

/// A control of the block, or the header's mark.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FillPress {
    /// The switch.
    Toggle,
    /// A pace.
    Pace(Pace),
    /// What to keep.
    Reach(Reach),
    /// How large.
    Budget(Budget),
    /// Pause, or Resume.
    Pause,
    /// Try again after a stop.
    TryAgain,
    /// Empty the cache: the first press arms, the second does it.
    Empty,
    /// Back out of emptying the cache.
    CancelEmpty,
    /// The header's mark: open the block.
    Show,
}

impl FillPress {
    /// Whether this one is a choice kept in the settings file.
    pub(super) const fn on_device(self) -> bool {
        matches!(
            self,
            Self::Toggle | Self::Pace(_) | Self::Reach(_) | Self::Budget(_)
        )
    }

    /// Writes a choice, and answers whether it changed anything.
    pub(super) fn apply(self, choices: &mut FillChoices) -> bool {
        let before = *choices;
        match self {
            Self::Toggle => choices.on = !choices.on,
            Self::Pace(pace) => choices.pace = pace,
            Self::Reach(reach) => choices.reach = reach,
            Self::Budget(budget) => choices.budget = budget,
            Self::Pause | Self::TryAgain | Self::Empty | Self::CancelEmpty | Self::Show => {}
        }
        *choices != before
    }

    /// Does what is no choice.
    pub(super) fn act(self, state: &mut LobbyState) {
        let view = &mut state.settings_view;
        match self {
            Self::Pause => {
                view.fill.held = !view.fill.held;
                view.fill.armed = false;
            }
            Self::TryAgain => {
                view.fill.armed = false;
                crate::cachefill::retry();
            }
            Self::Empty => {
                if view.fill.armed {
                    crate::cachefill::empty();
                }
                view.fill.armed = !view.fill.armed;
            }
            Self::CancelEmpty => {
                view.fill.armed = false;
            }
            Self::Show => {
                super::table_settings::open_at(
                    state,
                    baylee_client_core::settings_map::of(Row::CardFill).section,
                );
                state.settings_view.jump = Some(Row::CardFill);
            }
            Self::Toggle | Self::Pace(_) | Self::Reach(_) | Self::Budget(_) => {}
        }
    }
}

/// Which of the block's buttons stand: what changes the screen's tree, where
/// every other reading only writes into it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FillButtons {
    /// Nothing to pause.
    #[default]
    Resting,
    /// Pause.
    Going,
    /// Resume.
    Paused,
    /// Try again.
    Stopped,
    /// Budget reached. Offer the next limit that leaves room for more.
    Raise(Budget),
}

impl FillButtons {
    fn for_progress(progress: &Progress) -> Self {
        match progress.status {
            Status::Finished if progress.missing != 0 => Self::Stopped,
            Status::Stopped(Stop::Budget) => {
                let used = progress.cached.unwrap_or(0).max(progress.budget);
                Budget::ALL
                    .into_iter()
                    .find(|budget| budget.bytes() > used)
                    .map_or(Self::Stopped, Self::Raise)
            }
            status => Self::of(status),
        }
    }

    fn action(self, lang: Lang) -> Option<(String, FillPress)> {
        Some(match self {
            Self::Going => (Phrase::CardFillPause.text(lang).into(), FillPress::Pause),
            Self::Paused => (Phrase::CardFillResume.text(lang).into(), FillPress::Pause),
            Self::Stopped => (
                Phrase::CardFillTryAgain.text(lang).into(),
                FillPress::TryAgain,
            ),
            Self::Raise(budget) => (
                Phrase::CardFillExpand.fill(lang, &[&(budget.bytes() / 1_000_000_000).to_string()]),
                FillPress::Budget(budget),
            ),
            Self::Resting => return None,
        })
    }

    const fn of(status: Status) -> Self {
        match status {
            // With no cache directory the worker never started, so a
            // retry in this process could not make progress.
            Status::Off | Status::Finished | Status::Stopped(Stop::NoCache) => Self::Resting,
            Status::Paused(Why::Player) => Self::Paused,
            Status::Stopped(_) => Self::Stopped,
            Status::Paused(Why::Match)
            | Status::Checking
            | Status::Running
            | Status::Cooling(_) => Self::Going,
        }
    }
}

/// What the settings screen remembers of the block, for this run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FillView {
    /// The player pressed Pause.
    pub(crate) held: bool,
    /// Which buttons stand; a change redraws them.
    pub(crate) buttons: FillButtons,
    /// *Empty the cache* has been pressed once.
    pub(crate) armed: bool,
}

/// The fill's latest reading.
#[derive(Resource, Default)]
pub(crate) struct FillBoard {
    pub(super) progress: Progress,
    speeds: [u64; panel::SAMPLES],
    sample_second: Option<u64>,
    /// When to read it next, on the real clock.
    pub(super) read_at: f64,
}

/// What the client wants of the fill. Any phase but `Closed` is a table on
/// screen, a replay's among them, opening or showing its result: that frame
/// time and that bandwidth are the game's. Nothing is filled before the
/// player went through the front door, nor offline: the switch stays as it
/// is, and the fill goes on with the next session.
pub(super) fn steering(
    state: &LobbyState,
    choices: Option<FillChoices>,
    phase: DuelPhase,
) -> Steering {
    let mut choices = choices.unwrap_or(FillChoices {
        on: false,
        ..FillChoices::default()
    });
    choices.on &= !state.lobby.offline() && !matches!(state.lobby.screen(), Screen::SignIn { .. });
    Steering {
        choices,
        playing: phase != DuelPhase::Closed,
        held: state.settings_view.fill.held,
    }
}

/// Tells the fill what the client wants. In every phase: the table is what
/// it has to rest for.
pub(super) fn steer(
    state: Res<LobbyState>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    phase: Res<State<DuelPhase>>,
    destination: Option<Res<State<super::destination::Destination>>>,
) {
    let settings_moved = settings.as_ref().is_some_and(DetectChanges::is_changed);
    let destination_moved = destination.as_ref().is_some_and(DetectChanges::is_changed);
    if !state.is_changed() && !phase.is_changed() && !settings_moved && !destination_moved {
        return;
    }
    let mut request = steering(&state, settings.map(|s| s.card_fill), *phase.get());
    request.playing |= super::destination::away(destination);
    crate::cachefill::steer(request);
}

/// A point for each real second, even when frames stop for a while. A gap
/// must not leave an old peak in the chart for another 24 new readings.
fn history(
    mut samples: [u64; panel::SAMPLES],
    last: Option<u64>,
    now: u64,
    speed: u64,
) -> [u64; panel::SAMPLES] {
    let gap = last
        .and_then(|then| now.checked_sub(then))
        .and_then(|elapsed| usize::try_from(elapsed).ok())
        .unwrap_or(panel::SAMPLES)
        .min(panel::SAMPLES);
    samples.rotate_left(gap);
    samples[panel::SAMPLES - gap..].fill(0);
    samples[panel::SAMPLES - 1] = speed;
    samples
}

/// Reads the fill's numbers, and moves the buttons when they change. Not read
/// during a game, which shows none of this.
pub(super) fn read(
    time: Res<Time<bevy::time::Real>>,
    mut board: ResMut<FillBoard>,
    mut state: ResMut<LobbyState>,
    #[cfg(feature = "dev-control")] preview: Option<Res<fixture::Preview>>,
) {
    let now = time.elapsed_secs_f64();
    if now < board.read_at {
        return;
    }
    board.bypass_change_detection().read_at = now + READ_EVERY;
    let second = time.elapsed().as_secs();
    #[cfg(feature = "dev-control")]
    let progress = preview
        .filter(|_| super::ranked::visual_fixture::fixture_session(&state))
        .map_or_else(crate::cachefill::read, |sample| {
            sample.read(board.bypass_change_detection(), second)
        });
    #[cfg(not(feature = "dev-control"))]
    let progress = crate::cachefill::read();
    let reset = progress.bytes < board.progress.bytes || progress.status == Status::Off;
    let last = if reset { None } else { board.sample_second };
    let samples = history(board.speeds, last, second, progress.speed.unwrap_or(0));
    board.bypass_change_detection().sample_second = Some(second);
    if samples != board.speeds {
        board.speeds = samples;
    }
    if board.progress != progress {
        board.progress = progress;
    }
    let buttons = FillButtons::for_progress(&progress);
    if state.settings_view.fill.buttons != buttons {
        if state.settings_open() {
            state.settings_view.fill.buttons = buttons;
        } else {
            state.bypass_change_detection().settings_view.fill.buttons = buttons;
        }
    }
}

/// A text of the block that follows the numbers.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Readout {
    /// What it is doing.
    Status,
    /// The share.
    Percent,
    /// How far the round is.
    Cards,
    /// The numbers of the run.
    Figures,
    /// How full the cache is.
    Cache,
    /// Available on disk / planned pictures across all rounds.
    CountPair,
    /// Pictures still waiting to start.
    Queued,
    /// Active transfers.
    InFlight,
    /// Disk space outside the cache, if the platform can measure it.
    DiskFree,
    /// Current download speed (`1,2 MB/s`).
    Speed,
    /// Highest recorded download speed in the chart window.
    PeakSpeed,
    /// Downloads and bytes in this run.
    DownloadedSize,
    /// Time spent actively downloading.
    ActiveTime,
    /// Pictures not available from the provider.
    Missing,
    /// Estimated remaining time (`~ 12 min`).
    RemainingTime,
    /// Short round description (`Vorschaubilder · Runde 1/2`).
    RoundShort,
}

impl Readout {
    fn said(self, lang: Lang, board: &FillBoard) -> String {
        use baylee_client_core::sizewords::{rate, size};
        let progress = &board.progress;
        match self {
            Self::Status => words::progress_status(lang, progress),
            Self::Percent if progress.pictures_total > 0 => words::percent_text(lang, progress),
            Self::Percent => String::new(),
            Self::Cards => words::cards(lang, progress),
            Self::Figures => words::figures(lang, progress),
            Self::Cache => words::cache(lang, progress),
            Self::CountPair => {
                if progress.pictures_total > 0 {
                    format!(
                        "{} / {}",
                        words::grouped(lang, words::on_disk(progress)),
                        words::grouped(lang, progress.pictures_total)
                    )
                } else {
                    "—".to_owned()
                }
            }
            Self::Queued if progress.pictures_total == 0 => "—".into(),
            Self::Queued => words::grouped(
                lang,
                progress
                    .pictures_total
                    .saturating_sub(progress.pictures_done)
                    .saturating_sub(progress.in_flight),
            ),
            Self::InFlight => words::grouped(lang, progress.in_flight),
            Self::DiskFree => progress
                .free
                .map_or_else(|| "—".into(), |free| size(lang, free)),
            Self::Speed => progress
                .speed
                .map_or_else(|| "—".to_owned(), |s| rate(lang, s)),
            Self::PeakSpeed => board
                .speeds
                .iter()
                .copied()
                .max()
                .filter(|&peak| peak > 0)
                .map_or_else(String::new, |peak| {
                    Phrase::CardFillChartPeak.fill(lang, &[&rate(lang, peak)])
                }),
            Self::DownloadedSize => format!(
                "{} · {}",
                words::grouped(lang, progress.downloaded),
                size(lang, progress.bytes)
            ),
            Self::ActiveTime => words::span(lang, progress.elapsed),
            Self::Missing => words::grouped(lang, progress.missing),
            Self::RemainingTime => progress.left.map_or_else(
                || "—".to_owned(),
                |left| format!("~ {}", words::span(lang, left)),
            ),
            Self::RoundShort => progress.round.map_or_else(String::new, |round| {
                let which = match round {
                    baylee_client_core::cachefill::Round::Thumbnails => {
                        Phrase::CardFillRoundThumbnails
                    }
                    baylee_client_core::cachefill::Round::Large => Phrase::CardFillRoundLarge,
                };
                which.fill(
                    lang,
                    &[
                        &(round.index() + 1).to_string(),
                        &progress.rounds.to_string(),
                    ],
                )
            }),
        }
    }
}

/// The bar's fill.
#[derive(Component)]
pub(crate) struct FillBar;

/// A bar as wide as the share that is on disk.
fn bar_width(progress: &Progress) -> Val {
    let limit = if words::percent(progress) == 100 {
        100.0
    } else {
        99.9
    };
    Val::Percent(((words::share(progress) * 1000.0).round() / 10.0).min(limit))
}

fn status_ink(progress: &Progress) -> Color {
    match progress.status {
        Status::Finished if progress.missing == 0 => crate::hud::palette::HEAL,
        Status::Finished
        | Status::Cooling(_)
        | Status::Paused(_)
        | Status::Stopped(Stop::Budget) => tokens::GOLD,
        Status::Stopped(_) => tokens::DANGER,
        _ => tokens::READY,
    }
}

/// Writes the numbers into the drawn block, each only when it differs.
pub(super) fn show(
    board: Res<FillBoard>,
    state: Res<LobbyState>,
    fresh: Query<(), Added<Readout>>,
    mut texts: Query<(&Readout, &mut Text, &mut TextColor)>,
    mut bars: Query<&mut Node, With<FillBar>>,
    mut drawn: Local<Option<Lang>>,
) {
    let lang = state.lobby.lang();
    if texts.is_empty() || (!board.is_changed() && *drawn == Some(lang) && fresh.is_empty()) {
        return;
    }
    *drawn = Some(lang);
    for (readout, mut text, mut ink) in &mut texts {
        let said = readout.said(lang, &board);
        if text.0 != said {
            text.0 = said;
        }
        match readout {
            Readout::Status => {
                ink.set_if_neq(TextColor(status_ink(&board.progress)));
            }
            Readout::Missing => {
                ink.set_if_neq(TextColor(if board.progress.missing == 0 {
                    tokens::INK
                } else {
                    tokens::GOLD
                }));
            }
            _ => {}
        }
    }
    let width = bar_width(&board.progress);
    for mut node in &mut bars {
        if node.width != width {
            node.width = width;
        }
    }
}

/// A line of the block.
fn line(out: &mut Out, readout: Readout, ink: Color, size: f32) -> Entity {
    let font = crate::hud::tf(out.kit.fonts, size);
    out.commands
        .spawn((
            readout,
            Text::new(""),
            TextLayout::new(Justify::Left, LineBreak::WordBoundary),
            Node {
                min_width: px_fixed(0.0),
                ..default()
            },
            font,
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

/// The status, the bar, the numbers and the buttons.
fn block(out: &mut Out, state: &LobbyState) -> Entity {
    let m = out.kit.m;
    let head = out
        .commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Baseline,
                column_gap: m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let status = line(out, Readout::Status, tokens::INK, m.text);
    out.commands
        .entity(status)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_grow = 1.0;
            node.flex_shrink = 1.0;
        });
    let share = line(out, Readout::Percent, tokens::INK, m.small);
    out.commands
        .entity(share)
        .insert(TextLayout::no_wrap())
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_shrink = 0.0;
        });
    out.commands.entity(head).add_children(&[status, share]);
    let track = out
        .commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: m.px(4.0),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::TRACK_OFF),
            Pickable::IGNORE,
        ))
        .id();
    let filled = out
        .commands
        .spawn((
            FillBar,
            Node {
                width: Val::Percent(0.0),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    out.commands.entity(track).add_child(filled);
    let cards = line(out, Readout::Cards, tokens::MUTED, m.small);
    let figures = line(out, Readout::Figures, tokens::MUTED, m.small);
    let cache = line(out, Readout::Cache, tokens::MUTED, m.small);
    let holder = out
        .commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    out.commands
        .entity(holder)
        .add_children(&[head, track, cards, figures, cache]);
    buttons(out, holder, state.settings_view.fill);
    holder
}

/// The block's buttons: Pause, Resume or Try again, whichever stands, and
/// Empty the cache, which asks first.
fn buttons(out: &mut Out, holder: Entity, view: FillView) {
    let lang = out.lang;
    let press = |press| Press::Settings(SettingsPress::Fill(press));
    let mut buttons = Vec::new();
    if let Some((words, action)) = view.buttons.action(lang) {
        buttons.push(out.button("card-fill-go", &words, Weight::Secondary, press(action)));
    }
    let (empty, weight) = if view.armed {
        (Phrase::CardFillEmptySure, Weight::Danger)
    } else {
        (Phrase::CardFillEmpty, Weight::Secondary)
    };
    buttons.push(out.button(
        "card-fill-empty",
        empty.text(lang),
        weight,
        press(FillPress::Empty),
    ));
    if view.armed {
        buttons.push(out.button(
            "card-fill-cancel",
            Phrase::ActCancel.text(lang),
            Weight::Secondary,
            press(FillPress::CancelEmpty),
        ));
    }
    let row = out.wrap(&buttons);
    out.commands.entity(holder).add_child(row);
    if view.armed {
        let warning = out.words(Phrase::CardFillEmptyAsk.text(lang), true);
        out.commands.entity(holder).add_child(warning);
    }
}

/// A segmented row of choices.
fn choice<T: Copy + PartialEq>(
    out: &mut Out,
    row: Row,
    id: &'static str,
    all: &[T],
    now: T,
    names: &[String],
    press: impl Fn(T) -> FillPress,
) {
    let labels: Vec<&str> = names.iter().map(String::as_str).collect();
    let at = all.iter().position(|value| *value == now);
    let control = out.seg(id, &labels, at, |i| {
        Press::Settings(SettingsPress::Fill(press(all[i])))
    });
    out.row(row, control);
}

/// The Network section's rows of the fill.
pub(crate) fn rows(out: &mut Out, view: &crate::settingsui::View) {
    let lang = out.lang;
    let choices = view.settings.map_or_default(|s| s.card_fill);
    let toggle = out.toggle(
        "card-fill",
        choices.on,
        Press::Settings(SettingsPress::Fill(FillPress::Toggle)),
    );
    out.row(Row::CardFill, toggle);
    let holder = block(out, view.state);
    out.commands.entity(out.column).add_child(holder);
    let names: Vec<String> = Pace::ALL
        .iter()
        .map(|pace| pace.name().text(lang).to_string())
        .collect();
    choice(
        out,
        Row::CardFillPace,
        "card-fill-pace",
        &Pace::ALL,
        choices.pace,
        &names,
        FillPress::Pace,
    );
    let names: Vec<String> = Reach::ALL
        .iter()
        .map(|reach| reach.name().text(lang).to_string())
        .collect();
    choice(
        out,
        Row::CardFillReach,
        "card-fill-reach",
        &Reach::ALL,
        choices.reach,
        &names,
        FillPress::Reach,
    );
    let names: Vec<String> = Budget::ALL
        .iter()
        .map(|budget| {
            Phrase::CardFillBudget.fill(lang, &[&(budget.bytes() / 1_000_000_000).to_string()])
        })
        .collect();
    choice(
        out,
        Row::CardFillBudget,
        "card-fill-budget",
        &Budget::ALL,
        choices.budget,
        &names,
        FillPress::Budget,
    );
}

/// The header's mark: a glyph and the share, while pictures are on their way.
#[derive(Component)]
pub(crate) struct FillMark;

/// Reserve the same two slots for every reading so adjacent tools stay put.
#[derive(Component)]
pub(super) enum MarkPart {
    Icon,
    Share,
}

/// The mark, hidden until [`show_mark`] says otherwise. A hit area like the
/// header's other tools, opening the card-fill details popover.
pub(crate) fn mark(commands: &mut Commands, kit: Kit) -> Entity {
    let m: ShellMetrics = kit.m;
    let face = commands
        .spawn((
            crate::shellkit::Role::Button,
            Node {
                min_height: m.px(32.0),
                padding: UiRect::axes(m.px(10.0), m.px(4.0)),
                align_items: AlignItems::Center,
                column_gap: m.px(6.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.75)),
            BorderColor::all(tokens::BORDER),
            UiTransform::default(),
            crate::ambience::Feel::new(tokens::CONTROL.with_alpha(0.75)),
            Pickable::IGNORE,
        ))
        .id();
    let glyph = commands
        .spawn((
            MarkPart::Icon,
            Text::new(""),
            Node {
                width: m.px(14.0),
                ..default()
            },
            TextLayout::new(Justify::Center, LineBreak::NoWrap),
            crate::hud::icon_tf(kit.fonts, m.small * 0.92),
            TextColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    let share = commands
        .spawn((
            MarkPart::Share,
            Text::new(""),
            Node {
                min_width: m.px(34.0),
                ..default()
            },
            TextLayout::new(Justify::Center, LineBreak::NoWrap),
            crate::hud::tf_bold(kit.fonts, m.small * 0.92),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_children(&[glyph, share]);
    let hit = controls::hit(
        commands,
        kit,
        face,
        (
            FillMark,
            crate::shellkit::header::HeaderTrigger::CardFill,
            Press::Header(header::HeaderPress::CardFill),
        ),
    );
    commands.entity(hit).entry::<Node>().and_modify(|mut node| {
        node.display = Display::None;
    });
    hit
}

mod panel;
pub(super) use panel::{popover, stand_panel, update_panel};

/// Stands the mark while pictures are on their way, and keeps its words true.
pub(super) fn show_mark(
    board: Res<FillBoard>,
    state: Res<LobbyState>,
    fresh: Query<(), Added<FillMark>>,
    mut marks: Query<&mut Node, With<FillMark>>,
    mut parts: Query<(&MarkPart, &mut Text, &mut TextColor)>,
    mut drawn: Local<Option<(Lang, bool)>>,
) {
    let lang = state.lobby.lang();
    let open = state.header_menu == Some(header::HeaderMenu::CardFill);
    let key = Some((lang, open));
    if marks.is_empty() || (!board.is_changed() && *drawn == key && fresh.is_empty()) {
        return;
    }
    *drawn = key;
    let progress = &board.progress;
    let display = if words::shows_indicator(progress.status)
        || matches!(
            progress.status,
            Status::Checking | Status::Paused(Why::Player) | Status::Stopped(_)
        )
        || (progress.status == Status::Finished && progress.missing != 0)
        || open
    {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut marks {
        if node.display != display {
            node.display = display;
        }
    }
    if display == Display::None {
        return;
    }
    let share = if progress.pictures_total == 0 {
        "…".into()
    } else {
        words::percent_text(lang, progress)
    };
    let icon = match progress.status {
        Status::Finished if progress.missing == 0 => glyph::CHECK,
        Status::Stopped(_) | Status::Finished => glyph::INFO,
        Status::Paused(_) | Status::Checking | Status::Cooling(_) => glyph::CLOCK,
        Status::Off | Status::Running => glyph::DOWNLOAD,
    }
    .to_string();
    for (part, mut text, mut ink) in &mut parts {
        let value = match part {
            MarkPart::Share => &share,
            MarkPart::Icon => {
                ink.set_if_neq(TextColor(status_ink(progress)));
                &icon
            }
        };
        if text.0 != *value {
            text.0.clone_from(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chart_expires_stale_samples_and_keeps_only_the_latest_of_each_second() {
        let initial = history([0; panel::SAMPLES], None, 2, 20);
        let same = history(initial, Some(2), 2, 30);
        let gap = history(same, Some(2), 5, 40);
        assert_eq!(&gap[panel::SAMPLES - 4..], &[30, 0, 0, 40]);
        let stale = history(gap, Some(5), 300, 0);
        assert_eq!(stale, [0; panel::SAMPLES]);
    }

    /// A choice writes the file only when it changes, and what is no choice
    /// writes nothing.
    #[test]
    fn a_press_writes_only_what_it_changes() {
        let mut choices = FillChoices::default();
        assert!(FillPress::Pace(Pace::Brisk).apply(&mut choices));
        assert_eq!(choices.pace, Pace::Brisk);
        assert!(!FillPress::Pace(Pace::Brisk).apply(&mut choices));
        assert!(FillPress::Toggle.apply(&mut choices));
        assert!(!choices.on);
        assert!(FillPress::Reach(Reach::Thumbnails).apply(&mut choices));
        assert!(FillPress::Budget(Budget::One).apply(&mut choices));
        for press in [
            FillPress::Pause,
            FillPress::TryAgain,
            FillPress::Empty,
            FillPress::CancelEmpty,
            FillPress::Show,
        ] {
            assert!(!press.on_device());
            assert!(!press.apply(&mut choices));
        }
    }

    /// Which buttons stand follows the state, and only a change of those
    /// rebuilds the screen.
    #[test]
    fn the_buttons_follow_the_state() {
        use baylee_client_core::cachefill::Stop;
        use std::time::Duration;
        assert_eq!(FillButtons::of(Status::Off), FillButtons::Resting);
        assert_eq!(FillButtons::of(Status::Finished), FillButtons::Resting);
        assert_eq!(
            FillButtons::of(Status::Stopped(Stop::NoCache)),
            FillButtons::Resting
        );
        assert_eq!(
            FillButtons::of(Status::Paused(Why::Player)),
            FillButtons::Paused
        );
        assert_eq!(
            FillButtons::of(Status::Stopped(Stop::Budget)),
            FillButtons::Stopped
        );
        assert_eq!(FillButtons::of(Status::Running), FillButtons::Going);
        assert_eq!(
            FillButtons::of(Status::Cooling(Duration::from_secs(1))),
            FillButtons::of(Status::Cooling(Duration::from_secs(2))),
            "a count-down rebuilds nothing"
        );
    }

    /// Every control's words fit their control, in both languages.
    #[test]
    fn the_buttons_fit_their_budgets() {
        use crate::shellkit::tokens::{BUTTON_BUDGET, CHIP_BUDGET};
        for lang in Lang::ALL {
            let german = lang == Lang::De;
            for phrase in [
                Phrase::CardFillPause,
                Phrase::CardFillResume,
                Phrase::CardFillTryAgain,
                Phrase::CardFillEmpty,
                Phrase::CardFillEmptySure,
            ] {
                let said = phrase.text(lang);
                assert!(
                    said.chars().count() <= BUTTON_BUDGET.of(german),
                    "{lang:?}: {said}"
                );
            }
            for phrase in Pace::ALL
                .map(Pace::name)
                .into_iter()
                .chain(Reach::ALL.map(Reach::name))
            {
                let said = phrase.text(lang);
                assert!(
                    said.chars().count() <= CHIP_BUDGET.of(german),
                    "{lang:?}: {said}"
                );
            }
        }
    }

    /// Short status words (`Off`, `Aus`) mutated into `Readout::Status` after
    /// spawn must stay on a single line instead of wrapping letter by letter.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    #[test]
    fn status_readout_stays_single_line_for_off_and_aus() {
        use crate::shellkit::{TextSize, Viewport};

        let (mut app, fonts) = crate::shellkit::header::testing::layout_app();
        app.insert_resource(LobbyState::new())
            .init_resource::<FillBoard>()
            .add_systems(Update, show);
        let kit = crate::shellkit::controls::Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1280.0, 720.0), TextSize::M),
            language: baylee_client_core::Lang::En,
        };
        let status = {
            let state = LobbyState::new();
            {
                let mut commands = app.world_mut().commands();
                let column = commands
                    .spawn(Node {
                        width: px_fixed(760.0),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .id();
                let mut out = Out {
                    commands: &mut commands,
                    kit,
                    lang: Lang::En,
                    column,
                    menu: None,
                    said: baylee_client_core::settings_map::Scope::Device,
                    signed_in: false,
                    asked: false,
                };
                let holder = block(&mut out, &state);
                commands.entity(column).add_child(holder);
            }
            app.world_mut().flush();
            app.world_mut()
                .query::<(Entity, &Readout)>()
                .iter(app.world())
                .find_map(|(e, r)| (*r == Readout::Status).then_some(e))
                .expect("status readout")
        };

        for (lang, expected) in [(Lang::En, "Off"), (Lang::De, "Aus")] {
            app.world_mut()
                .resource_mut::<LobbyState>()
                .lobby
                .set_lang(lang);
            app.world_mut().resource_mut::<FillBoard>().progress.status = Status::Off;
            app.update();
            app.update();
            assert_eq!(app.world().get::<Text>(status).unwrap().0, expected);
            let size = app
                .world()
                .get::<ComputedNode>(status)
                .expect("laid out")
                .size();
            assert!(
                size.y > 0.0 && size.y < kit.m.text * 1.9,
                "{lang:?} '{expected}' wrapped vertically: size={size:?}, line_size={}",
                kit.m.text
            );
        }
    }
}
