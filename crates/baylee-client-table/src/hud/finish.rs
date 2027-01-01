//! The result beside its evidence. A landscape and an emblem frame the
//! engine's verdict. The last public view supplies each player's status.
//! The summary can scroll independently of the book on a small display.
//! We create the result once at `OnEnter(DuelPhase::Finished)`. Filters,
//! folds, citations, assistant and responsive layout stay live until exit.
//!
//! # Two plugins, one composition
//!
//! The verdict is the *duel's* to say and the way out is the *shell's*:
//! `DuelPlugin` is meant to be embeddable in an application that already has a
//! front door, and it cannot know whether there is a lobby behind it. So this
//! draws the sheet and leaves one row in it marked [`FinishExits`], and
//! `lobby::ui::spawn_leave_button` puts its buttons there when a lobby is what
//! is behind this duel. The row has a **fixed height** so that the sheet does
//! not reflow when those buttons land a frame later. A launch handed a
//! `SeatTicket` adds no `LobbyPlugin` at all (`main.rs`), and then the row
//! stays empty — which is honest, because that client has nowhere to go
//! either.
//!
//! The **keyboard** way out is the shell's for the same reason and lives
//! beside those buttons, in `lobby::systems::leave_keys`: `DuelSet::Input`
//! runs only in `DuelPhase::Playing`, so every binding is off while this
//! sheet is up, and for a while that made it the one screen a keyboard could
//! reach and not leave. It reads the row rather than a list of its own, so
//! the two cases above stay one rule.
//!
//! The second pane uses the log panel's own virtual rows. The wheel and
//! log search keep working after `Playing` without enabling gameplay input.

use super::ledge::log::{
    LOG_CLOSE, LOG_HIT, LOG_ROW_GAP, LineInks, LogFollow, LogTexts, Paint, assistant, insights,
    media, scrollbar, search, virtual_list, wording,
};
#[allow(clippy::wildcard_imports)] // the HUD's own vocabulary
use super::*;
use baylee_client_core::interaction::{ending_reason, table_losses, verdict};
use bevy::picking::events::PointerClick;
use bevy::text::LineHeight;
use bevy::ui::ScrollPosition;
mod result;

/// A broad two-column reading surface. Narrow displays stack the panes.
const SHEET_W: f32 = 1090.0;

/// Total side margin on smaller displays.
const SHEET_AIR: f32 = 40.0;

/// The verdict, in logical pixels.
///
/// Nothing else on this overlay is drawn above twenty, which is the point:
/// the largest thing the client ever has to say is the sentence that ends the
/// game.
const VERDICT_PT: f32 = 32.0;

/// Its line height, as a multiple of the size. A headline set at the body
/// text's leading looks like body text that was enlarged by accident.
const VERDICT_LEADING: f32 = 1.15;

/// The line under it.
const REASON_PT: f32 = 16.0;

/// The air between the verdict and the reason.
const REASON_GAP: f32 = 10.0;

/// Why each seat that is out lost, one line apiece under the reason (#83).
///
/// Below the reason and smaller than it, upright where it is italic: the
/// reason is the table's one sentence about how the game was decided, and
/// these are facts about single seats, several of them at a table of four.
const LOSS_PT: f32 = 15.0;

/// The air above each loss line.
const LOSS_GAP: f32 = 4.0;

/// The air between the sheet's prose and the way out of it.
const EXITS_GAP: f32 = 16.0;

/// How tall the exits row is held, whether or not anything has arrived in it.
///
/// Reserve the row even on the first frame, before the shell inserts buttons.
pub(crate) const EXITS_H: f32 = 40.0;

/// The game log's lines: the size the losses are read at, because on this
/// sheet the log is read, not glanced at.
const LOG_PT: f32 = LOSS_PT;

/// A turn's heading in it, quieter than a line: the size the shelf's
/// labels are set at.
const LOG_TURN_PT: f32 = 13.0;

/// How tall the log's box gets, at most. A few turns, and the rest a scroll
/// away: the verdict stays the thing this sheet is about.
const LOG_BOX_H: f32 = 480.0;

/// Between the log's caption and its box.
const LOG_CAPTION_GAP: f32 = 6.0;

/// The air inside the box.
const LOG_PAD: f32 = 8.0;

/// The log's lines in the sheet's inks, settling with it.
const SHEET_INKS: LineInks = LineInks {
    line_pt: LOG_PT,
    turn_pt: LOG_TURN_PT,
    ink: palette::INK,
    soft: palette::LOG_SOFT,
    link: palette::CANDLE,
    rule: palette::LOG_GLASS_RULE,
    paint: settle,
};

/// How far above its resting place the sheet starts.
///
/// It settles; it does not slide. Twelve pixels is a sheet coming to rest on
/// a table, and anything more is a panel flying in.
const SHEET_LIFT: f32 = 12.0;

/// The end screen's root. One per finished game, taken down on the way out.
#[derive(Component)]
pub struct FinishRoot;

/// The sheet itself, which is the one node that moves.
#[derive(Component)]
pub struct FinishSheet;

/// The full-window input shield: nothing below the end screen answers a click.
#[derive(Component)]
pub struct FinishInputVeil;

/// The row an embedding shell puts its exits in.
///
/// A marker rather than a callback because the two plugins do not know each
/// other and must not have to: the duel says *where* a way out belongs in this
/// composition, and whoever owns the screen after this duel says what the ways
/// out are.
#[derive(Component)]
pub struct FinishExits;

/// Empty until the embedding shell binds a ranked match to this verdict.
#[derive(Component)]
pub struct FinishRatings;

/// The game log's scrolling list on the sheet.
#[derive(Component, Debug)]
pub struct FinishLog {
    rows: virtual_list::VirtualLog,
    lang: Lang,
    controls: Entity,
    texts: Option<u64>,
    search: search::FilterRevision,
    empty: bool,
}

/// A node of this sheet, and the colour it rests at.
///
/// The resting colour has to be *remembered* rather than read back off the
/// node: one frame into the fade the node is carrying the faded value, and
/// taking that as the base is how a thing fades to nothing and stays there.
/// A node may carry two of these at once — the sheet has a fill and a border
/// — so all four channels are one component.
#[derive(Component, Clone, Copy)]
pub struct Settling {
    /// [`BackgroundColor`] at rest.
    fill: Option<Color>,
    /// [`BorderColor`] at rest.
    border: Option<Color>,
    /// [`TextColor`] at rest.
    ink: Option<Color>,
    /// [`ImageNode`]'s tint at rest — the parchment grain.
    grain: Option<Color>,
}

impl Settling {
    const NONE: Self = Self {
        fill: None,
        border: None,
        ink: None,
        grain: None,
    };

    /// A surface with an edge.
    const fn panel(fill: Color, border: Color) -> Self {
        Self {
            fill: Some(fill),
            border: Some(border),
            ..Self::NONE
        }
    }

    /// A line of text.
    const fn ink(ink: Color) -> Self {
        Self {
            ink: Some(ink),
            ..Self::NONE
        }
    }

    /// A rule, which is a border alone.
    const fn edge(border: Color) -> Self {
        Self {
            border: Some(border),
            ..Self::NONE
        }
    }

    /// A surface with no edge: the log's scrollbar.
    const fn fill(fill: Color) -> Self {
        Self {
            fill: Some(fill),
            ..Self::NONE
        }
    }

    /// The grain laid over a sheet, which is an image and is tinted white.
    const fn grain() -> Self {
        Self {
            grain: Some(Color::WHITE),
            ..Self::NONE
        }
    }
}

/// A colour on this sheet: clear at first, and remembered for the veil to
/// raise ([`settle_the_sheet`]). What the log's rows are painted with here.
fn settle(node: &mut EntityCommands, paint: Paint) {
    match paint {
        Paint::Ink(colour) => {
            node.insert((TextColor(colour.with_alpha(0.0)), Settling::ink(colour)))
        }
        Paint::Rule(colour) => node.insert((
            BorderColor::all(colour.with_alpha(0.0)),
            Settling::edge(colour),
        )),
        Paint::Fill(colour) => node.insert((
            BackgroundColor(colour.with_alpha(0.0)),
            Settling::fill(colour),
        )),
    };
}

/// Builds the screen, if there is a result to build it from.
///
/// `fonts` is optional for the reason every other drawing system
/// here takes them so: a headless test app runs `Startup` without a renderer,
/// and a screen that panicked rather than drawing nothing would make every
/// such test a test about the GPU.
#[allow(clippy::too_many_arguments)] // a Bevy system
pub fn spawn_finish(
    mut commands: Commands,
    duel: Res<crate::Duel>,
    settings: Res<crate::settings::ClientSettings>,
    fonts: Option<Res<UiFonts>>,
    lights: Option<ResMut<Assets<crate::ambience::finale::Light>>>,
    behind: Option<Res<crate::outside::Behind>>,
) {
    // A local Advent puzzle says how it ended in its own overlay.
    if behind.is_some_and(|b| b.advent_puzzle) {
        return;
    }
    let (Some(result), Some(fonts)) = (duel.ending(), fonts) else {
        return;
    };
    // The seat and its team, the same way the prompt bar used to find them: a
    // `Victor::Team` is answered by one comparison, and the seat's own team is
    // in the roster, which no view carries.
    let statics = duel.told_statics();
    if statics.is_none() && duel.closed.is_none() {
        // No roster, so no way to say whose win this is. That is a game that
        // never really started, and a screen telling a player who never sat
        // down that they lost would be worse than no screen.
        return;
    }
    // A technical interruption may precede the roster. Its sheet names no
    // player or result, so no invented roster is needed to explain the exit.
    let seat = statics.map_or(PlayerId::new(0), |statics| statics.your_seat);
    let team = duel.my_team();
    let lang = Lang::of(&settings.lang);

    let root = spawn_finish_root(&mut commands);
    let style = result::Style::for_game(&duel, *result);
    let local = duel.result_for(seat, *result);

    let sheet = commands
        .spawn((
            FinishSheet,
            Visibility::Inherited,
            Node {
                width: percent(100),
                max_width: px(SHEET_W),
                max_height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect {
                    left: px(22),
                    right: px(22),
                    top: px(35),
                    bottom: px(18),
                },
                border: UiRect::all(px(1)),
                border_radius: sheet_radius(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
            palette::elevation_sheet(),
            Settling::panel(palette::LOG_GLASS_BOTTOM, style.ink.with_alpha(0.5)),
            UiTransform::from_translation(Val2::px(0.0, SHEET_LIFT)),
            // Above the veil, which is its **sibling** under this root and
            // would otherwise be painted over it: `ui_stack_system` orders
            // siblings by `ZIndex`, and a node with none is a zero against
            // the veil's three. The ladder in `hud` says what that costs —
            // "the veil is the hinge: what is below it goes dark, what is
            // above it stays lit" — and this sheet was below it, drawn at
            // thirty per cent of the paper it is written on.
            ZIndex(Z_SHEET),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(sheet);
    if duel.closed.is_none()
        && !duel.watching
        && let Some(won) = baylee_client_core::interaction::outcome(&local, seat, team).won()
        && let Some(mut lights) = lights
    {
        crate::ambience::finale::stage(&mut commands, &mut lights, root, sheet, won);
    }

    let columns = result::columns(&mut commands, sheet, style, !duel.log.is_empty());
    result::emblem(&mut commands, &fonts, columns.summary, style);
    write_the_verdict(
        &mut commands,
        &fonts,
        columns.summary,
        style,
        Said {
            lang,
            result: &local,
            seat,
            team,
            losses: result_lines(lang, duel.view.as_ref(), statics, seat),
            watched: statics
                .and_then(|statics| spectators_verdict(lang, *result, statics, duel.watching)),
            closed: duel.closed.as_ref(),
        },
    );

    if duel.closed.is_none() && !duel.watching && duel.replay.is_none() {
        commands.entity(columns.summary).with_child((
            FinishRatings,
            Node::default(),
            Pickable::IGNORE,
        ));
    }
    result::roster(&mut commands, &fonts, columns.summary, &duel, *result, lang);
    // The roster shares the verdict's fade, including its portraits and
    // status chips. Otherwise they flash at full strength on the first frame.
    commands.queue(move |world: &mut World| capture_colours(world, columns.summary));
    if let Some(log) = columns.log {
        write_the_log(&mut commands, &fonts, log, lang, &duel);
    }

    let exits = commands
        .spawn((
            FinishExits,
            Node {
                width: percent(100),
                height: px(EXITS_H),
                // Its own height in a window of any height: a short one
                // takes its room out of the log above.
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                column_gap: px(BUTTON_GAP),
                justify_content: JustifyContent::Center,
                margin: UiRect::top(px(EXITS_GAP)),
                ..default()
            },
            // The row itself answers nothing; a button put in it brings its
            // own `Pickable`.
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(sheet).add_child(exits);
}

/// The finish root and the two veils between the live table and its sheet.
fn spawn_finish_root(commands: &mut Commands) -> Entity {
    let root = commands
        .spawn((
            FinishRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                padding: UiRect::new(
                    px(SHEET_AIR / 2.0),
                    px(SHEET_AIR / 2.0),
                    px(52.0),
                    px(SHEET_AIR / 2.0),
                ),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            // A **root**, so this is ordered against other roots and not
            // against `HudRoot`'s children: `ui_stack_system` sorts roots by
            // `(GlobalZIndex, ZIndex)` and then walks each subtree. Every
            // other root in this client sits at `GlobalZIndex(0)` — the seat
            // bars at -1 — so one is enough to stand over all of them, and it
            // says what it means instead of continuing the ladder of `ZIndex`
            // numbers that only ever order siblings. Two things stand over
            // it on purpose: a preview opened from this sheet's log
            // ([`G_PREVIEW_OVER_FINISH`]) and the report button and form
            // (`crate::report`), which are over everything.
            GlobalZIndex(G_FINISH),
            Pickable::IGNORE,
        ))
        .id();

    // The same veil a zone dialog draws, from the same constructor and
    // painted by the same system: `tray::dim_the_table` now has a finished
    // game as its second reason to darken a table. The board stays visible
    // through it, because the board is the evidence for what the sheet says.
    let veil = super::tray::spawn_veil(commands);
    commands.entity(root).add_child(veil);
    let input_veil = commands
        .spawn((
            FinishInputVeil,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                ..default()
            },
            Pickable {
                should_block_lower: true,
                is_hoverable: true,
            },
        ))
        .observe(|mut click: On<PointerClick>| {
            click.propagate(false);
        })
        .id();
    commands.entity(root).add_child(input_veil);
    root
}

/// The public deal, if there was one, followed by the reasons for each loss.
fn result_lines(
    lang: Lang,
    view: Option<&baylee_view::PlayerView>,
    statics: Option<&baylee_view::GameStatic>,
    seat: PlayerId,
) -> Vec<String> {
    let Some(view) = view else {
        return Vec::new();
    };
    let mut lines = table_losses(lang, view, statics, seat);
    if let Some(division) = view.table.and_then(|table| table.division) {
        for team in (1..=8_u8).rev() {
            let names: Vec<_> = view
                .seats
                .iter()
                .filter(|s| division.team(s.player) == Some(team))
                .map(|s| baylee_client_core::i18n::seat_name(lang, statics, s.player))
                .collect();
            if !names.is_empty() {
                let label = Phrase::ArrivalTeam.fill(lang, &[&team.to_string()]);
                lines.insert(0, format!("{label} · {}", names.join(", ")));
            }
        }
    }
    if let Some(traitor) = view.table.and_then(|table| table.final_traitor) {
        let name = baylee_client_core::i18n::seat_name(lang, statics, traitor);
        lines.insert(0, format!("{} · {name}", Phrase::RoleTraitor.text(lang)));
    }
    lines
}

/// Everything the sheet has to say, and who is reading it.
///
/// One argument rather than four, because `spawn_finish` already passes a
/// `Commands`, a font set and the sheet to hang them on, and seven is where
/// this workspace stops counting parameters as readable.
struct Said<'a> {
    lang: Lang,
    result: &'a baylee_engine::win::GameResult,
    seat: baylee_core::ids::PlayerId,
    team: Option<u8>,
    /// [`result_lines`], including the Traitor's name at a role table.
    losses: Vec<String>,
    /// The verdict as a spectator reads it, who neither won nor lost.
    watched: Option<String>,
    /// Why an admin ended the game, when one did: then nobody won or lost,
    /// and the sheet says that instead.
    closed: Option<&'a crate::host::Closure>,
}

/// Who won, named, for a spectator (`docs/protocol/watching.md`
/// §"Spectators (protocol 26)"): seat 0's verdict would tell them they
/// had won or lost. `None` for a seat, whose verdict is its own.
fn spectators_verdict(
    lang: Lang,
    result: baylee_engine::win::GameResult,
    statics: &baylee_view::GameStatic,
    watching: bool,
) -> Option<String> {
    use baylee_engine::win::Victor;
    watching.then(|| match result.winner {
        None => Phrase::TheGameIsADraw.text(lang).to_string(),
        Some(Victor::Player(p)) => Phrase::LogWonOne.fill(lang, &[statics.seat_name(p)]),
        Some(Victor::Team(n)) => Phrase::TheirTeamWon.fill(lang, &[&n.to_string()]),
        Some(Victor::Seats(seats)) => {
            let names = seats
                .iter()
                .map(|p| statics.seat_name(p))
                .collect::<Vec<_>>();
            let names = match names.split_last() {
                Some((last, rest)) if !rest.is_empty() => {
                    Phrase::LogAnd.fill(lang, &[&rest.join(", "), last])
                }
                _ => names.join(", "),
            };
            Phrase::LogWonMany.fill(lang, &[&names])
        }
    })
}

/// The verdict, and the line under it when there is one.
fn write_the_verdict(
    commands: &mut Commands,
    fonts: &UiFonts,
    sheet: Entity,
    style: result::Style,
    said: Said,
) {
    let Said {
        lang,
        result,
        seat,
        team,
        losses,
        watched,
        closed,
    } = said;
    let said = match closed {
        Some(crate::host::Closure::Admin(_)) => Phrase::GameClosedVerdict.text(lang).to_string(),
        Some(crate::host::Closure::Interrupted) => {
            Phrase::LocalGameInterruptedVerdict.text(lang).to_string()
        }
        None => watched.unwrap_or_else(|| verdict(lang, result, seat, team)),
    };
    let headline = commands
        .spawn((
            Text::new(said),
            // The one place this client asks a face for a weight, and Faustina
            // is the one it can ask: Alegreya Sans ships as static cuts,
            // where `weight` reaches nothing at all.
            super::tf_serif(fonts, VERDICT_PT, 600),
            LineHeight::RelativeToFont(VERDICT_LEADING),
            Node {
                max_width: percent(100),
                flex_shrink: 0.0,
                ..default()
            },
            TextColor(Color::NONE),
            Settling::ink(style.ink),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(sheet).add_child(headline);

    // A draw gets no second line at all, gap included — `ending_reason`
    // refuses it, because the only thing it could say is the verdict again.
    let reason = match closed {
        Some(crate::host::Closure::Admin(why)) if why == "Stopped by the administration" => {
            Some(Phrase::ManageEndClosed.text(lang).to_owned())
        }
        Some(crate::host::Closure::Admin(why)) => Some(Phrase::GameClosedReason.fill(lang, &[why])),
        Some(crate::host::Closure::Interrupted) => {
            Some(Phrase::LocalGameInterrupted.text(lang).to_string())
        }
        None => ending_reason(lang, result),
    };
    if let Some(reason) = reason {
        let line = commands
            .spawn((
                Text::new(reason),
                tf_italic(fonts, REASON_PT),
                TextColor(Color::NONE),
                Settling::ink(palette::INK),
                TextLayout::justify(Justify::Center),
                Node {
                    margin: UiRect::top(px(REASON_GAP)),
                    max_width: percent(100),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(sheet).add_child(line);
    }

    // Why each seat went out, and who answered its last decision (#83). The
    // first gap is the reason's, so a draw, which has no reason line, still
    // sets its losses apart from the verdict.
    for (at, loss) in losses.into_iter().enumerate() {
        let line = commands
            .spawn((
                FinishLoss,
                Text::new(loss),
                tf(fonts, LOSS_PT),
                TextColor(Color::NONE),
                Settling::ink(palette::LOG_SOFT),
                TextLayout::justify(Justify::Center),
                Node {
                    margin: UiRect::top(px(if at == 0 { REASON_GAP } else { LOSS_GAP })),
                    max_width: percent(100),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(sheet).add_child(line);
    }
}

fn log_caption(commands: &mut Commands, fonts: &UiFonts, lang: Lang, count: usize) -> Entity {
    let ask = assistant(commands, fonts, (lang, LOG_CLOSE));
    commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                flex_shrink: 0.0,
                padding: UiRect::all(px(LOG_PAD)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(format!("{}  ·  {count}", Phrase::GameLogTitle.text(lang))),
            tf(fonts, LOG_PT),
            TextColor(palette::INK),
            Pickable::IGNORE,
        ))
        .add_child(ask)
        .id()
}

fn seen_link(commands: &mut Commands, fonts: &UiFonts, caption: Entity, lang: Lang, duel: &Duel) {
    if let Some(player) = duel
        .view
        .as_ref()
        .and_then(|v| v.seats.iter().find(|s| s.player != v.seat))
    {
        let button = super::tray::chips::chip(commands, false);
        commands
            .entity(button)
            .insert(super::MenuButton {
                action: super::MenuAction::Reveal(baylee_client_core::reveals::Action::Book(
                    player.player,
                    false,
                )),
            })
            .with_child((
                Text::new(Phrase::SeenBook.text(lang)),
                tf(fonts, LOG_PT),
                TextColor(palette::INK),
                Pickable::IGNORE,
            ));
        commands.entity(caption).insert_children(1, &[button]);
    }
}

/// The finished book starts at the top. Only search, filter and fold
/// changes affect its contents once the engine has sent the last entry.
fn write_the_log(commands: &mut Commands, fonts: &UiFonts, sheet: Entity, lang: Lang, duel: &Duel) {
    let caption = log_caption(commands, fonts, lang, duel.log.len());
    seen_link(commands, fonts, caption, lang, duel);
    let controls = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                padding: UiRect::vertical(px(LOG_PAD)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(palette::LOG_GLASS_TOP),
        ))
        .id();
    commands.queue(move |world: &mut World| capture_colours(world, caption));
    // Pickable, unlike everything else on the sheet: the wheel is aimed at
    // what is under the pointer, and the rows under it pass it up to here.
    let log = FinishLog {
        rows: virtual_list::VirtualLog::default(),
        lang,
        controls,
        texts: None,
        search: search::FilterRevision::default(),
        empty: false,
    };
    let list = commands
        .spawn((
            log,
            LogFollow {
                stuck: false,
                set: 0.0,
                unseen: false,
            },
            Scrolls,
            ScrollPosition::default(),
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                min_width: px(0),
                row_gap: px(LOG_ROW_GAP),
                overflow: Overflow::scroll_y(),
                ..default()
            },
        ))
        .id();
    let bar = scrollbar(
        commands,
        list,
        (
            palette::LOG_GLASS_EDGE.with_alpha(0.45),
            palette::CANDLE.with_alpha(0.8),
        ),
        settle,
    );
    commands.entity(bar).insert((
        crate::hud::ledge::log::OnDemandScrollbar(list),
        Visibility::Hidden,
    ));
    let mut frame = commands.spawn((
        Node {
            width: percent(100),
            height: px(LOG_BOX_H),
            flex_grow: 1.0,
            // Overrides the least a flex item may be, which would otherwise
            // be its content: the box is what gives way in a short window.
            min_height: px(0),
            flex_direction: FlexDirection::Row,
            column_gap: px(4),
            margin: UiRect::top(px(LOG_CAPTION_GAP)),
            padding: UiRect::all(px(LOG_PAD)),
            border: UiRect::all(px(1)),
            border_radius: btn_radius(),
            ..default()
        },
        Pickable::IGNORE,
    ));
    frame.insert((
        BackgroundColor(Color::NONE),
        BorderColor::all(Color::NONE),
        Settling::panel(palette::LOG_GLASS_BOTTOM, palette::PARCHMENT_EDGE),
    ));
    let frame = frame.add_children(&[list, bar]).id();
    commands
        .entity(sheet)
        .add_children(&[caption, controls, frame]);
}

/// Shared live controls and thumbnails have their own colours. Enrol them
/// once in the sheet's fade while it rises, never scanning the settled UI.
fn capture_colours(world: &mut World, root: Entity) {
    let Ok(node) = world.get_entity(root) else {
        return;
    };
    let children: Vec<_> = node
        .get::<Children>()
        .into_iter()
        .flat_map(bevy::ecs::relationship::RelationshipTarget::iter)
        .collect();
    if !node.contains::<Settling>() {
        let colours = Settling {
            fill: node.get::<BackgroundColor>().map(|c| c.0),
            border: node.get::<BorderColor>().map(|c| c.top),
            ink: node.get::<TextColor>().map(|c| c.0),
            grain: node.get::<ImageNode>().map(|c| c.color),
        };
        world.entity_mut(root).insert(colours);
    }
    for child in children {
        capture_colours(world, child);
    }
}

/// Mounts only the end log's visible window and keeps it in step with the
/// wheel. Unlike the live panel it starts at the top and never follows new
/// lines: the finished book does not grow.
#[allow(clippy::too_many_arguments)] // Bevy system
pub fn sync_finish_log(
    mut commands: Commands,
    fonts: Option<Res<UiFonts>>,
    duel: Res<crate::Duel>,
    settings: Res<crate::settings::ClientSettings>,
    search: Option<Res<search::LogSearch>>,
    texts: Option<Res<crate::cardtext::CardTexts>>,
    veil: Option<Res<Veil>>,
    mut lists: Query<(Entity, &mut FinishLog, &mut LogFollow, &mut ScrollPosition)>,
    nodes: Query<&ComputedNode>,
    mut spacers: Query<&mut Node, With<virtual_list::LogSpacer>>,
    folds: Option<Res<super::LogFolds>>,
    citations: Option<Res<crate::LogCitations>>,
    mut bars: Query<
        (&crate::hud::ledge::log::OnDemandScrollbar, &mut Visibility),
        Without<crate::hud::LogPanel>,
    >,
) {
    crate::hud::ledge::log::sync_on_demand_scrollbars(&mut bars, &nodes);
    let Some(fonts) = fonts else {
        return;
    };
    let fallback = search::LogSearch::default();
    let generation = texts.as_ref().map_or(0, |t| t.generation());
    let search = search.as_deref().unwrap_or(&fallback);
    for (list, mut log, mut follow, mut scroll) in &mut lists {
        let log = log.bypass_change_detection();
        let lang = log.lang;
        let lookup = LogTexts(texts.as_deref());
        let words = wording(&duel, lang, &lookup);
        if log.texts != Some(generation) || log.search != search.revision() {
            if log.texts.is_none() || !log.search.same_buttons(&search.revision()) {
                let controls = search::controls(&mut commands, &fonts, (lang, LOG_HIT), search);
                let topics = insights::topics(&mut commands, &fonts, (lang, LOG_HIT), search.topic);
                commands
                    .entity(log.controls)
                    .despawn_children()
                    .add_children(&[controls, topics]);
            }
            let chosen_anew = log.texts.is_none() || log.search != search.revision();
            log.search = search.revision();
            let entries = if search.active() {
                search.results(
                    &duel,
                    duel.log.lines_whole(&words),
                    texts.as_deref(),
                    &settings,
                )
            } else {
                virtual_list::entries(&duel.log.lines(&words)).0
            };
            log.texts = Some(generation);
            if chosen_anew || log.empty || entries.is_empty() {
                commands.entity(list).despawn_children();
                log.rows.reset();
                log.empty = entries.is_empty();
                if log.empty {
                    commands.entity(list).with_child((
                        Text::new(Phrase::PanelLogNoMatches.text(lang)),
                        tf(&fonts, LOG_PT),
                        TextColor(palette::LOG_SOFT),
                        Pickable::IGNORE,
                    ));
                }
                log.rows.replace(entries);
                scroll.y = 0.0;
                follow.set = 0.0;
            } else {
                // A card's text can still arrive after the last turn: the
                // same lines in other words, read on where they were.
                log.rows.reword(entries, scroll.y);
            }
        }
        if veil.as_ref().is_some_and(|v| v.lit < 1.0) {
            let toolbar = log.controls;
            commands.queue(move |world: &mut World| capture_colours(world, toolbar));
        }
        if log.empty {
            if veil.as_ref().is_some_and(|v| v.lit < 1.0) {
                commands.queue(move |world: &mut World| capture_colours(world, list));
            }
            continue;
        }
        let mut next_follow = *follow;
        let mut next_scroll = scroll.clone();
        if !search.active()
            && let Some(folds) = &folds
        {
            log.rows.fold_with(folds, next_scroll.y);
        }
        log.rows.cite(citations.as_deref(), &mut next_follow);
        log.rows.sync(
            &mut commands,
            list,
            &fonts,
            lang,
            Some(&words),
            &SHEET_INKS,
            &mut next_follow,
            &mut next_scroll,
            &nodes,
            &mut spacers,
            &mut |_, line, _, row| media::draw(row, line, &duel, &fonts, &words),
        );
        if veil.as_ref().is_some_and(|v| v.lit < 1.0) {
            commands.queue(move |world: &mut World| capture_colours(world, list));
        }
        follow.set_if_neq(next_follow);
        if scroll.0 != next_scroll.0 {
            *scroll = next_scroll;
        }
    }
}

/// One line of [`table_losses`] on the sheet.
#[derive(Component)]
pub struct FinishLoss;

/// Every colour channel a settling node might carry.
///
/// A named shape rather than the tuple written out at the query, which clippy
/// is right to refuse: five `Option`s in a row say nothing about what they are
/// for.
type Painted = (
    Ref<'static, Settling>,
    Option<&'static mut BackgroundColor>,
    Option<&'static mut BorderColor>,
    Option<&'static mut TextColor>,
    Option<&'static mut ImageNode>,
);

/// Settles the sheet as the veil rises.
///
/// It reads [`Veil::lit`] rather than easing anything of its own, which is
/// what makes the two one movement instead of two that could disagree: the
/// veil's rate, its resting point and its `reduce_motion` shortcut are the
/// sheet's as well, and nothing had to be told a transition is happening.
/// The same shape `sky::table_light` uses for the felt.
///
/// A colour is written only when it differs, which is every frame of the
/// fade and none after it: the log puts thousands of spans on this sheet in
/// a long game, and a write to each on every frame would mark every one of
/// them changed for as long as the sheet stands.
///
/// The exits are deliberately **not** settled. They belong to another plugin
/// and carry `ambience::Feel`, which owns their `BackgroundColor` from their
/// first frame; two systems writing that component would be two answers to
/// what colour a button is. Inside the fade or arriving after it, they simply
/// appear.
pub fn settle_the_sheet(
    veil: Res<Veil>,
    mut last_lit: Local<Option<f32>>,
    mut presentation: result::Presentation,
    mut nodes: Query<Painted>,
    mut sheets: Query<&mut UiTransform, With<FinishSheet>>,
) {
    let lit = veil.lit.clamp(0.0, 1.0);
    presentation.arrange(lit);
    let steady = last_lit.replace(lit) == Some(lit);
    let at = |colour: Color| colour.with_alpha(colour.alpha() * lit);
    for (settling, fill, border, ink, image) in &mut nodes {
        // A live control owns its colours again after the fade. Reapplying
        // its original tint every frame competes with hover and caret blink.
        if steady && !settling.is_changed() {
            continue;
        }
        if let (Some(colour), Some(mut node)) = (settling.fill, fill) {
            node.set_if_neq(BackgroundColor(at(colour)));
        }
        if let (Some(colour), Some(mut node)) = (settling.border, border) {
            node.set_if_neq(BorderColor::all(at(colour)));
        }
        if let (Some(colour), Some(mut node)) = (settling.ink, ink) {
            node.set_if_neq(TextColor(at(colour)));
        }
        if let (Some(colour), Some(mut node)) = (settling.grain, image)
            && node.color != at(colour)
        {
            node.color = at(colour);
        }
    }
    for mut transform in &mut sheets {
        let translation = Val2::px(0.0, SHEET_LIFT * (1.0 - lit));
        if transform.translation != translation {
            transform.translation = translation;
        }
    }
}

/// Takes it down again — on the way back to the lobby, and on the way to
/// anything else.
pub fn despawn_finish(mut commands: Commands, roots: Query<Entity, With<FinishRoot>>) {
    for root in &roots {
        commands.entity(root).try_despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::PlayerId;
    use baylee_engine::win::{EndReason, GameResult, Victor};

    /// Fonts with no asset server behind them.
    ///
    /// A `Handle::default()` names no asset and draws no glyph, which is
    /// exactly right here: what is under test is the tree — which nodes exist,
    /// what they say and how they fade — and none of that is the GPU's.
    fn fonts() -> UiFonts {
        UiFonts {
            text: Handle::default(),
            medium: Handle::default(),
            bold: Handle::default(),
            italic: Handle::default(),
            medium_italic: Handle::default(),
            serif: Handle::default(),
            serif_italic: Handle::default(),
            icons: Handle::default(),
            mana: Handle::default(),
            signs: Handle::default(),
        }
    }

    fn statics(team: Option<u8>) -> baylee_view::GameStatic {
        baylee_view::GameStatic {
            decision_secs: None,
            reconnect_secs: None,
            table_seed: 0,
            view_version: baylee_view::VIEW_VERSION,
            game_id: "g".into(),
            your_seat: PlayerId::new(0),
            seats: vec![baylee_view::SeatIdentity {
                player: PlayerId::new(0),
                display_name: "me".into(),
                is_ai: false,
                away: false,
                team,
                guest: false,
            }],
            prints: vec![],
        }
    }

    /// A duel that has just ended the given way, with the roster it needs.
    fn ended(result: GameResult, team: Option<u8>) -> crate::Duel {
        crate::Duel {
            statics: Some(statics(team)),
            interaction: Some(over(result)),
            ..crate::Duel::default()
        }
    }

    /// The engine's last word, as `Interaction` holds it.
    fn over(result: GameResult) -> baylee_client_core::Interaction {
        baylee_client_core::Interaction::new(
            baylee_engine::choice::Pending::GameOver(result),
            PlayerId::new(0),
        )
    }

    fn app_at(duel: crate::Duel) -> App {
        let mut app = App::new();
        app.insert_resource(duel)
            .insert_resource(crate::settings::ClientSettings::default())
            .insert_resource(fonts())
            .init_resource::<Veil>()
            .add_systems(
                Update,
                (spawn_finish, sync_finish_log, settle_the_sheet).chain(),
            );
        app.update();
        app
    }

    fn lines(app: &mut App) -> Vec<String> {
        let mut found = app.world_mut().query::<&Text>();
        found.iter(app.world()).map(|t| t.0.clone()).collect()
    }

    #[test]
    fn a_draw_names_the_traitor_even_without_a_reveal() {
        let mut duel = ended(
            GameResult {
                winner: None,
                reason: EndReason::Draw,
            },
            None,
        );
        let mut view = baylee_client_core::test_support::ViewBuilder::new(5)
            .with_hidden_role(baylee_core::preset::Role::Traitor)
            .build();
        view.table.as_mut().unwrap().final_traitor = Some(view.seat);
        view.my_role = None;
        duel.view = Some(view);
        assert!(
            lines(&mut app_at(duel))
                .iter()
                .any(|line| line == "Traitor · me")
        );
    }

    #[test]
    fn local_interruption_before_first_snapshot_shows_no_result_and_a_way_out() {
        let mut duel = crate::Duel::default();
        assert!(crate::close_without_result(
            &mut duel,
            crate::host::Closure::Interrupted
        ));
        let mut app = app_at(duel);
        let said = lines(&mut app);
        assert!(
            said.contains(
                &Phrase::LocalGameInterruptedVerdict
                    .text(Lang::En)
                    .to_string()
            )
        );
        assert!(said.contains(&Phrase::LocalGameInterrupted.text(Lang::En).to_string()));
        assert!(!said.contains(&Phrase::TheGameIsADraw.text(Lang::En).to_string()));
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<FinishExits>>()
                .iter(app.world())
                .count(),
            1
        );
    }

    #[test]
    fn a_won_game_puts_its_verdict_and_its_reason_on_one_sheet() {
        let mut app = app_at(ended(
            GameResult {
                winner: Some(Victor::Player(PlayerId::new(0))),
                reason: EndReason::LastPlayerStanding,
            },
            None,
        ));
        let said = lines(&mut app);
        assert!(
            said.contains(&Phrase::YouWon.text(Lang::En).to_string()),
            "{said:?}"
        );
        assert!(
            said.contains(&Phrase::EndedLastPlayer.text(Lang::En).to_string()),
            "{said:?}"
        );
        let mut roots = app.world_mut().query_filtered::<Entity, With<FinishRoot>>();
        assert_eq!(roots.iter(app.world()).count(), 1);
        let mut exits = app
            .world_mut()
            .query_filtered::<Entity, With<FinishExits>>();
        assert_eq!(
            exits.iter(app.world()).count(),
            1,
            "the shell has nowhere to put a way out"
        );
    }

    /// The one ending whose reason would only say the verdict again.
    #[test]
    fn a_draw_is_one_line_and_not_two() {
        let mut app = app_at(ended(
            GameResult {
                winner: None,
                reason: EndReason::Draw,
            },
            None,
        ));
        let said: Vec<_> = lines(&mut app)
            .into_iter()
            .filter(|s| s != &glyph::INFINITY.to_string())
            .collect();
        assert_eq!(
            said,
            vec![Phrase::TheGameIsADraw.text(Lang::En).to_string()],
            "a draw gets a verdict and nothing under it"
        );
    }

    /// A duel lost to the clock says so, under the table's reason and in
    /// the sheet's own order: the verdict, how the game was decided, why
    /// this seat went out, and that the house answered its last decision.
    /// The winner's seat, still in, gets no line.
    #[test]
    fn a_duel_lost_to_the_clock_says_so_under_the_verdict() {
        let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
        view.seats[0].loss = Some(baylee_view::LossCause::Life);
        view.seats[0].house_answered = Some(baylee_view::HouseAnswer::Clock);
        view.seats[1].house_answered = Some(baylee_view::HouseAnswer::Clock);
        let mut app = app_at(crate::Duel {
            view: Some(view),
            ..ended(
                GameResult {
                    winner: Some(Victor::Player(PlayerId::new(1))),
                    reason: EndReason::LastPlayerStanding,
                },
                None,
            )
        });
        let mut sheets = app.world_mut().query_filtered::<&Children, With<Scrolls>>();
        let children: Vec<Entity> = sheets
            .single(app.world())
            .expect("one sheet")
            .iter()
            .collect();
        let said: Vec<String> = children
            .iter()
            .filter_map(|child| app.world().get::<Text>(*child).map(|t| t.0.clone()))
            .collect();
        assert_eq!(
            said,
            vec![
                Phrase::YouLost.text(Lang::En).to_string(),
                Phrase::EndedLastPlayer.text(Lang::En).to_string(),
                Phrase::LostLifeYou.text(Lang::En).to_string(),
                Phrase::HouseClockYou.text(Lang::En).to_string(),
            ]
        );
        let mut losses = app.world_mut().query_filtered::<Entity, With<FinishLoss>>();
        assert_eq!(losses.iter(app.world()).count(), 2);
    }

    /// A game with no roster cannot say whose win it is, so it says nothing.
    #[test]
    fn a_game_with_no_roster_draws_no_screen() {
        let mut app = app_at(crate::Duel {
            interaction: Some(over(GameResult {
                winner: Some(Victor::Player(PlayerId::new(0))),
                reason: EndReason::EffectWin,
            })),
            ..crate::Duel::default()
        });
        let mut roots = app.world_mut().query_filtered::<Entity, With<FinishRoot>>();
        assert_eq!(roots.iter(app.world()).count(), 0);
    }

    /// The sheet is spawned invisible and is painted by the veil's own number.
    ///
    /// Both halves matter. A sheet that arrived opaque would need no
    /// `Settling` at all, and a sheet painted from a fade of its own could
    /// drift from the veil it is supposed to arrive with — so the test moves
    /// `Veil::lit` by hand and reads the ink back out.
    #[test]
    fn the_sheet_settles_on_the_veils_own_number() {
        let mut app = app_at(ended(
            GameResult {
                winner: Some(Victor::Player(PlayerId::new(0))),
                reason: EndReason::LastPlayerStanding,
            },
            None,
        ));
        let ink = |app: &mut App| {
            let mut found = app.world_mut().query::<(&Settling, &TextColor)>();
            found
                .iter(app.world())
                .filter(|(s, _)| s.ink == Some(Color::srgb(1.0, 0.81, 0.44)))
                .map(|(_, c)| c.0.alpha())
                .next()
                .expect("a verdict")
        };
        let lift = |app: &mut App| {
            let mut found = app
                .world_mut()
                .query_filtered::<&UiTransform, With<FinishSheet>>();
            found.iter(app.world()).next().expect("a sheet").translation
        };
        assert!(ink(&mut app).abs() < 1e-6, "it is spawned clear");
        assert_eq!(lift(&mut app), Val2::px(0.0, SHEET_LIFT));

        app.world_mut().resource_mut::<Veil>().lit = 0.5;
        app.update();
        let half = ink(&mut app);
        assert!(
            (half - palette::PARCHMENT_INK.alpha() * 0.5).abs() < 1e-6,
            "half way up the veil the ink is half way up too: {half}"
        );
        assert_eq!(lift(&mut app), Val2::px(0.0, SHEET_LIFT * 0.5));

        app.world_mut().resource_mut::<Veil>().lit = 1.0;
        app.update();
        assert!((ink(&mut app) - palette::PARCHMENT_INK.alpha()).abs() < 1e-6);
        assert_eq!(lift(&mut app), Val2::px(0.0, 0.0), "it comes to rest");
    }

    /// A game that has just ended with `lines` lines in its log: a turn's
    /// heading, then mulligans, turn after turn.
    fn logged(lines: u32) -> crate::Duel {
        use baylee_view::{LogEntry, LogEvent, LogTail};
        let view = baylee_client_core::test_support::ViewBuilder::new(2).build();
        let mut duel = crate::Duel {
            view: Some(view.clone()),
            ..ended(
                GameResult {
                    winner: Some(Victor::Player(PlayerId::new(0))),
                    reason: EndReason::LastPlayerStanding,
                },
                None,
            )
        };
        let tail = LogTail {
            from: 0,
            entries: (0..lines)
                .map(|i| LogEntry {
                    step: None,
                    at: 0,
                    turn: i / 3,
                    repeat: 1,
                    event: if i % 3 == 0 {
                        LogEvent::TurnStarted {
                            active: PlayerId::new(0),
                        }
                    } else {
                        LogEvent::Mulliganed {
                            player: PlayerId::new(1),
                        }
                    },
                    phase: None,
                })
                .collect(),
        };
        duel.log.append(&tail, &view);
        duel
    }

    /// Everything under `root`, itself included.
    fn under(app: &App, root: Entity) -> Vec<Entity> {
        let mut out = vec![root];
        let mut at = 0;
        while let Some(&entity) = out.get(at) {
            if let Some(kids) = app.world().get::<Children>(entity) {
                out.extend(kids.iter());
            }
            at += 1;
        }
        out
    }

    fn the_log(app: &mut App) -> Option<Entity> {
        let mut found = app.world_mut().query_filtered::<Entity, With<FinishLog>>();
        found.iter(app.world()).next()
    }

    fn mounted_log_rows(app: &App, list: Entity) -> usize {
        app.world().get::<Children>(list).map_or(0, |kids| {
            kids.iter()
                .filter(|entity| {
                    app.world()
                        .get::<virtual_list::LogSpacer>(*entity)
                        .is_none()
                })
                .count()
        })
    }

    /// The whole log is on the sheet, a row for each line, between why the
    /// seats went out and the way out of the screen.
    #[test]
    fn the_whole_log_stands_between_the_losses_and_the_way_out() {
        let duel = logged(7);
        let expected = duel.log.len();
        let mut app = app_at(duel);
        let list = the_log(&mut app).expect("the log is on the sheet");
        let rows = mounted_log_rows(&app, list);
        assert_eq!(rows, expected, "a row for each of the {expected} lines");

        let mut sheets = app
            .world_mut()
            .query_filtered::<&Children, With<FinishSheet>>();
        let order: Vec<Entity> = sheets
            .single(app.world())
            .expect("one sheet")
            .iter()
            .collect();
        let frame = app.world().get::<ChildOf>(list).expect("a box").parent();
        let exits = order
            .iter()
            .position(|e| app.world().get::<FinishExits>(*e).is_some())
            .expect("the exits");
        let pane = app
            .world()
            .get::<ChildOf>(frame)
            .expect("chronicle")
            .parent();
        let body = app.world().get::<ChildOf>(pane).expect("result").parent();
        let boxed = order.iter().position(|e| *e == body).expect("the box");
        assert_eq!(boxed + 1, exits, "the log stands right above the way out");
        let caption = under(&app, pane);
        for label in [Phrase::GameLogTitle, Phrase::StartAssistant] {
            assert!(caption.iter().any(|e| {
                app.world()
                    .get::<Text>(*e)
                    .is_some_and(|t| t.0.starts_with(label.text(Lang::En)))
            }));
        }
    }

    #[test]
    fn finished_log_shows_and_can_clear_cited_ranges() {
        use crate::{LogCitations, LogMarkKind};
        let mut app = App::new();
        app.insert_resource(logged(7))
            .insert_resource(crate::settings::ClientSettings::default())
            .insert_resource(fonts())
            .add_systems(Startup, spawn_finish)
            .add_systems(Update, sync_finish_log)
            .init_resource::<LogCitations>()
            .init_resource::<super::super::LogFolds>()
            .init_resource::<search::LogSearch>()
            .add_systems(
                Update,
                crate::hud::logpanel::citations::prepare.before(sync_finish_log),
            );
        app.world_mut()
            .resource_mut::<LogCitations>()
            .replace([(1, 2, LogMarkKind::Cause)]);
        app.world_mut().resource_mut::<LogCitations>().jump(1);
        app.update();
        let mark = crate::hud::glyph::LINK.to_string();
        assert_eq!(lines(&mut app).iter().filter(|s| **s == mark).count(), 2);
        app.world_mut().resource_mut::<LogCitations>().clear();
        app.update();
        assert!(!lines(&mut app).contains(&mark));
    }

    /// The words of a search typed during the game stand in the result's
    /// field in their own ink once the sheet has risen, and an empty field's
    /// hint in the placeholder's.
    #[test]
    fn a_search_carried_into_the_result_keeps_the_colour_of_words() {
        for (typed, shown, ink) in [
            ("blocked", "blocked", palette::INK),
            (
                "",
                Phrase::PanelLogSearchHint.text(Lang::En),
                palette::LOG_SOFT,
            ),
        ] {
            let mut app = App::new();
            app.insert_resource(logged(7))
                .insert_resource(crate::settings::ClientSettings::default())
                .insert_resource(fonts())
                .insert_resource(search::LogSearch::holding(typed))
                .insert_resource(Veil { lit: 0.0 })
                .add_systems(Startup, spawn_finish)
                .add_systems(Update, (sync_finish_log, settle_the_sheet).chain());
            crate::shellkit::entry::install::<search::LogSearch>(&mut app);
            for lit in [0.0, 0.3, 0.7, 1.0, 1.0] {
                app.world_mut().resource_mut::<Veil>().lit = lit;
                app.update();
            }
            let mut words = app.world_mut().query::<(&Text, &TextColor)>();
            let found: Vec<_> = words
                .iter(app.world())
                .filter(|(text, _)| text.0 == shown)
                .map(|(_, colour)| colour.0)
                .collect();
            assert_eq!(found, [ink], "{shown}");
        }
    }

    #[test]
    fn focusing_search_keeps_the_result_rows_and_reading_position() {
        use crate::shellkit::entry::Source;
        let mut app = App::new();
        app.insert_resource(logged(180))
            .insert_resource(crate::settings::ClientSettings::default())
            .insert_resource(fonts())
            .init_resource::<search::LogSearch>()
            .add_systems(Startup, spawn_finish)
            .add_systems(Update, sync_finish_log);
        app.update();
        let list = the_log(&mut app).expect("finished book");
        app.world_mut().get_mut::<ScrollPosition>(list).unwrap().y = 820.;
        app.update();
        let before = under(&app, list);
        app.world_mut()
            .resource_mut::<search::LogSearch>()
            .place(0, None);
        app.update();
        assert_eq!(before, under(&app, list));
        assert!((app.world().get::<ScrollPosition>(list).unwrap().y - 820.).abs() < 0.01);
    }

    /// Signed in nowhere, a card's text comes from Scryfall, one at a time
    /// and seconds after the game's last turn. Each one threw whoever read
    /// the log back to its first line.
    #[test]
    fn a_card_text_that_arrives_late_keeps_the_reading_position() {
        use crate::cardtext::{CardTexts, fixture};
        let mut app = App::new();
        app.insert_resource(logged(180))
            .insert_resource(crate::settings::ClientSettings::default())
            .insert_resource(fonts())
            .init_resource::<search::LogSearch>()
            .init_resource::<CardTexts>()
            .add_systems(Startup, spawn_finish)
            .add_systems(Update, sync_finish_log);
        app.update();
        let list = the_log(&mut app).expect("finished book");
        let at = |app: &App| app.world().get::<ScrollPosition>(list).unwrap().y;
        app.world_mut().get_mut::<ScrollPosition>(list).unwrap().y = 820.;
        app.update();
        app.insert_resource(CardTexts::filed(fixture::german(
            "Counterspell",
            "Gegenzauber",
            None,
        )));
        app.update();
        app.update();
        assert!((at(&app) - 820.).abs() < 0.01, "{}", at(&app));
        // Another selection starts at its first line, as before.
        app.world_mut().resource_mut::<search::LogSearch>().topic =
            Some(baylee_client_core::gamelog::Topic::Damage);
        app.update();
        assert!(at(&app).abs() < 0.01, "{}", at(&app));
    }

    #[test]
    fn finished_log_filters_the_same_book_and_restores_it() {
        use baylee_client_core::gamelog::Topic;
        let mut app = App::new();
        app.insert_resource(logged(7))
            .insert_resource(crate::settings::ClientSettings::default())
            .insert_resource(fonts())
            .init_resource::<search::LogSearch>()
            .add_systems(Startup, spawn_finish)
            .add_systems(Update, sync_finish_log);
        app.update();
        let list = the_log(&mut app).expect("finished book");
        assert_eq!(mounted_log_rows(&app, list), 7);
        app.world_mut().resource_mut::<search::LogSearch>().topic = Some(Topic::Damage);
        app.update();
        assert!(lines(&mut app).contains(&Phrase::PanelLogNoMatches.text(Lang::En).to_string()));
        assert_eq!(app.world().resource::<crate::Duel>().log.len(), 7);
        app.world_mut().resource_mut::<search::LogSearch>().topic = None;
        app.update();
        assert_eq!(mounted_log_rows(&app, list), 7);
        assert_eq!(the_log(&mut app), Some(list));
        assert!(!lines(&mut app).contains(&Phrase::PanelLogNoMatches.text(Lang::En).to_string()));
    }

    #[test]
    fn public_result_honours_the_winner_even_with_less_life() {
        let mut duel = logged(7);
        let statics = duel.statics.as_mut().expect("roster");
        statics.seats.push(baylee_view::SeatIdentity {
            player: PlayerId::new(1),
            display_name: "Opponent".into(),
            ..statics.seats[0].clone()
        });
        let view = duel.view.as_mut().expect("view");
        view.seats[0].life = 1;
        view.seats[1].life = 30;
        let mut app = app_at(duel);
        let mut hints = app.world_mut().query::<&Hint>();
        for value in ["1", "30"] {
            assert!(
                hints
                    .iter(app.world())
                    .any(|h| h.0 == Phrase::PlateLife.fill(Lang::En, &[value]))
            );
        }
        let mut icons = app.world_mut().query::<(&Text, &ChildOf)>();
        let crowns: Vec<_> = icons
            .iter(app.world())
            .filter(|(t, _)| t.0 == glyph::CROWN.to_string())
            .map(|(_, parent)| parent.parent())
            .collect();
        assert_eq!(crowns.len(), 1);
        assert_eq!(
            app.world().get::<Hint>(crowns[0]).expect("winner name").0,
            "me"
        );
    }

    #[test]
    fn result_has_distinct_scenes_and_never_awards_a_spectator() {
        use crate::challenge_art::Scene;
        for (winner, watching, expected) in [
            (Some(0), false, Scene::Victory),
            (Some(1), false, Scene::Defeat),
            (None, false, Scene::Night),
            (Some(0), true, Scene::Ranked),
        ] {
            let mut duel = ended(
                GameResult {
                    winner: winner.map(|id| Victor::Player(PlayerId::new(id))),
                    reason: if winner.is_none() {
                        EndReason::Draw
                    } else {
                        EndReason::LastPlayerStanding
                    },
                },
                None,
            );
            duel.watching = watching;
            let mut app = app_at(duel);
            let mut scenes = app.world_mut().query::<&Scene>();
            let scene = scenes.single(app.world()).expect("one scene");
            assert_eq!(
                std::mem::discriminant(scene),
                std::mem::discriminant(&expected)
            );
        }
    }

    #[test]
    fn resizing_stacks_the_same_log_without_recreating_it() {
        let mut app = App::new();
        app.insert_resource(logged(7))
            .insert_resource(crate::settings::ClientSettings::default())
            .insert_resource(fonts())
            .init_resource::<Veil>()
            .add_systems(Startup, spawn_finish)
            .add_systems(Update, (sync_finish_log, settle_the_sheet).chain());
        let window = app.world_mut().spawn(Window::default()).id();
        app.update();
        let list = the_log(&mut app).expect("log");
        for (width, expected) in [
            (1280., FlexDirection::Row),
            (600., FlexDirection::Column),
            (1280., FlexDirection::Row),
        ] {
            app.world_mut()
                .get_mut::<Window>(window)
                .unwrap()
                .resolution
                .set(width, 720.);
            app.update();
            let mut query = app.world_mut().query::<(&result::Pane, &Node)>();
            let (_, body) = query
                .iter(app.world())
                .find(|(pane, _)| **pane == result::Pane::Body)
                .unwrap();
            assert_eq!(body.flex_direction, expected);
            assert_eq!(the_log(&mut app), Some(list));
        }
    }

    /// A long result keeps the whole book in the model, not in the UI tree.
    #[test]
    fn a_long_finish_log_mounts_only_a_bounded_window() {
        let mut app = app_at(logged(500));
        let list = the_log(&mut app).expect("the log is on the sheet");
        assert_eq!(app.world().resource::<crate::Duel>().log.len(), 500);
        assert!(mounted_log_rows(&app, list) <= virtual_list::MAX_MOUNTED);
    }

    /// A game that logged nothing gets no box and no caption over one.
    #[test]
    fn a_game_that_logged_nothing_puts_no_log_on_the_sheet() {
        let mut app = app_at(logged(0));
        assert!(the_log(&mut app).is_none(), "an empty log was boxed");
        assert!(
            !lines(&mut app).contains(&Phrase::GameLogTitle.text(Lang::En).to_string()),
            "a caption over nothing"
        );
    }

    /// Every colour in the log goes on clear and rises with the veil, the
    /// rest of the sheet's way: a log painted at rest would stand fully
    /// inked over a sheet that has not arrived yet.
    #[test]
    fn the_log_settles_with_the_sheet() {
        let mut app = app_at(logged(4));
        let list = the_log(&mut app).expect("the log is on the sheet");
        let frame = app.world().get::<ChildOf>(list).expect("a box").parent();
        let loudest = |app: &App| {
            under(app, frame)
                .into_iter()
                .flat_map(|e| {
                    let world = app.world();
                    [
                        world.get::<TextColor>(e).map(|c| c.0.alpha()),
                        world.get::<BackgroundColor>(e).map(|c| c.0.alpha()),
                        world.get::<BorderColor>(e).map(|c| c.top.alpha()),
                    ]
                })
                .flatten()
                .fold(0.0_f32, f32::max)
        };
        assert!(
            loudest(&app) < 1e-6,
            "the log stood inked before the veil rose: {}",
            loudest(&app)
        );

        app.world_mut().resource_mut::<Veil>().lit = 1.0;
        app.update();
        let inks: Vec<f32> = under(&app, frame)
            .into_iter()
            .filter_map(|e| app.world().get::<TextColor>(e).map(|c| c.0.alpha()))
            .collect();
        assert!(!inks.is_empty(), "the log has no text to settle");
        assert!(
            inks.iter().all(|alpha| *alpha > 0.5),
            "a line stayed clear after the veil rose: {inks:?}"
        );
        let edge = app.world().get::<BorderColor>(frame).expect("a box").top;
        assert!(edge.alpha() > 0.5, "the box's edge stayed clear");
    }

    /// Once the veil is fully lit, another frame writes nothing at all.
    #[test]
    fn a_settled_control_can_blink_and_new_rows_still_appear() {
        let mut app = App::new();
        app.insert_resource(Veil { lit: 1.0 })
            .add_systems(Update, settle_the_sheet);
        let row = || (Settling::ink(Color::WHITE), TextColor(Color::NONE));
        let caret = app.world_mut().spawn(row()).id();
        app.update();
        assert_eq!(app.world().get::<TextColor>(caret).unwrap().0, Color::WHITE);
        app.world_mut()
            .entity_mut(caret)
            .insert(TextColor(Color::NONE));
        let added = app.world_mut().spawn(row()).id();
        app.update();
        assert_eq!(app.world().get::<TextColor>(caret).unwrap().0, Color::NONE);
        assert_eq!(app.world().get::<TextColor>(added).unwrap().0, Color::WHITE);
    }

    #[test]
    fn a_settled_sheet_writes_neither_transform_nor_colours() {
        use bevy::ecs::system::RunSystemOnce;

        fn unchanged<C: Component>(world: &World, entity: Entity) -> bool {
            !world
                .entity(entity)
                .get_ref::<C>()
                .expect("the component under test")
                .is_changed()
        }

        let mut app = App::new();
        app.insert_resource(Veil { lit: 1.0 });
        let sheet = app
            .world_mut()
            .spawn((FinishSheet, UiTransform::default()))
            .id();
        let painted = app
            .world_mut()
            .spawn((
                Settling {
                    fill: Some(Color::WHITE),
                    border: Some(Color::WHITE),
                    ink: Some(Color::WHITE),
                    grain: Some(Color::WHITE),
                },
                BackgroundColor(Color::WHITE),
                BorderColor::all(Color::WHITE),
                TextColor(Color::WHITE),
                ImageNode::default(),
            ))
            .id();
        app.world_mut()
            .run_system_once(settle_the_sheet)
            .expect("the sheet settles");
        app.world_mut().clear_trackers();
        app.world_mut()
            .run_system_once(settle_the_sheet)
            .expect("the settled sheet is read again");
        let world = app.world();
        assert!(unchanged::<UiTransform>(world, sheet));
        assert!(unchanged::<BackgroundColor>(world, painted));
        assert!(unchanged::<BorderColor>(world, painted));
        assert!(unchanged::<TextColor>(world, painted));
        assert!(unchanged::<ImageNode>(world, painted));
    }

    #[test]
    fn the_finished_log_opens_and_closes_the_reveal_notebook_locally() {
        let mut app = App::new();
        app.insert_resource(logged(7))
            .add_message::<bevy::picking::events::PointerClick>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, crate::hud::revealed::finished);
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::AltLeft);
            keys.press(KeyCode::KeyG);
        }
        app.update();
        assert_eq!(
            app.world().resource::<Duel>().reveals.notebook.open,
            Some(PlayerId::new(1))
        );
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(KeyCode::Escape);
        }
        app.update();
        let duel = app.world().resource::<Duel>();
        assert!(duel.reveals.notebook.open.is_none());
        assert!(duel.outbox().is_empty());
    }

    /// The wheel reaches the log in a game in hand or just ended, through
    /// the client's own schedule (`add_input_systems`).
    #[test]
    fn a_wheel_scrolls_the_log_after_the_game() {
        use bevy::input::mouse::MouseScrollUnit;
        use bevy::picking::events::PointerScroll;
        use bevy::picking::pointer::{Location, PointerId};

        use bevy::ecs::system::RunSystemOnce;

        let moved_in = |phase: crate::DuelPhase| {
            let mut app = App::new();
            app.add_plugins(bevy::state::app::StatesPlugin)
                .init_state::<crate::DuelPhase>()
                .add_message::<PointerScroll>()
                .add_message::<bevy::picking::events::PointerClick>()
                .init_resource::<ButtonInput<KeyCode>>()
                .insert_resource(logged(7))
                .insert_resource(crate::settings::ClientSettings::default())
                .insert_resource(fonts())
                .init_resource::<PreviewScroll>();
            app.world_mut()
                .run_system_once(spawn_finish)
                .expect("the sheet is built");
            app.world_mut()
                .run_system_once(sync_finish_log)
                .expect("the log window is mounted");
            crate::add_input_systems(&mut app);
            app.world_mut()
                .resource_mut::<NextState<crate::DuelPhase>>()
                .set(phase);
            app.update();
            let list = the_log(&mut app).expect("the log is on the sheet");
            // Layout never runs here, so the list is told how much of it
            // there is: three windows of it.
            app.world_mut().entity_mut(list).insert(ComputedNode {
                size: Vec2::new(300.0, 300.0),
                content_size: Vec2::new(300.0, 900.0),
                inverse_scale_factor: 1.0,
                ..default()
            });
            // Aimed at a line's sentence, which is what the pointer is over:
            // the row under it and the list under that pass it up.
            let row = app.world().get::<Children>(list).expect("rows")[1];
            let sentence = app.world().get::<Children>(row).expect("a sentence")[0];
            let wheel = crate::test_pointer::aim(
                PointerId::Mouse,
                Location {
                    target: bevy::camera::NormalizedRenderTarget::Window(
                        bevy::window::WindowRef::Primary
                            .normalize(Some(Entity::PLACEHOLDER))
                            .expect("a window reference"),
                    ),
                    position: Vec2::ZERO,
                },
                crate::test_pointer::Scroll {
                    unit: MouseScrollUnit::Line,
                    x: 0.0,
                    y: -1.0,
                    hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                    phase: bevy::input::touch::TouchPhase::Moved,
                },
                sentence,
            );
            app.world_mut()
                .resource_mut::<Messages<PointerScroll>>()
                .write(wheel);
            app.update();
            app.world().get::<ScrollPosition>(list).expect("a list").y > 0.0
        };
        assert!(
            moved_in(crate::DuelPhase::Finished),
            "the end sheet's log did not take the wheel"
        );
        assert!(
            !moved_in(crate::DuelPhase::Opening),
            "the wheel ran before the game did, so the test reads no schedule"
        );
    }

    /// The sheet stands over the veil it brought with it.
    ///
    /// It shipped under it. Both are children of the same root, the veil
    /// carries `Z_VEIL` and the sheet carried none, so the veil was painted
    /// over the whole screen — parchment `(224, 212, 176)` reached the window
    /// as `(125, 116, 94)` and brass `(201, 162, 39)` as `(117, 93, 24)`,
    /// each within a unit of what seventy per cent of `TABLE_VEIL` predicts.
    /// It read as a *dimmer* sheet rather than as a bug, which is exactly why
    /// the ladder is asserted and not merely written down.
    #[test]
    fn the_sheet_stands_over_the_veil_it_brought() {
        let mut app = app_at(ended(
            GameResult {
                winner: Some(Victor::Player(PlayerId::new(0))),
                reason: EndReason::LastPlayerStanding,
            },
            None,
        ));
        let mut sheets = app
            .world_mut()
            .query_filtered::<(&ZIndex, &ChildOf), With<FinishSheet>>();
        let (sheet_z, sheet_parent) = sheets.iter(app.world()).next().expect("a sheet");
        let (sheet_z, sheet_parent) = (sheet_z.0, sheet_parent.parent());
        let mut veils = app
            .world_mut()
            .query_filtered::<(&ZIndex, &ChildOf), With<TableVeil>>();
        let (veil_z, veil_parent) = veils.iter(app.world()).next().expect("a veil");
        let (veil_z, veil_parent) = (veil_z.0, veil_parent.parent());
        assert_eq!(
            sheet_parent, veil_parent,
            "the two are ordered against each other only as siblings"
        );
        assert!(
            sheet_z > veil_z,
            "the veil ({veil_z}) is painted over the sheet ({sheet_z})"
        );
    }

    /// The finished table is evidence, not a set of live controls: replay and
    /// its sheets stay below the result, and the full-window shield keeps a
    /// click from reaching either them or the board. The result's own exits
    /// and scrolling sheet are above that shield.
    #[test]
    fn the_end_screen_covers_replay_and_blocks_input_below_it() {
        const {
            assert!(G_REPLAY_BAR < G_REPLAY_SHEET);
            assert!(G_REPLAY_SHEET < 0);
            assert!(G_FINISH > 0);
        }

        let mut app = app_at(ended(
            GameResult {
                winner: Some(Victor::Player(PlayerId::new(0))),
                reason: EndReason::LastPlayerStanding,
            },
            None,
        ));
        let mut roots = app
            .world_mut()
            .query_filtered::<&GlobalZIndex, With<FinishRoot>>();
        assert_eq!(roots.single(app.world()).expect("one end root").0, G_FINISH);

        let mut shields = app
            .world_mut()
            .query_filtered::<(&Pickable, &ChildOf, Option<&ZIndex>), With<FinishInputVeil>>();
        let (pickable, parent, shield_z) = shields.single(app.world()).expect("one input shield");
        assert!(pickable.should_block_lower);
        assert!(pickable.is_hoverable);
        let parent = parent.parent();
        let shield_z = shield_z.map_or(0, |z| z.0);

        let mut sheets = app
            .world_mut()
            .query_filtered::<(&ZIndex, &ChildOf), With<FinishSheet>>();
        let (sheet_z, sheet_parent) = sheets.single(app.world()).expect("one sheet");
        let (sheet_z, sheet_parent) = (sheet_z.0, sheet_parent.parent());
        assert_eq!(parent, sheet_parent);
        assert!(sheet_z > shield_z);
    }

    #[test]
    fn finish_root_clears_top_banner_and_sizes_sheet_responsively() {
        let mut app = app_at(ended(
            GameResult {
                winner: Some(Victor::Player(PlayerId::new(0))),
                reason: EndReason::LastPlayerStanding,
            },
            None,
        ));
        let root_node = app
            .world_mut()
            .query_filtered::<&Node, With<FinishRoot>>()
            .single(app.world())
            .expect("one finish root");
        assert!(
            matches!(root_node.padding.top, Val::Px(top) if top >= TOP_CLEAR),
            "FinishRoot top padding must clear the replay/spectator banner: {:?}",
            root_node.padding
        );
        let sheet_node = app
            .world_mut()
            .query_filtered::<&Node, With<FinishSheet>>()
            .single(app.world())
            .expect("one finish sheet");
        assert_eq!(sheet_node.width, percent(100));
        assert_eq!(sheet_node.max_width, px(SHEET_W));
        assert_eq!(sheet_node.max_height, percent(100));
    }
}
