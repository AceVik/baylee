//! One task: what it asks, where the player stands, the way in, and the rankings.
//!
//! The task's own card reads top to bottom as a player decides: the task and
//! its three facts, their progress, the one primary action with its two
//! lesser ones, then consent and the long explanations. The rankings stand
//! beside it as a table of their own height.
//!
//! Nothing on the page moves while an answer of Central's is out. What the
//! calendar already told stands at once, the own numbers hold their places
//! until they are known, and a ranking keeps its rows, drawn as old, until
//! the board or page asked for replaces them.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::hud::{glyph, tf_bold};
use baylee_client_core::challenges::presentation as formatting;

/// The height of the task's landscape, at the default text step.
const BANNER: f32 = 104.0;

/// The least height of the ranking's own list beside the task's card: seven
/// rows, so a short card still shows a ranking and not a slit.
const RANKING_ROWS: f32 = 7.0;

/// How far a ranking's rows fade while the board or page asked for is out.
const STALE: f32 = 0.42;

#[allow(clippy::too_many_arguments)] // the page's one entry: its model, task and memory
pub(super) fn draw(
    commands: &mut Commands,
    root: Entity,
    kit: Kit,
    lang: Lang,
    model: &State,
    task: &api::Challenge,
    scrolled: &Scrolled,
) {
    let stacked = !layout::wide(kit);
    let columns = layout::split(commands, root, kit, stacked);
    let card = layout::section(commands, columns, kit);
    layout::share(commands, card, stacked, 1.0);
    let board = layout::section(commands, columns, kit);
    layout::share(commands, board, stacked, 1.0);
    for section in [card, board] {
        commands
            .entity(section)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.padding = UiRect::axes(px_fixed(kit.m.pad), kit.m.px(14.0));
                n.row_gap = kit.m.px(8.0);
            });
    }
    brief(commands, card, kit, lang, model, task);
    facts(commands, card, kit, lang, task);
    progress(commands, card, kit, lang, model);
    launch(commands, card, kit, lang, model, task);
    answers(commands, card, kit, lang, model);
    privacy(commands, card, kit, lang, model);
    more(commands, card, kit, lang, model, task);
    rankings(commands, board, kit, lang, model, scrolled, stacked);
}

/// The task itself: its landscape, kind and state, its name, what to do.
fn brief(
    commands: &mut Commands,
    card: Entity,
    kit: Kit,
    lang: Lang,
    model: &State,
    task: &api::Challenge,
) {
    let period = task.description.period;
    layout::banner(
        commands,
        card,
        kit,
        presentation::scene(period.kind),
        if layout::tight(kit) {
            BANNER * 0.6
        } else {
            BANNER
        },
    );
    let top = row(commands, card, kit);
    layout::kind_badge(commands, top, kit, lang, period.kind);
    let (state, ink) = if task.withdrawn {
        (Phrase::ChallengeWithdrawn, tokens::DANGER)
    } else if model.now < period.ends_at {
        (Phrase::ChallengeLive, tokens::MUTED)
    } else {
        (Phrase::ChallengeArchive, tokens::MUTED)
    };
    label(commands, top, kit, state.text(lang), ink);
    layout::title(
        commands,
        card,
        kit,
        words(&task.description.title, lang),
        kit.m.h1,
    );
    layout::prose(
        commands,
        card,
        kit,
        words(&task.description.instructions, lang),
        tokens::INK,
    );
}

/// What a player weighs before starting, as three equal tiles: the turn the
/// Tactician goal asks for, the play time to plan, and what is left of the
/// task's time. Its two dates stand under them once, in full.
fn facts(commands: &mut Commands, card: Entity, kit: Kit, lang: Lang, task: &api::Challenge) {
    let period = task.description.period;
    let band = layout::split(commands, card, kit, layout::tight(kit));
    layout::fact(
        commands,
        band,
        kit,
        glyph::BULLSEYE,
        &Phrase::ChallengeFactTurn.fill(lang, &[&task.description.target_turn.to_string()]),
        Phrase::ChallengeFactGoal.text(lang),
    );
    layout::fact(
        commands,
        band,
        kit,
        glyph::HOURGLASS,
        &Phrase::ChallengeMinutes.fill(lang, &[&task.description.expected_minutes.to_string()]),
        Phrase::ChallengeFactTime.text(lang),
    );
    if !task.withdrawn {
        presentation::countdown_fact(commands, band, kit, lang, period.ends_at);
    }
    presentation::calendar(commands, card, kit, lang, period);
}

/// The player's own numbers on this task, and whether it is won. While they
/// are on their way the three cells and the line under them hold their
/// places, so the answer fills them in and moves nothing.
fn progress(commands: &mut Commands, card: Entity, kit: Kit, lang: Lang, model: &State) {
    let known = model.personal.as_ref();
    if known.is_none() && !model.awaiting_personal() {
        return;
    }
    layout::caption(
        commands,
        card,
        kit,
        Phrase::ChallengeSectionProgress.text(lang),
    );
    let number = |value: Option<u32>| value.map_or_else(|| "—".into(), |n| n.to_string());
    let band = layout::split(commands, card, kit, false);
    for (icon, caption, value) in [
        (
            glyph::PLAY,
            Phrase::ChallengeStatStarts,
            number(known.map(|p| p.starts)),
        ),
        (
            glyph::CLOSE,
            Phrase::ChallengeStatFailures,
            number(known.map(|p| p.failures)),
        ),
        (
            glyph::FINISH,
            Phrase::ChallengeStatBest,
            number(known.and_then(|p| p.best_turn)),
        ),
    ] {
        crate::lobby::parts::stat(commands, band, kit, icon, &value, caption.text(lang));
    }
    let state = row(commands, card, kit);
    let (icon, message, ink) = match known {
        Some(progress) => match progress.completed_at {
            Some(at) => (
                glyph::CHECK,
                format!(
                    "{} · {} UTC",
                    Phrase::ChallengeCompleted.text(lang),
                    formatting::date(at, lang)
                ),
                tokens::ACCENT,
            ),
            None => (
                glyph::CLOCK,
                Phrase::ChallengeNotCompleted.text(lang).to_string(),
                tokens::MUTED,
            ),
        },
        // The line's height, held for the words that are still out.
        None => (' ', String::from(" "), tokens::MUTED),
    };
    let line = crate::lobby::parts::glyph_line(commands, kit, icon, &message, ink);
    commands.entity(state).add_child(line);
    if known.is_some_and(|progress| progress.hint_level > 0) {
        let assisted = crate::lobby::parts::glyph_line(
            commands,
            kit,
            glyph::INFO,
            Phrase::ChallengeAssisted.text(lang),
            tokens::MUTED,
        );
        commands.entity(state).add_child(assisted);
    }
}

/// The one primary action, the hint beside it, and abandoning at the far end.
fn launch(
    commands: &mut Commands,
    card: Entity,
    kit: Kit,
    lang: Lang,
    model: &State,
    task: &api::Challenge,
) {
    if task.withdrawn || (model.personal.is_none() && !model.awaiting_personal()) {
        return;
    }
    let actions = row(commands, card, kit);
    let resume = model.attempt().is_some();
    button(
        commands,
        actions,
        kit,
        if resume {
            Phrase::ChallengeResume
        } else {
            Phrase::ChallengePlay
        }
        .text(lang),
        Action::Play,
        model,
        if resume {
            Weight::Gold
        } else {
            Weight::Primary
        },
    );
    button(
        commands,
        actions,
        kit,
        Phrase::ChallengeHint.text(lang),
        Action::Hint,
        model,
        Weight::Secondary,
    );
    if resume {
        let spacer = crate::lobby::parts::grow(commands);
        commands.entity(actions).add_child(spacer);
        button(
            commands,
            actions,
            kit,
            Phrase::ChallengeAbandon.text(lang),
            Action::Abandon,
            model,
            Weight::Ghost,
        );
    }
}

/// What an action just asked or revealed: the confirmation, a seen hint.
fn answers(commands: &mut Commands, card: Entity, kit: Kit, lang: Lang, model: &State) {
    if let Some(confirmation) = model.confirmation {
        let ask = layout::inset(commands, card, kit);
        commands
            .entity(ask)
            .insert(BorderColor::all(tokens::DANGER.with_alpha(0.6)));
        let phrase = match confirmation {
            Confirmation::Hint(_) => Phrase::ChallengeHintConfirm,
            Confirmation::Abandon(_) => Phrase::ChallengeAbandonConfirm,
        };
        layout::prose(commands, ask, kit, phrase.text(lang), tokens::INK);
        let choices = row(commands, ask, kit);
        button(
            commands,
            choices,
            kit,
            Phrase::ChallengeCancel.text(lang),
            Action::Cancel,
            model,
            Weight::Secondary,
        );
        button(
            commands,
            choices,
            kit,
            Phrase::ChallengeConfirm.text(lang),
            Action::Confirm,
            model,
            Weight::Danger,
        );
    }
    if let Some(hint) = &model.hint {
        let seen = layout::inset(commands, card, kit);
        commands
            .entity(seen)
            .insert(BorderColor::all(tokens::ACCENT.with_alpha(0.6)));
        layout::prose(commands, seen, kit, words(hint, lang), tokens::INK);
    }
}

/// Consent as a setting's row: what the switch stands at in words, the
/// switch at the row's end, and under them what listing means. The switch
/// slides (`controls::toggle`) and answers the press at once; the model puts
/// it back if Central never heard of it.
fn privacy(commands: &mut Commands, card: Entity, kit: Kit, lang: Lang, model: &State) {
    if model.personal.is_none() && !model.awaiting_personal() {
        return;
    }
    layout::rule(commands, card);
    let line = row(commands, card, kit);
    commands.entity(line).entry::<Node>().and_modify(|mut n| {
        n.flex_wrap = FlexWrap::NoWrap;
    });
    let state = crate::lobby::parts::marked_line(
        commands,
        kit,
        glyph::EYE,
        if model.listed {
            Phrase::ChallengeListed
        } else {
            Phrase::ChallengePrivate
        }
        .text(lang),
        kit.m.text,
        if model.listed {
            tokens::ACCENT
        } else {
            tokens::INK
        },
    );
    let spacer = crate::lobby::parts::grow(commands);
    let action = Action::Visibility;
    let switch = controls::toggle(
        commands,
        kit,
        model.listed,
        (
            Press::Challenges(action),
            super::super::keys::stop(action, model),
        ),
    );
    Held::of(model, action, lang).apply(commands, kit, switch, false);
    commands.entity(line).add_children(&[state, spacer, switch]);
    layout::prose(
        commands,
        card,
        kit,
        Phrase::ChallengeConsent.text(lang),
        tokens::MUTED,
    );
    layout::rule(commands, card);
}

/// The long reads, folded: the supplied deck and how a task is scored, as
/// two equal doors.
fn more(
    commands: &mut Commands,
    card: Entity,
    kit: Kit,
    lang: Lang,
    model: &State,
    task: &api::Challenge,
) {
    let stacked = layout::tight(kit);
    let folds = layout::split(commands, card, kit, stacked);
    for (phrase, action) in [
        (Phrase::ChallengeDeck, Action::Deck),
        (Phrase::ChallengeRulesToggle, Action::Rules),
    ] {
        let door = button(
            commands,
            folds,
            kit,
            phrase.text(lang),
            action,
            model,
            Weight::Ghost,
        );
        layout::share(commands, door, stacked, 1.0);
    }
    if model.show_deck {
        let list = layout::inset(commands, card, kit);
        layout::caption(commands, list, kit, Phrase::ChallengeDeck.text(lang));
        let deck = supplied_deck_text(&task.description.deck, lang);
        layout::prose(commands, list, kit, &deck, tokens::INK);
    }
    if model.show_rules {
        let rules = layout::inset(commands, card, kit);
        layout::caption(
            commands,
            rules,
            kit,
            Phrase::ChallengeRulesToggle.text(lang),
        );
        for phrase in [Phrase::ChallengeRules, Phrase::ChallengeBadgeRules] {
            layout::prose(commands, rules, kit, phrase.text(lang), tokens::MUTED);
        }
    }
}

/// The rankings: their head, the three boards as one segmented control, the
/// column names, the scores in a list of their own, and the pages at the foot.
///
/// Beside the task's card the list takes the card's height and scrolls in
/// itself, so thirty scores, nine or none leave the page as tall as it was
/// and the pager where it stood. Under the card, in a narrow window, it runs
/// with the page.
fn rankings(
    commands: &mut Commands,
    scores: Entity,
    kit: Kit,
    lang: Lang,
    model: &State,
    scrolled: &Scrolled,
    stacked: bool,
) {
    let (head, _) = crate::lobby::parts::title_lockup(
        commands,
        kit,
        glyph::TROPHY,
        Phrase::ChallengeBoards.text(lang),
    );
    commands.entity(scores).add_child(head);
    board_tabs(commands, scores, kit, lang, model);
    let table = Columns::of(kit);
    // The column names keep to the rows' width: beside the card the rows
    // leave the list's bar its gutter, and so do their names.
    let names = commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_shrink: 0.0,
                padding: UiRect::right(px_fixed(if stacked {
                    0.0
                } else {
                    crate::lobby::scrollbars::slim_gutter(false)
                })),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(scores).add_child(names);
    table.line(
        commands,
        names,
        kit,
        [
            Phrase::ChallengeStatRank.text(lang),
            Phrase::ChallengeStatPlayer.text(lang),
            Phrase::ChallengeStatTurns.text(lang),
            Phrase::ChallengeStatFailures.text(lang),
            Phrase::ChallengeStatTime.text(lang),
        ],
        Tone::Head,
        None,
    );
    let floor = kit.m.control * RANKING_ROWS;
    let list = commands
        .spawn((
            Node {
                width: percent(100),
                min_width: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::default(),
        ))
        .id();
    standings(commands, list, kit, lang, model, table);
    if stacked {
        commands
            .entity(list)
            .entry::<Node>()
            .and_modify(move |mut n| n.min_height = px_fixed(floor));
        commands.entity(scores).add_child(list);
    } else {
        commands
            .entity(list)
            .insert((
                Scrollable(List::Standings),
                ScrollPosition(Vec2::new(0.0, scrolled.get(List::Standings))),
                crate::lobby::scrollbars::BarWasUp(scrolled.bar(List::Standings)),
            ))
            .entry::<Node>()
            .and_modify(|mut n| {
                n.flex_shrink = 1.0;
                n.overflow = Overflow::scroll_y();
            });
        let band = crate::lobby::scrollbars::band_slim_stable(commands, list, false);
        commands
            .entity(band)
            .entry::<Node>()
            .and_modify(move |mut n| {
                // A height of its own, so the card asks for seven rows and
                // not for every score it holds (an item that may grow is
                // measured by its content otherwise); it grows from there to
                // the height the task's card gives the line.
                n.height = px_fixed(floor);
                n.min_height = px_fixed(floor);
                n.flex_grow = 1.0;
                n.flex_shrink = 0.0;
            });
        commands.entity(scores).add_child(band);
    }
    pager(commands, scores, kit, lang, model);
}

const BOARDS: [(api::Board, Phrase); 3] = [
    (api::Board::FirstWin, Phrase::ChallengeFirst),
    (api::Board::BestTurns, Phrase::ChallengeTurns),
    (api::Board::Sprint, Phrase::ChallengeTime),
];

/// The three rankings as one segmented control across the card.
fn board_tabs(commands: &mut Commands, scores: Entity, kit: Kit, lang: Lang, model: &State) {
    let names = BOARDS.map(|(_, phrase)| phrase.text(lang));
    let shown = BOARDS
        .iter()
        .position(|(board, _)| *board == model.board)
        .unwrap_or(0);
    let tabs = controls::segmented(commands, kit, &names, shown, |index| {
        let action = Action::Board(BOARDS[index].0);
        (
            Press::Challenges(action),
            super::super::keys::stop(action, model),
            crate::shellkit::focus::Current(index == shown),
        )
    });
    commands.entity(tabs).entry::<Node>().and_modify(|mut n| {
        n.width = percent(100);
        n.flex_shrink = 0.0;
    });
    Held::of(model, Action::Board(model.board), lang).apply(commands, kit, tabs, true);
    commands.entity(scores).add_child(tabs);
}

/// The scores of the page shown, a line each; a cup and one sentence where
/// there are none; rows of bars while the first are on their way.
fn standings(
    commands: &mut Commands,
    list: Entity,
    kit: Kit,
    lang: Lang,
    model: &State,
    table: Columns,
) {
    if model.standings.is_empty() {
        let place = if model.blocking() {
            crate::shellkit::states::skeleton(commands, kit, 6)
        } else {
            // No score yet: the ranking says so in its middle, under a cup,
            // as every empty list of the lobby does.
            crate::shellkit::states::empty(
                commands,
                kit,
                glyph::TROPHY,
                Phrase::ChallengeNoScores.text(lang),
                None,
            )
        };
        commands.entity(place).entry::<Node>().and_modify(|mut n| {
            n.width = percent(100);
            n.flex_grow = 1.0;
            n.justify_content = JustifyContent::Center;
        });
        commands.entity(list).add_child(place);
        return;
    }
    for score in &model.standings {
        let name = score.tag.map_or_else(
            || score.name.clone(),
            |tag| format!("{}#{tag:04x}", score.name),
        );
        let name = if score.own {
            Phrase::ChallengeYou.fill(lang, &[&name])
        } else {
            name
        };
        table.line(
            commands,
            list,
            kit,
            [
                &score.rank.to_string(),
                &name,
                &score.turn.to_string(),
                &score.failures.to_string(),
                &formatting::elapsed(score.milliseconds),
            ],
            match (model.stale, score.own) {
                (true, _) => Tone::Old,
                (false, true) => Tone::Own,
                (false, false) => Tone::Other,
            },
            usize::try_from(score.rank).ok(),
        );
    }
}

/// The ranking's pages at the card's foot: back on the left, the places
/// shown in the middle, on on the right. The foot keeps its height on a
/// ranking of one page, so the list above ends where it always does.
fn pager(commands: &mut Commands, scores: Entity, kit: Kit, lang: Lang, model: &State) {
    let previous = model.offset > 0;
    let next = model.standings.len() == api::PAGE_SIZE && model.offset < 3000;
    let foot = row(commands, scores, kit);
    commands
        .entity(foot)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.flex_wrap = FlexWrap::NoWrap;
            n.min_height = px_fixed(kit.m.control.max(kit.m.hit));
        });
    let side = |commands: &mut Commands, end: JustifyContent| {
        let side = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px_fixed(0.0),
                    min_width: px_fixed(0.0),
                    justify_content: end,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(foot).add_child(side);
        side
    };
    let left = side(commands, JustifyContent::FlexStart);
    if !model.standings.is_empty() {
        let first = model.offset + 1;
        let last = model.offset + u32::try_from(model.standings.len()).unwrap_or(0);
        label(
            commands,
            foot,
            kit,
            &Phrase::ChallengePlaces.fill(lang, &[&first.to_string(), &last.to_string()]),
            tokens::MUTED,
        );
    }
    let right = side(commands, JustifyContent::FlexEnd);
    if previous {
        button(
            commands,
            left,
            kit,
            Phrase::ChallengePrevious.text(lang),
            Action::Page(false),
            model,
            Weight::Secondary,
        );
    }
    if next {
        button(
            commands,
            right,
            kit,
            Phrase::ChallengeNext.text(lang),
            Action::Page(true),
            model,
            Weight::Secondary,
        );
    }
}

/// Which line of the ranking table is drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    /// The column names.
    Head,
    /// Another player's score.
    Other,
    /// The player's own score.
    Own,
    /// A score of the board or page just left, standing until the answer.
    Old,
}

/// The ranking table's columns: rank, player, turns, failures, time. The
/// player's name takes the room the four fixed columns leave.
#[derive(Clone, Copy)]
struct Columns([f32; 5]);

impl Columns {
    fn of(kit: Kit) -> Self {
        Self(if layout::tight(kit) {
            [44.0, 0.0, 44.0, 88.0, 80.0]
        } else {
            [56.0, 0.0, 52.0, 112.0, 96.0]
        })
    }

    fn line(
        self,
        commands: &mut Commands,
        root: Entity,
        kit: Kit,
        cells: [&str; 5],
        tone: Tone,
        place: Option<usize>,
    ) {
        let line = commands
            .spawn((
                Node {
                    width: percent(100),
                    min_width: px_fixed(0.0),
                    min_height: if tone == Tone::Head {
                        Val::Auto
                    } else {
                        px_fixed(kit.m.control)
                    },
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    // Two steps between columns: a right-aligned number never
                    // meets the next column's name in a long German heading.
                    column_gap: kit.m.space(2),
                    padding: UiRect::axes(kit.m.space(2), kit.m.space(0)),
                    border: UiRect::bottom(px_fixed(1.0)),
                    border_radius: if tone == Tone::Own {
                        BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL))
                    } else {
                        BorderRadius::ZERO
                    },
                    ..default()
                },
                BorderColor::all(tokens::BORDER),
                BackgroundColor(if tone == Tone::Own {
                    tokens::ACCENT.with_alpha(0.12)
                } else {
                    Color::NONE
                }),
                Pickable::IGNORE,
            ))
            .id();
        for (index, (text, width)) in cells.into_iter().zip(self.0).enumerate() {
            if index == 0
                && let Some(place) = place
            {
                let cell = crate::lobby::parts::place_cell(
                    commands,
                    kit,
                    place,
                    kit.m.px(width),
                    kit.m.text,
                    if tone == Tone::Old {
                        tokens::INK.with_alpha(STALE)
                    } else {
                        tokens::INK
                    },
                );
                commands.entity(line).add_child(cell);
                continue;
            }
            let name = index == 1;
            let font = match tone {
                Tone::Head => tf_bold(kit.fonts, kit.m.small),
                Tone::Own if name => tf_bold(kit.fonts, kit.m.text),
                Tone::Other | Tone::Own | Tone::Old => tf(kit.fonts, kit.m.text),
            };
            let ink = match tone {
                Tone::Head => tokens::MUTED,
                Tone::Own if name => tokens::ACCENT,
                Tone::Other | Tone::Own => tokens::INK,
                Tone::Old => tokens::INK.with_alpha(STALE),
            };
            let text = if tone == Tone::Head {
                text.to_uppercase()
            } else {
                text.to_string()
            };
            let cell = if name {
                layout::clipped(commands, font, &text, ink)
            } else {
                // A number stands at its column's right edge, under the
                // right end of its name: the cell places it, since a line
                // that does not wrap has no width to be justified in.
                commands
                    .spawn((
                        Node {
                            width: kit.m.px(width),
                            flex_shrink: 0.0,
                            justify_content: if index == 0 {
                                JustifyContent::FlexStart
                            } else {
                                JustifyContent::FlexEnd
                            },
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_child((
                        Text::new(text),
                        font,
                        TextColor(ink),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                    ))
                    .id()
            };
            commands.entity(line).add_child(cell);
        }
        commands.entity(root).add_child(line);
    }
}

/// Formats a challenge's supplied deck list for players by stripping raw
/// internal `[deck:…]` headers and comment lines, and rendering section markers
/// as plain headings.
fn supplied_deck_text(raw: &str, lang: Lang) -> String {
    let mut out: Vec<&str> = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if out.last().is_some_and(|prev| !prev.is_empty()) {
                out.push("");
            }
            continue;
        }
        if trimmed.starts_with('#') {
            continue;
        }
        if let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            let tag = inner.trim().to_ascii_lowercase();
            if tag == "deck" || tag.starts_with("deck:") {
                continue;
            }
            if tag == "commander" {
                if out.last().is_some_and(|prev| !prev.is_empty()) {
                    out.push("");
                }
                out.push(Phrase::BuildCommander.text(lang));
                continue;
            }
            if tag == "sideboard" {
                if out.last().is_some_and(|prev| !prev.is_empty()) {
                    out.push("");
                }
                out.push(Phrase::BuildTabSide.text(lang));
                continue;
            }
        }
        out.push(trimmed);
    }
    while out.last().is_some_and(|line| line.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplied_deck_text_strips_internal_deck_header_and_formats_sections() {
        let raw = "[deck:Crossroads]\n24 Mountain\n16 Forest\n4 Grizzly Bears\n";
        assert_eq!(
            supplied_deck_text(raw, Lang::En),
            "24 Mountain\n16 Forest\n4 Grizzly Bears"
        );
        assert_eq!(
            supplied_deck_text("4 Lightning Bolt", Lang::En),
            "4 Lightning Bolt"
        );
        let with_sections = "# comment\n[deck:Test]\n\n4 Lightning Bolt\n\n[sideboard]\n2 Abrade\n[commander]\n1 Ragavan\n";
        assert_eq!(
            supplied_deck_text(with_sections, Lang::En),
            format!(
                "4 Lightning Bolt\n\n{}\n2 Abrade\n\n{}\n1 Ragavan",
                Phrase::BuildTabSide.text(Lang::En),
                Phrase::BuildCommander.text(Lang::En),
            )
        );
    }
}
