//! The question before something is done: what it does and to whom, what is to
//! be chosen or written for it, and the two answers.

use super::blocks::Chips;
use super::draw::{figures, metrics_of};
use super::writing::{self, Writing};
use super::{Action, Page, blocks, stops};
use crate::hud::{UiFonts, tf};
use crate::lobby::LobbyState;
use crate::lobby::Press;
use crate::lobby::header::HeaderPress;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::{Current, Stop};
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use crate::shellkit::{InputClass, ShellMetrics, px_fixed, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::desk::Act;
use baylee_client_core::manage::desk::orders::{Asked, Asks, Intent, Line, Pick, Said};
use baylee_client_core::manage::desk::own::Own;
use baylee_client_core::manage::desk::sheet;
use baylee_client_core::manage::desk::wanted::Trouble;
use baylee_client_core::manage::ordered::announced;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;

/// The question's root.
#[derive(Component)]
pub(super) struct Root;

/// Where its two answers stand, which follow what is typed.
#[derive(Component)]
pub(super) struct Answers;

/// How much of the room of a line is taken.
#[derive(Component)]
pub(super) struct Taken {
    line: usize,
    most: usize,
}

/// What the question was drawn from.
#[derive(Default)]
pub(super) struct Drawn {
    /// Without its lines: each of them is drawn anew by itself.
    of: Option<(Intent, Said, Lang, ShellMetrics)>,
    lines: Vec<Line>,
    places: Vec<Entity>,
    answers: Option<(bool, Option<Trouble>, Option<String>)>,
}

#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn draw(
    mut commands: Commands,
    page: Res<Page>,
    mut writing: ResMut<Writing>,
    state: Res<LobbyState>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    fonts: Res<UiFonts>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    input: Option<Res<InputClass>>,
    mut focus: Option<ResMut<InputFocus>>,
    mut drawn: Local<Drawn>,
    roots: Query<Entity, With<Root>>,
    answers: Query<Entity, With<Answers>>,
    mut taken: Query<(&mut Text, &Taken)>,
) {
    let Some(asked) = page.desk.asked().filter(|_| page.is_open()) else {
        writing.clear();
        if drawn.of.is_some() {
            for root in &roots {
                commands.entity(root).try_despawn();
            }
            *drawn = Drawn::default();
        }
        return;
    };
    let lang = state.lobby.lang();
    let (metrics, _) = metrics_of(
        windows.iter().next(),
        ui.as_deref(),
        settings.as_deref(),
        input.as_deref(),
    );
    let kit = Kit {
        fonts: &fonts,
        m: metrics,
        language: lang,
    };
    let mut said = asked.said(lang);
    writing.follow(asked, &said);
    let lines = std::mem::take(&mut said.lines);
    let another = drawn
        .of
        .as_ref()
        .is_none_or(|(intent, ..)| *intent != asked.intent);
    let key = (asked.intent.clone(), said, lang, metrics);
    let mut at = answers.iter().next();
    let mut goes_to = None;
    if drawn.of.as_ref() != Some(&key) || lines.len() != drawn.lines.len() {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        let made = ask(&mut commands, kit, asked, &writing, (&key.1, &lines));
        if another {
            goes_to = made.first;
        }
        *drawn = Drawn {
            of: Some(key),
            lines,
            places: made.places,
            answers: None,
        };
        at = Some(made.answers);
    } else {
        for (n, line) in lines.into_iter().enumerate() {
            if drawn.lines[n] == line {
                continue;
            }
            commands.entity(drawn.places[n]).despawn_children();
            let field = fill(
                &mut commands,
                kit,
                (drawn.places[n], n, drawn.lines.len()),
                &line,
                &writing,
            );
            // One is led to what is wrong.
            if line.wrong && !drawn.lines[n].wrong {
                goes_to = field;
            }
            drawn.lines[n] = line;
        }
    }
    if let (Some(focus), Some(field)) = (focus.as_deref_mut(), goes_to) {
        focus.set(field, FocusCause::Navigated);
    }
    for (mut text, Taken { line, most }) in &mut taken {
        let count = counted(used(asked, writing.text(*line)), *most);
        if text.0 != count {
            text.0 = count;
        }
    }
    let ready = asked.ready(writing.reason(asked), page.clock().now);
    let wants = (!ready).then(|| match asked.missing() {
        Some(line) => drawn.lines[line].label.clone(),
        None => (drawn.of.as_ref())
            .and_then(|(_, said, ..)| Some(said.typed.as_ref()?.label.clone()))
            .unwrap_or_default(),
    });
    let answers = (asked.sent, asked.trouble, wants);
    if drawn.answers.as_ref() != Some(&answers)
        && let Some(at) = at
        && let Some((_, said, ..)) = &drawn.of
    {
        commands.entity(at).despawn_children();
        answer(&mut commands, at, kit, asked, said, answers.2.as_deref());
        drawn.answers = Some(answers);
    }
}

/// The two signed lines are bounded in UTF-8 bytes. A moment before the
/// announcement is no part of it.
fn used(asked: &Asked, typed: &str) -> usize {
    match asked.intent {
        Intent::Own(Own::Tell { .. }) => typed.len(),
        Intent::Own(Own::Plan { .. }) => announced(typed).len(),
        _ => typed.chars().count(),
    }
}

fn room(asked: &Asked) -> usize {
    match asked.intent {
        Intent::Own(Own::Plan { .. }) => 240,
        _ => asked.most(),
    }
}

fn counted(count: usize, most: usize) -> String {
    format!("{count} / {most}")
}

/// What was drawn of a question.
struct Made {
    answers: Entity,
    /// Where each line stands.
    places: Vec<Entity>,
    /// The first field.
    first: Option<Entity>,
}

fn ask(
    commands: &mut Commands,
    kit: Kit,
    asked: &Asked,
    writing: &Writing,
    (said, lines): (&Said, &[Line]),
) -> Made {
    let mut body: Vec<Entity> = said
        .body
        .iter()
        .map(|text| surfaces::prose(commands, kit, text, false))
        .collect();
    for (n, pick) in said.picks.iter().enumerate() {
        let drawn = one_of(commands, kit, n, pick);
        body.push(drawn);
    }
    let mut first = None;
    if let Some(wanted) = &said.typed {
        let place = column(commands, kit, true);
        let count = (room(asked), used(asked, writing.text(0)));
        let head = label(commands, kit, (&wanted.label, false), 0, Some(count));
        // A text longer than this is written over several lines.
        let long = wanted.most > 80;
        let size = (wanted.most, long, false);
        let field = writing::field(commands, kit, 0, writing.text(0), size);
        commands.entity(place).add_children(&[head, field]);
        body.push(place);
        first = Some(field);
    }
    let mut places = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        let place = column(commands, kit, !short(line));
        let field = fill(commands, kit, (place, n, lines.len()), line, writing);
        first = first.or(field);
        places.push(place);
    }
    body.extend(rows(commands, kit, lines, &places));
    let slot = commands
        .spawn((
            Answers,
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                column_gap: kit.m.px(10.0),
                row_gap: kit.m.px(6.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mut header = SheetHeader::new(&said.title).close((Action::Do(Act::Cancel), ()));
    if let Some(about) = &said.about {
        header = header.subtitle(about);
    }
    let surface = surfaces::sheet_box_headed(
        commands,
        kit,
        if wide(asked, said, lines.len()) {
            SheetWidth::Medium
        } else {
            SheetWidth::Small
        },
        header,
        &body,
        &[slot],
        Action::Nothing,
    );
    // A press beside a form does not throw away what is written in it.
    let beside = if lines.is_empty() {
        Action::Do(Act::Cancel)
    } else {
        Action::Nothing
    };
    let root = surfaces::scrim(commands, kit, tokens::z::SHEET + 2, beside, surface);
    commands.entity(root).insert(Root);
    Made {
        answers: slot,
        places,
        first,
    }
}

fn wide(asked: &Asked, said: &Said, lines: usize) -> bool {
    asked.long() || said.picks.len() > 1 || lines > 2
}

/// Whether two such lines fit beside each other.
fn short(line: &Line) -> bool {
    matches!(line.asks, Asks::Written { short: true, .. })
}

/// The place of one line, in the whole width or beside another.
fn column(commands: &mut Commands, kit: Kit, whole: bool) -> Entity {
    let mut node = Node {
        flex_direction: FlexDirection::Column,
        row_gap: kit.m.px(4.0),
        min_width: px_fixed(0.0),
        flex_shrink: 0.0,
        ..default()
    };
    if whole {
        node.width = percent(100);
    } else {
        node.flex_grow = 1.0;
        node.flex_shrink = 1.0;
        node.flex_basis = px_fixed(0.0);
    }
    commands.spawn((node, Pickable::IGNORE)).id()
}

/// The lines under each other, short ones in pairs. A short one without a
/// second keeps its half.
fn rows(commands: &mut Commands, kit: Kit, lines: &[Line], places: &[Entity]) -> Vec<Entity> {
    let mut rows = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        if !short(&lines[at]) {
            rows.push(places[at]);
            at += 1;
            continue;
        }
        let second = lines.get(at + 1).is_some_and(short);
        let beside = if second {
            places[at + 1]
        } else {
            column(commands, kit, false)
        };
        let row = commands
            .spawn((
                Node {
                    width: percent(100),
                    column_gap: kit.m.px(14.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&[places[at], beside])
            .id();
        rows.push(row);
        at += 1 + usize::from(second);
    }
    rows
}

/// What a line is, and how much of its room is taken.
fn label(
    commands: &mut Commands,
    kit: Kit,
    (name, wrong): (&str, bool),
    line: usize,
    count: Option<(usize, usize)>,
) -> Entity {
    let ink = if wrong {
        tokens::DANGER
    } else {
        kit.look().muted
    };
    let name = controls::label(commands, kit, name, kit.m.small, ink);
    let head = commands
        .spawn((
            Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(name)
        .id();
    if let Some((most, used)) = count {
        let count = commands
            .spawn((
                Taken { line, most },
                Text::new(counted(used, most)),
                figures(tf(kit.fonts, kit.m.small)),
                TextColor(kit.look().muted),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(head).add_child(count);
    }
    head
}

/// Draws the line `n` of `of` into its place, and gives back its field.
fn fill(
    commands: &mut Commands,
    kit: Kit,
    (place, n, of): (Entity, usize, usize),
    line: &Line,
    writing: &Writing,
) -> Option<Entity> {
    let text = writing.text(n);
    let count = match line.asks {
        Asks::Written {
            most, long: true, ..
        } => Some((most, text.chars().count())),
        _ => None,
    };
    let mut parts = vec![label(commands, kit, (&line.label, line.wrong), n, count)];
    let mut field = None;
    let act = |option| Action::Do(Act::Choose { pick: n, option });
    let stop = |id, option: usize| {
        Stop::nth(
            stops::QUESTION.name,
            id,
            u16::try_from(option).unwrap_or(u16::MAX),
        )
    };
    match &line.asks {
        Asks::Written {
            most,
            long,
            secret,
            offers,
            ..
        } => {
            let drawn = writing::field(commands, kit, n, text, (*most, *long, *secret));
            parts.push(drawn);
            field = Some(drawn);
            if !offers.is_empty() {
                let offers: Vec<(String, Act, bool)> = offers
                    .iter()
                    .enumerate()
                    .map(|(option, name)| (name.clone(), Act::Choose { pick: n, option }, false))
                    .collect();
                parts.push(blocks::chips_with(
                    commands,
                    kit,
                    Chips::Offers,
                    &offers,
                    |option| (act(option), stop(stops::offer(n), option)),
                ));
            }
        }
        Asks::Chosen { options, many } => {
            let options: Vec<(String, Act, bool)> = options
                .iter()
                .enumerate()
                .map(|(option, (name, on))| (name.clone(), Act::Choose { pick: n, option }, *on))
                .collect();
            let first = options.iter().position(|(.., on)| *on).unwrap_or(0);
            let does = |option: usize| {
                (
                    act(option),
                    stop(stops::line(n), option),
                    Current(option == first),
                )
            };
            parts.push(if *many {
                blocks::chips_with(commands, kit, Chips::Any, &options, does)
            } else {
                let room = kit.m.scaled(if of > 2 { 620.0 } else { 470.0 });
                blocks::choice_with(commands, kit, room, &options, does)
            });
        }
    }
    if let Some(hint) = &line.hint {
        let hint = surfaces::prose(commands, kit, hint, true);
        if line.wrong {
            commands.entity(hint).insert(TextColor(tokens::DANGER));
        }
        parts.push(hint);
    }
    commands.entity(place).add_children(&parts);
    field
}

/// One of the things to be chosen, under its name.
fn one_of(commands: &mut Commands, kit: Kit, n: usize, pick: &Pick) -> Entity {
    let options: Vec<(String, Act, bool)> = pick
        .options
        .iter()
        .enumerate()
        .map(|(option, text)| {
            let act = Act::Choose { pick: n, option };
            (text.clone(), act, option == pick.chosen)
        })
        .collect();
    let room = kit.m.scaled(360.0);
    let does = |option: usize| {
        (
            Action::Do(options[option].1.clone()),
            Stop::nth(
                stops::QUESTION.name,
                stops::pick(n),
                u16::try_from(option).unwrap_or(0),
            ),
            Current(options[option].2),
        )
    };
    let choice = blocks::choice_with(commands, kit, room, &options, does);
    let name = controls::label(commands, kit, &pick.label, kit.m.small, kit.look().muted);
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[name, choice])
        .id()
}

fn answer(
    commands: &mut Commands,
    at: Entity,
    kit: Kit,
    asked: &Asked,
    said: &Said,
    wants: Option<&str>,
) {
    let lang = kit.lang();
    let trouble = asked
        .trouble
        .map_or("", |trouble| trouble.phrase().text(lang));
    let line = commands
        .spawn((
            Text::new(trouble),
            tf(kit.fonts, kit.m.small),
            TextColor(tokens::DANGER),
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(at).add_child(line);
    if asked.trouble == Some(Trouble::Password) {
        // Central wants to see the password, which is asked for when one
        // signs in.
        let out = controls::button(
            commands,
            kit,
            Phrase::ShellSignOut.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            (
                Press::Header(HeaderPress::SignOut),
                Stop::new(stops::QUESTION.name, "sign-in"),
            ),
        );
        commands.entity(at).add_child(out);
    }
    let cancel = controls::button(
        commands,
        kit,
        Phrase::ChallengeCancel.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        (
            Action::Do(Act::Cancel),
            Stop::new(stops::QUESTION.name, "cancel"),
        ),
    );
    let live = if asked.sent {
        Live::No(&said.go)
    } else {
        wants.map_or(Live::Yes, Live::No)
    };
    let go = controls::button(
        commands,
        kit,
        &said.go,
        match said.weight {
            sheet::Weight::Danger => Weight::Danger,
            other => blocks::weight(other),
        },
        live,
        None,
        (Action::Do(Act::Go), Stop::new(stops::QUESTION.name, "go")),
    );
    commands.entity(at).add_children(&[cancel, go]);
}
