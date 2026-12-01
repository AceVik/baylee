//! A single displayed deck choice, explicit queue actions, and the last settled result.
use super::draw::{btn, label};
use super::{
    Action, Format, Kit, Lang, League, Live, LobbyState, OwnRank, Phrase, Press, Weight, api,
    controls, format_name, league_name, orders, parts, preview, rank_name, tokens,
};
use crate::ambience::{ClickPulse, Feel, FeelBorder, FeelShadow};
use crate::hud::{glyph, icon_tf, tf, tf_bold};
use crate::shellkit::{Role, metrics::px_fixed, surfaces};
use api::{Outcome, QueueState};
use baylee_client_core::aiplayers::Opponents;
use baylee_client_core::lobby::DeckSummary;
use bevy::prelude::*;

pub(super) fn effective_format(state: &LobbyState) -> Format {
    match state.ranked_net.shown_queue() {
        QueueState::Assigned { assignment, .. } => assignment.format,
        QueueState::Waiting { format, .. } => *format,
        _ => state.ranked.queue_format,
    }
}
fn choices(state: &LobbyState) -> impl Iterator<Item = (uuid::Uuid, &DeckSummary)> {
    let f = effective_format(state).as_str();
    state
        .lobby
        .decks()
        .iter()
        .filter(move |d| d.format == f && !d.legality.illegal())
        .filter_map(|d| uuid::Uuid::parse_str(&d.id).ok().map(|id| (id, d)))
}
pub(super) fn selected(state: &LobbyState) -> Option<(uuid::Uuid, &DeckSummary)> {
    let chosen = state.ranked.deck_id;
    choices(state)
        .find(|(id, _)| Some(*id) == chosen)
        .or_else(|| choices(state).next())
}

#[derive(PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent worker, table and picker states
pub(super) struct Look {
    waiting_consent: bool,
    format: Format,
    pub(super) eligible: bool,
    held: bool,
    busy: bool,
    recover: bool,
    played: Option<api::Id>,
    error: Option<baylee_account::Error>,
    deck_rejection: Option<String>,
    pub(super) queue: QueueState,
    pub(super) deck: Option<(uuid::Uuid, String)>,
    // Track visible filtered deck ids + picker QoL state so search/filter/sort repaint.
    options: Vec<(uuid::Uuid, String)>,
    picker: bool,
    deck_page: usize,
    deck_picker_rev: u64,
    deck_search: String,
    deck_search_focused: bool,
    own: Option<OwnRank>,
    preview: preview::Look,
    /// Whom the account lets fill its searches (defaults to humans only).
    pub(super) opponents: Opponents,
    /// Whether the settled game shown was a first win against its AI.
    first_win: bool,
    /// The shown match's opponent as Central's participants name it:
    /// its handle and, for an AI, its badge.
    opponent: Option<(
        Option<String>,
        Option<baylee_client_core::aiplayers::AiBadge>,
    )>,
}

impl Look {
    /// The shown match's opponent: its handle once Central named it, and
    /// its badge from that answer or, before it, from the queue's own
    /// `fallback` (an assignment's or a result's `opponent_ai`).
    fn named_opponent<'a>(
        &'a self,
        fallback: Option<&'a baylee_client_core::aiplayers::AiBadge>,
    ) -> (
        Option<&'a str>,
        Option<&'a baylee_client_core::aiplayers::AiBadge>,
    ) {
        let named = self.opponent.as_ref();
        (
            named.and_then(|(name, _)| name.as_deref()),
            named.and_then(|(_, ai)| ai.as_ref()).or(fallback),
        )
    }
}

/// The queue as the desk draws it. The countdown and the search's clock
/// are patched in place (`aidesk::animate`), so neither a new fill-in time
/// nor a search moving to another choice redraws the desk.
fn drawn_queue(state: &LobbyState) -> QueueState {
    let mut queue = state.ranked_net.shown_queue().clone();
    if let QueueState::Waiting {
        ai_fill_in_at,
        queued_at,
        key,
        ..
    } = &mut queue
    {
        *ai_fill_in_at = None;
        *queued_at = 0;
        *key = [0; 16];
    }
    queue
}

pub(super) fn look(
    state: &LobbyState,
    own: Option<OwnRank>,
    settings: Option<&crate::settings::ClientSettings>,
) -> Look {
    Look {
        waiting_consent: state.ranked_net.waiting_consent(),
        format: effective_format(state),
        eligible: state.has_central_account(),
        held: state.lobby.awaiting().is_some(),
        // A search moving to another choice is still the search it was.
        busy: state.ranked_net.busy && !state.ranked_net.switching(),
        recover: state.ranked_net.needs_deck,
        played: state.ranked_net.played,
        error: state.ranked_net.error,
        deck_rejection: state.ranked_net.deck_rejection.clone(),
        opponents: super::choice::shown(state, settings),
        first_win: matches!(
            state.ranked_net.shown_queue(),
            QueueState::Finished { match_id, .. } if state.ranked.first_win == Some(*match_id)
        ),
        opponent: state
            .ranked_net
            .opponent()
            .map(|o| (o.name.clone(), o.ai.clone())),
        queue: drawn_queue(state),
        deck: selected(state).map(|(id, d)| (id, d.name.clone())),
        options: if state.ranked.show_decks {
            let fmt = effective_format(state).as_str();
            crate::lobby::deck_picker::filter_and_sort(
                state.lobby.decks(),
                state.lobby.staged_delete(),
                Some(fmt),
                state.lobby.field(crate::lobby::Field::DeckSearch),
                &state.deck_picker,
            )
            .into_iter()
            .filter_map(|idx| {
                let d = &state.lobby.decks()[idx];
                uuid::Uuid::parse_str(&d.id)
                    .ok()
                    .map(|id| (id, d.name.clone()))
            })
            .collect()
        } else {
            Vec::new()
        },
        picker: state.ranked.show_decks,
        deck_page: state.ranked.deck_page,
        deck_picker_rev: state.deck_picker.revision,
        deck_search: if state.ranked.show_decks {
            state
                .lobby
                .field(crate::lobby::Field::DeckSearch)
                .to_owned()
        } else {
            String::new()
        },
        deck_search_focused: state.ranked.show_decks
            && state.lobby.focus() == crate::lobby::Field::DeckSearch,
        own,
        preview: preview::look(state),
    }
}

/// The search's clock, and the seconds it last wrote.
#[derive(Component)]
pub(super) struct WaitingSince {
    seconds: Option<u64>,
}

/// Dynamic search-stage caption updated as matchmaking widens over time.
#[derive(Component)]
pub(super) struct SearchStage {
    stage: Option<u8>,
}

const DECK_PAGE: usize = 6;

pub(super) fn draw(
    commands: &mut Commands,
    parent: Entity,
    footer: Entity,
    kit: Kit,
    state: &LobbyState,
    look: &Look,
) -> bool {
    let lang = kit.lang();
    let title = parts::marked_line(
        commands,
        kit,
        glyph::BULLSEYE,
        Phrase::RankedQueue.text(lang),
        kit.m.head,
        tokens::INK,
    );
    let heading_height = kit.m.hit;
    commands
        .entity(title)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.min_height = px(heading_height);
        });
    commands.entity(parent).add_child(title);
    own_rank(commands, parent, kit, look);
    if !look.eligible {
        label(
            commands,
            parent,
            kit,
            Phrase::RankedSignIn.text(lang),
            kit.m.text,
            tokens::MUTED,
        );
        return false;
    }
    error(commands, parent, kit, look);
    if !show_status(commands, parent, kit, state, look) {
        return false;
    }
    if look.recover {
        label(
            commands,
            parent,
            kit,
            Phrase::RankedRecover.text(lang),
            kit.m.text,
            tokens::ACCENT,
        );
    }
    deck_picker(commands, parent, kit, state, look);
    if look.deck.is_some() && !look.recover {
        preview::draw(commands, parent, kit, &look.preview);
        super::aidesk::opponents(commands, parent, kit, look.opponents);
    }
    let has_action = join_button(commands, parent, footer, kit, look);
    placement_help(commands, parent, kit, look);
    has_action
}

/// The account's standing in the format: its badge, rank and Elo, the
/// season's record, and while it is placed a bar of the ten placement games.
fn own_rank(commands: &mut Commands, parent: Entity, kit: Kit, look: &Look) {
    let lang = kit.lang();
    let Some(OwnRank {
        rank,
        placements,
        elo,
        record,
        career,
    }) = look.own
    else {
        return;
    };
    let group = parts::row(commands, kit, false);
    commands.entity(group).entry::<Node>().and_modify(|mut n| {
        n.width = Val::Percent(100.0);
    });
    commands.entity(parent).add_child(group);
    let badge = commands
        .spawn((
            Node {
                width: kit.m.px(48.0),
                height: kit.m.px(48.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(art) = crate::rank_art::RankArt::badge(
        league_name(rank.league, Lang::En),
        rank.division,
        false,
        rank.champion_place.map(u32::from),
    ) {
        commands.entity(badge).insert(art);
    }
    commands.entity(group).add_child(badge);
    let words = super::draw::column(commands, group, kit);
    commands.entity(words).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.0;
        n.row_gap = Val::Px(2.0);
    });
    let name = parts::line(
        commands,
        kit,
        &rank_name(rank, lang),
        kit.m.head,
        tokens::INK,
    );
    commands
        .entity(name)
        .insert(crate::hud::tf_bold(kit.fonts, kit.m.head));
    commands.entity(words).add_child(name);
    let placing = rank.league == League::Unranked;
    let figures = if placing {
        Phrase::RankedPlacements.fill(lang, &[&placements.to_string()])
    } else {
        let elo = elo.map(|value| Phrase::RankedElo.fill(lang, &[&value.to_string()]));
        let record = record.map(|(wins, losses, draws)| {
            Phrase::RankedRecord.fill(
                lang,
                &[&wins.to_string(), &losses.to_string(), &draws.to_string()],
            )
        });
        elo.into_iter()
            .chain(record)
            .collect::<Vec<_>>()
            .join(" · ")
    };
    if !figures.is_empty() {
        label(commands, words, kit, &figures, kit.m.small, tokens::ACCENT);
    }
    if placing {
        let bar = parts::meter(
            commands,
            kit,
            f32::from(placements.min(10)) / 10.0,
            Val::Percent(100.0),
            tokens::ACCENT,
        );
        commands.entity(words).add_child(bar);
    }
    figures_row(commands, parent, kit, record, career);
}

/// The standing's figures in three equal cells under the rank (owner,
/// 25.11.2026: "Statistiken"): the season's win rate, its games, and the
/// career's games over every season. Only once a game has been played: a
/// row of dashes says nothing the placement meter does not.
fn figures_row(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    record: Option<(u32, u32, u32)>,
    career: Option<api::Record>,
) {
    let lang = kit.lang();
    let season = record.map_or(0, |(wins, losses, draws)| {
        wins.saturating_add(losses).saturating_add(draws)
    });
    let career = career.map_or(season, |career| career.games.max(season));
    if career == 0 {
        return;
    }
    let row = parts::row(commands, kit, false);
    commands.entity(row).entry::<Node>().and_modify(|mut n| {
        n.width = Val::Percent(100.0);
        n.flex_wrap = FlexWrap::NoWrap;
        n.align_items = AlignItems::Stretch;
    });
    commands.entity(parent).add_child(row);
    let rate = record
        .and_then(|(wins, _, _)| super::win_rate(wins, season))
        .map_or_else(
            || "—".to_owned(),
            |rate| {
                if lang == Lang::De {
                    format!("{rate}\u{a0}%")
                } else {
                    format!("{rate}%")
                }
            },
        );
    for (icon, value, name) in [
        (glyph::PERCENT, rate, Phrase::RankedStatWinRate),
        (glyph::FINISH, season.to_string(), Phrase::RankedStatSeason),
        (glyph::HISTORY, career.to_string(), Phrase::RankedStatCareer),
    ] {
        parts::stat(commands, row, kit, icon, &value, name.text(lang));
    }
}

fn error(commands: &mut Commands, parent: Entity, kit: Kit, look: &Look) {
    let lang = kit.lang();
    if let Some(err) = look.error {
        let why = match err {
            baylee_account::Error::Unavailable => Phrase::RankedServiceError,
            baylee_account::Error::Busy => Phrase::RankedBusy,
            baylee_account::Error::Conflict => Phrase::RankedDeckChanged,
            baylee_account::Error::Rejected => Phrase::RankedRejected,
            baylee_account::Error::UpdateRequired => Phrase::RankedUpdate,
            baylee_account::Error::TermsRequired => Phrase::RankedTerms,
        };
        let box_node = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: kit.m.px(6.0),
                    padding: UiRect::all(kit.m.px(10.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(tokens::DANGER.with_alpha(0.12)),
                BorderColor::all(tokens::DANGER.with_alpha(0.45)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(parent).add_child(box_node);
        let headline = parts::marked_line(
            commands,
            kit,
            glyph::CLOSE,
            why.text(lang),
            kit.m.small,
            tokens::DANGER,
        );
        commands.entity(box_node).add_child(headline);
        if let Some(detail) = &look.deck_rejection {
            label(commands, box_node, kit, detail, kit.m.small, tokens::INK);
        }
        btn(
            commands,
            box_node,
            kit,
            Phrase::ShellRetry.text(lang),
            Action::Refresh,
            (&super::ORDER, "queue", 2),
            false,
        );
    }
}

/// Leave the queue, standing where it is while its answer comes, greyed.
fn leave_button(commands: &mut Commands, parent: Entity, kit: Kit, busy: bool) {
    let lang = kit.lang();
    let leave = controls::button_compact(
        commands,
        kit,
        None,
        Phrase::RankedCancel.text(lang),
        Weight::Secondary,
        if busy {
            Live::No(Phrase::RankedLeaving.text(lang))
        } else {
            Live::Yes
        },
        Press::Ranked(Action::Cancel),
    );
    if !busy {
        orders::item(commands, leave, &super::ORDER, "queue", 1);
    }
    commands.entity(parent).add_child(leave);
}

#[allow(clippy::too_many_lines)]
fn show_status(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    state: &LobbyState,
    look: &Look,
) -> bool {
    let lang = kit.lang();
    match &look.queue {
        QueueState::Idle => {}
        QueueState::Waiting { format, .. } => {
            waiting(commands, parent, kit, state, *format);
            leave_button(commands, parent, kit, look.busy);
            super::aidesk::opponents(commands, parent, kit, look.opponents);
            if !look.recover {
                return false;
            }
        }
        QueueState::Assigned { assignment, .. } => {
            let banner = commands
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: kit.m.px(8.0),
                        padding: UiRect::all(kit.m.px(14.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(tokens::CONTROL.with_alpha(0.65)),
                    BorderColor::all(tokens::GOLD.with_alpha(0.75)),
                    super::aura::RankedAura::found(),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(parent).add_child(banner);
            let words = if look.waiting_consent {
                Phrase::RankedHostsWaiting.text(lang).to_owned()
            } else {
                Phrase::RankedAssigned.fill(lang, &[format_name(assignment.format, lang)])
            };
            let title = parts::marked_line(
                commands,
                kit,
                glyph::TROPHY,
                &words,
                kit.m.head * 0.95,
                tokens::GOLD,
            );
            commands.entity(banner).add_child(title);
            super::aidesk::opponent_line(
                commands,
                banner,
                kit,
                Phrase::RankedOpponent,
                look.named_opponent(assignment.opponent_ai.as_ref()),
            );
            if look.played == Some(assignment.match_id) && !look.busy {
                btn(
                    commands,
                    banner,
                    kit,
                    Phrase::RankedResume.text(lang),
                    Action::Resume,
                    (&super::ORDER, "queue", 0),
                    true,
                );
            }
            if !look.recover {
                return false;
            }
        }
        QueueState::Finished {
            deck,
            outcome,
            seat,
            elo,
            delta,
            format,
            before,
            after,
            opponent_ai,
            ..
        } => {
            let deck_progress = if deck.after.league == League::Unranked {
                Phrase::RankedPlacements.fill(lang, &[&deck.placement_games.to_string()])
            } else {
                rank_name(deck.after, lang)
            };
            let deck_receipt = Phrase::RankedDeckResult.fill(
                lang,
                &[
                    &format!("{:+}", deck.delta),
                    &deck.elo.to_string(),
                    &deck_progress,
                ],
            );
            result_card(
                commands,
                parent,
                kit,
                Settled {
                    format: *format,
                    result: result(*outcome, *seat),
                    elo: *elo,
                    delta: *delta,
                    before: *before,
                    after: *after,
                    deck: &deck_receipt,
                    opponent: look.named_opponent(opponent_ai.as_ref()),
                    first_win: look.first_win,
                },
            );
        }
    }

    true
}

/// A settled game from this seat's side.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Won,
    Lost,
    Drawn,
}

fn result(outcome: Outcome, seat: u8) -> Verdict {
    match (outcome, seat) {
        (Outcome::FirstWins, 0) | (Outcome::SecondWins, 1) => Verdict::Won,
        (Outcome::Draw, _) => Verdict::Drawn,
        _ => Verdict::Lost,
    }
}

impl Verdict {
    fn phrase(self) -> Phrase {
        match self {
            Self::Won => Phrase::RankedWon,
            Self::Lost => Phrase::RankedLost,
            Self::Drawn => Phrase::RankedDrawn,
        }
    }

    /// Its glyph and ink: the cup in gold, the cross in danger, the
    /// handshake in muted ink.
    fn look(self) -> (char, Color) {
        match self {
            Self::Won => (glyph::TROPHY, tokens::GOLD),
            Self::Lost => (glyph::CLOSE, tokens::DANGER),
            Self::Drawn => ('\u{f2b5}', tokens::MUTED),
        }
    }
}

pub(super) fn receipt(
    lang: Lang,
    format: Format,
    outcome: Outcome,
    seat: u8,
    elo: i32,
    delta: i32,
) -> String {
    Phrase::RankedReceipt.fill(
        lang,
        &[
            format_name(format, lang),
            result(outcome, seat).phrase().text(lang),
            &format!("{delta:+}"),
            &elo.to_string(),
        ],
    )
}

/// What the result card says about a settled game.
struct Settled<'a> {
    format: Format,
    result: Verdict,
    elo: i32,
    delta: i32,
    before: api::Rank,
    after: api::Rank,
    /// The deck's line, already in words.
    deck: &'a str,
    /// The opponent's handle and, for an AI player, its badge.
    opponent: (
        Option<&'a str>,
        Option<&'a baylee_client_core::aiplayers::AiBadge>,
    ),
    /// Whether it was the first win against that AI.
    first_win: bool,
}

/// A rank's small badge, as the result card shows it before and after.
fn rank_badge(commands: &mut Commands, kit: Kit, rank: api::Rank) -> Entity {
    let node = commands
        .spawn((
            Node {
                width: kit.m.px(34.0),
                height: kit.m.px(34.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(art) = crate::rank_art::RankArt::badge(
        league_name(rank.league, Lang::En),
        rank.division,
        false,
        rank.champion_place.map(u32::from),
    ) {
        commands.entity(node).insert(art);
    }
    node
}

/// The last settled game as a card: the result in its colour, the rank
/// before and after it, the Elo it moved and where it stands, the deck's line.
fn result_card(commands: &mut Commands, parent: Entity, kit: Kit, settled: Settled<'_>) {
    let lang = kit.lang();
    let (icon, ink) = settled.result.look();
    let card = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(5.0),
                padding: UiRect::all(kit.m.px(10.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.45)),
            BorderColor::all(ink.with_alpha(0.55)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(card);
    let head = parts::row(commands, kit, false);
    commands.entity(card).add_child(head);
    let title = parts::marked_line(
        commands,
        kit,
        icon,
        settled.result.phrase().text(lang),
        kit.m.head,
        ink,
    );
    let grow = parts::grow(commands);
    let format = parts::line(
        commands,
        kit,
        format_name(settled.format, lang),
        kit.m.small,
        tokens::MUTED,
    );
    commands.entity(head).add_children(&[title, grow, format]);
    let line = parts::row(commands, kit, false);
    commands.entity(card).add_child(line);
    let from = rank_badge(commands, kit, settled.before);
    let arrow = commands
        .spawn((
            Text::new(glyph::ARROW_RIGHT.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    let to = rank_badge(commands, kit, settled.after);
    let name = parts::line(
        commands,
        kit,
        &rank_name(settled.after, lang),
        kit.m.text,
        tokens::INK,
    );
    let grow = parts::grow(commands);
    let moved = match settled.delta.cmp(&0) {
        std::cmp::Ordering::Greater => tokens::GAIN,
        std::cmp::Ordering::Less => tokens::DANGER,
        std::cmp::Ordering::Equal => tokens::MUTED,
    };
    let delta = parts::badge(
        commands,
        kit,
        &format!(
            "{:+} · {}",
            settled.delta,
            Phrase::RankedElo.fill(lang, &[&settled.elo.to_string()])
        ),
        moved,
    );
    commands
        .entity(line)
        .add_children(&[from, arrow, to, name, grow, delta]);
    super::aidesk::opponent_line(commands, card, kit, Phrase::RankedAgainst, settled.opponent);
    if settled.opponent.1.is_some() {
        // The first win against this AI, as this device counted it.
        if settled.first_win {
            let mark = parts::marked_line(
                commands,
                kit,
                glyph::TROPHY,
                Phrase::RankedFirstWin.text(lang),
                kit.m.small,
                tokens::GOLD,
            );
            commands.entity(card).add_child(mark);
        }
    }
    label(
        commands,
        card,
        kit,
        settled.deck,
        kit.m.small,
        tokens::ACCENT,
    );
}

/// Search status and elapsed time over the firelit matchmaking surface.
#[allow(clippy::too_many_lines)]
fn waiting(commands: &mut Commands, parent: Entity, kit: Kit, state: &LobbyState, format: Format) {
    let lang = kit.lang();
    let card = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(10.0),
                padding: UiRect::all(kit.m.px(14.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(0.97)),
            BorderColor::all(tokens::GOLD.with_alpha(0.55)),
            super::aura::RankedAura::search(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(card);

    let head = parts::row(commands, kit, false);
    commands.entity(card).add_child(head);
    let crest = commands
        .spawn((
            Node {
                width: kit.m.px(36.0),
                height: kit.m.px(36.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(tokens::GOLD.with_alpha(0.11)),
            BorderColor::all(tokens::GOLD.with_alpha(0.64)),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(glyph::HOURGLASS.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .id();

    let title_col = super::draw::column(commands, head, kit);
    commands
        .entity(title_col)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.flex_grow = 1.0;
            n.row_gap = Val::Px(2.0);
        });
    let title_words = Phrase::RankedSearching.fill(lang, &[format_name(format, lang)]);
    let title = commands
        .spawn((
            Text::new(title_words),
            crate::hud::tf_bold(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    let stage = commands
        .spawn((
            SearchStage { stage: None },
            Text::new(search_stage_text(lang, 0)),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(title_col).add_children(&[title, stage]);

    let clock_pill = commands
        .spawn((
            Node {
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(4.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_PILL)),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(5.0),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(0.85)),
            BorderColor::all(tokens::GOLD.with_alpha(0.42)),
            Pickable::IGNORE,
        ))
        .id();
    let clock_icon = commands
        .spawn((
            Text::new(glyph::STOPWATCH.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.9),
            TextColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .id();
    let clock = parts::line(commands, kit, "0:00", kit.m.small, tokens::INK);
    commands
        .entity(clock)
        .insert((WaitingSince { seconds: None }, super::aidesk::counting(kit)));
    commands
        .entity(clock_pill)
        .add_children(&[clock_icon, clock]);
    commands.entity(head).insert_children(0, &[crest]);
    commands.entity(head).add_child(clock_pill);

    // Locked deck mini-strip so player sees their queued deck clearly
    if let Some((_, deck_summary)) = selected(state) {
        let strip = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(8.0),
                    padding: UiRect::axes(kit.m.px(10.0), kit.m.px(6.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                parts::identity_gradient(&deck_summary.identity),
                BorderColor::all(tokens::BORDER),
                Pickable::IGNORE,
            ))
            .id();
        let lock_icon = commands
            .spawn((
                Text::new(glyph::LIBRARY.to_string()),
                crate::hud::icon_tf(kit.fonts, kit.m.small),
                TextColor(tokens::ACCENT),
                Pickable::IGNORE,
            ))
            .id();
        let name = commands
            .spawn((
                Text::new(&deck_summary.name),
                crate::hud::tf_bold(kit.fonts, kit.m.small),
                TextColor(tokens::INK),
                TextLayout::no_wrap(),
                crate::buildui::ElideText::new(&deck_summary.name),
                Node {
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    min_width: Val::Px(0.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(strip).add_children(&[lock_icon, name]);
        if !deck_summary.identity.is_empty() {
            let discs = parts::identity_discs(commands, kit, &deck_summary.identity);
            commands.entity(strip).add_child(discs);
        }
        commands.entity(card).add_child(strip);
    }

    // The countdown's room stands from the first second, so its coming and going moves nothing.
    super::aidesk::fill_in_slot(commands, card, kit);
}

fn search_stage_text(lang: Lang, seconds: u64) -> &'static str {
    match (lang, seconds) {
        (Lang::De, 0..=14) => "Suche Gegner in deiner Spielstärke…",
        (Lang::De, 15..=44) => "Suchbereich wird erweitert…",
        (Lang::De, _) => "Offene Gegnersuche aktiv…",
        (Lang::En, 0..=14) => "Searching near your skill rating…",
        (Lang::En, 15..=44) => "Widening matchmaking range…",
        (Lang::En, _) => "Open matchmaking active…",
    }
}

#[allow(clippy::too_many_lines)]
fn deck_picker(commands: &mut Commands, parent: Entity, kit: Kit, state: &LobbyState, look: &Look) {
    let lang = kit.lang();
    let format_key = look.format.as_str();
    let selected_pair = selected(state);
    if let Some((selected_id, chosen_deck)) = selected_pair {
        let line = parts::caption(commands, kit, Phrase::RankedChosenDeck.text(lang));
        commands.entity(parent).add_child(line);
        let rank_badge = state
            .ranked_net
            .preview
            .as_ref()
            .filter(|(fmt, id, _)| *fmt == look.format && *id == selected_id)
            .map(|(_, _, p)| format!("{} · {}", rank_name(p.rank, lang), p.elo));
        let trigger = crate::lobby::deck_picker::trigger_card(
            commands,
            kit,
            lang,
            Some(chosen_deck),
            Phrase::RankedChosenDeck.text(lang),
            rank_badge.as_deref(),
            look.picker,
            Press::Ranked(Action::ToggleDecks),
        );
        orders::stop(commands, trigger, &super::ORDER, "deck");
        commands.entity(parent).add_child(trigger);

        if look.picker {
            let bar = crate::lobby::deck_picker::toolbar(
                commands,
                kit,
                state,
                lang,
                Some(format_key),
                false,
            );
            commands.entity(parent).add_child(bar);

            let filtered = crate::lobby::deck_picker::filter_and_sort(
                state.lobby.decks(),
                state.lobby.staged_delete(),
                Some(format_key),
                state.lobby.field(crate::lobby::Field::DeckSearch),
                &state.deck_picker,
            );
            let decks: Vec<(uuid::Uuid, &DeckSummary)> = filtered
                .into_iter()
                .filter_map(|idx| {
                    let d = &state.lobby.decks()[idx];
                    uuid::Uuid::parse_str(&d.id).ok().map(|id| (id, d))
                })
                .collect();

            if decks.is_empty() {
                let empty_msg = if lang == Lang::De {
                    "Keine passenden Decks für dieses Format."
                } else {
                    "No matching decks for this format."
                };
                label(commands, parent, kit, empty_msg, kit.m.small, tokens::MUTED);
            } else {
                let page = look
                    .deck_page
                    .min(decks.len().saturating_sub(1) / DECK_PAGE);
                for (idx, (id, d)) in decks
                    .iter()
                    .skip(page * DECK_PAGE)
                    .take(DECK_PAGE)
                    .enumerate()
                {
                    let tile_rank = state
                        .ranked_net
                        .preview
                        .as_ref()
                        .filter(|(fmt, pid, _)| *fmt == look.format && pid == id)
                        .map(|(_, _, p)| format!("{} · {}", rank_name(p.rank, lang), p.elo));
                    let tile = crate::lobby::deck_picker::deck_tile(
                        commands,
                        kit,
                        lang,
                        d,
                        crate::lobby::deck_picker::TileConfig {
                            selected: *id == selected_id,
                            enabled: !d.legality.illegal(),
                            press: Press::Ranked(Action::Deck(*id)),
                            disabled_hint: d.legality.illegal().then(|| {
                                if lang == Lang::De {
                                    "Deck ist für dieses Ranglisten-Format nicht legal."
                                } else {
                                    "Deck is not legal for this ranked format."
                                }
                                .to_owned()
                            }),
                            rank_badge: tile_rank.as_deref(),
                            extra_badge: None,
                            compact: true,
                        },
                    );
                    orders::item(commands, tile, &super::ORDER, "deck-choice", idx);
                    commands.entity(parent).add_child(tile);
                }
                if decks.len() > DECK_PAGE {
                    let row = parts::row(commands, kit, true);
                    commands.entity(parent).add_child(row);
                    if page > 0 {
                        btn(
                            commands,
                            row,
                            kit,
                            Phrase::ChallengePrevious.text(lang),
                            Action::DeckPage(page - 1),
                            (&super::ORDER, "deck-choice", DECK_PAGE),
                            false,
                        );
                    }
                    if (page + 1) * DECK_PAGE < decks.len() {
                        btn(
                            commands,
                            row,
                            kit,
                            Phrase::ChallengeNext.text(lang),
                            Action::DeckPage(page + 1),
                            (&super::ORDER, "deck-choice", DECK_PAGE + 1),
                            false,
                        );
                    }
                }
            }
        }
    }
}

fn join_button(
    commands: &mut Commands,
    parent: Entity,
    footer: Entity,
    kit: Kit,
    look: &Look,
) -> bool {
    let lang = kit.lang();
    if look.deck.is_none() && !look.held {
        // No deck to play yet: the desk says so in its middle and leads to
        // the deck library, instead of a grey button and a line beside it.
        let to_decks = controls::button_with_icon(
            commands,
            kit,
            glyph::LIBRARY,
            Phrase::ShellDecks.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            Press::Hub(crate::lobby::HubPress::Tab(crate::lobby::Hub::Decks)),
        );
        orders::stop(commands, to_decks, &super::ORDER, "queue");
        let empty = crate::shellkit::states::empty(
            commands,
            kit,
            glyph::LIBRARY,
            Phrase::RankedNoDeck.text(lang),
            Some(to_decks),
        );
        commands.entity(parent).add_child(empty);
        false
    } else {
        let reason = if look.held {
            Some(Phrase::ChallengeLeaveTable)
        } else if look.busy {
            Some(Phrase::RankedJoining)
        } else {
            None
        };
        let join = ornate_join_cta(commands, kit, look, reason);
        if reason.is_none() {
            orders::stop(commands, join, &super::ORDER, "queue");
        }
        commands.entity(footer).add_child(join);
        if let Some(r) = reason {
            label(
                commands,
                footer,
                kit,
                r.text(lang),
                kit.m.small,
                tokens::MUTED,
            );
        }
        true
    }
}

/// Sculpted gold/filigree corner bracket accent on the Ranked matchmaking CTA.
fn cta_corner_filigree(commands: &mut Commands, face: Entity, gold: Color, top: bool, left: bool) {
    let inset = px_fixed(5.5);
    let edge = px_fixed(1.5);
    let accent = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: if top { inset } else { Val::Auto },
                bottom: if top { Val::Auto } else { inset },
                left: if left { inset } else { Val::Auto },
                right: if left { Val::Auto } else { inset },
                width: px_fixed(9.0),
                height: px_fixed(9.0),
                border: UiRect {
                    top: if top { edge } else { Val::ZERO },
                    bottom: if top { Val::ZERO } else { edge },
                    left: if left { edge } else { Val::ZERO },
                    right: if left { Val::ZERO } else { edge },
                },
                ..default()
            },
            BorderColor::all(gold),
            Pickable::IGNORE,
        ))
        .id();
    let stud = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: if top { px_fixed(1.5) } else { Val::Auto },
                bottom: if top { Val::Auto } else { px_fixed(1.5) },
                left: if left { px_fixed(1.5) } else { Val::Auto },
                right: if left { Val::Auto } else { px_fixed(1.5) },
                width: px_fixed(2.5),
                height: px_fixed(2.5),
                border_radius: BorderRadius::all(px_fixed(1.0)),
                ..default()
            },
            BackgroundColor(gold),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(accent).add_child(stud);
    commands.entity(face).add_child(accent);
}

/// Ornate, gilded double-frame matchmaking CTA ("Gegner suchen") with heraldic
/// crest medallion, filigree corner brackets, and ember/gold aura shader.
#[allow(clippy::too_many_lines)]
fn ornate_join_cta(
    commands: &mut Commands,
    kit: Kit,
    look: &Look,
    reason: Option<Phrase>,
) -> Entity {
    let lang = kit.lang();
    let live = reason.is_none();
    let gold = if live {
        Color::srgb(0.95, 0.77, 0.30)
    } else {
        tokens::MUTED.with_alpha(0.45)
    };
    let ink = if live {
        Color::srgb(0.99, 0.96, 0.89)
    } else {
        tokens::DISABLED
    };
    let bg = if live {
        Color::srgb(0.10, 0.11, 0.16)
    } else {
        tokens::CONTROL.with_alpha(0.60)
    };
    let hot = Color::srgb(0.20, 0.15, 0.09);
    let border_rest = if live {
        Color::srgb(0.84, 0.65, 0.24)
    } else {
        tokens::BORDER
    };
    let border_hot = Color::srgb(1.0, 0.88, 0.50);
    let border_press = Color::srgb(0.68, 0.50, 0.18);

    let face = commands
        .spawn((
            Role::Button,
            Node {
                width: Val::Percent(100.0),
                min_height: kit.m.px(56.0),
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(9.0)),
                column_gap: kit.m.px(11.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                border: UiRect::all(px_fixed(2.0)),
                border_radius: BorderRadius::all(px_fixed(10.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border_rest),
            super::aura::RankedAura::queue_cta(live),
        ))
        .id();
    if live {
        commands.entity(face).insert((
            surfaces::elevation_control(),
            Feel::tinting_to(bg, hot),
            FeelBorder {
                rest: border_rest,
                hot: border_hot,
                press: border_press,
            },
            FeelShadow,
            ClickPulse::gold(),
            UiTransform::default(),
        ));
    } else {
        commands
            .entity(face)
            .insert(surfaces::elevation_control_disabled());
    }

    // Inner hairline filigree frame (sculpted double gold frame).
    let inner_frame = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(3.5),
                right: px_fixed(3.5),
                top: px_fixed(3.5),
                bottom: px_fixed(3.5),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(6.5)),
                ..default()
            },
            BorderColor::all(gold.with_alpha(if live { 0.48 } else { 0.22 })),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_child(inner_frame);

    let filigree = gold.with_alpha(if live { 0.84 } else { 0.30 });
    for (top, left) in [(true, true), (true, false), (false, true), (false, false)] {
        cta_corner_filigree(commands, face, filigree, top, left);
    }

    // Subtle top & bottom central gilded crown pins.
    for is_top in [true, false] {
        let holder = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.0),
                    right: px_fixed(0.0),
                    top: if is_top { px_fixed(2.5) } else { Val::Auto },
                    bottom: if is_top { Val::Auto } else { px_fixed(2.5) },
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let pin = commands
            .spawn((
                Node {
                    width: kit.m.px(38.0),
                    height: px_fixed(1.5),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(gold.with_alpha(if live { 0.72 } else { 0.25 })),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(holder).add_child(pin);
        commands.entity(face).add_child(holder);
    }

    // Left heraldic crest medallion with double ring and shield emblem.
    let crest = commands
        .spawn((
            Node {
                width: kit.m.px(36.0),
                height: kit.m.px(36.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.5)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(gold.with_alpha(if live { 0.16 } else { 0.06 })),
            BorderColor::all(gold.with_alpha(if live { 0.88 } else { 0.32 })),
            Pickable::IGNORE,
        ))
        .id();
    let crest_inner = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(2.5),
                right: px_fixed(2.5),
                top: px_fixed(2.5),
                bottom: px_fixed(2.5),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BorderColor::all(gold.with_alpha(if live { 0.42 } else { 0.18 })),
            Pickable::IGNORE,
        ))
        .id();
    let crest_glyph = commands
        .spawn((
            Text::new(glyph::SHIELD.to_string()),
            icon_tf(kit.fonts, kit.m.text * 0.96),
            TextColor(if live {
                Color::srgb(1.0, 0.90, 0.56)
            } else {
                ink
            }),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(crest)
        .add_children(&[crest_inner, crest_glyph]);

    // Center title + format sub-caption.
    let center = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px_fixed(1.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let label_phrase = if look.recover {
        Phrase::RankedRestore
    } else {
        Phrase::RankedStart
    };
    let title = commands
        .spawn((
            Text::new(label_phrase.text(lang)),
            tf_bold(kit.fonts, kit.m.head * 0.94),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let sub = commands
        .spawn((
            Text::new(format_name(look.format, lang)),
            tf(kit.fonts, kit.m.small * 0.84),
            TextColor(if live {
                Color::srgb(0.92, 0.80, 0.50)
            } else {
                tokens::DISABLED
            }),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(center).add_children(&[title, sub]);

    // Right balancing heraldic action ring.
    let trailing = commands
        .spawn((
            Node {
                width: kit.m.px(28.0),
                height: kit.m.px(28.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(gold.with_alpha(if live { 0.12 } else { 0.04 })),
            BorderColor::all(gold.with_alpha(if live { 0.58 } else { 0.22 })),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(glyph::ARROW_RIGHT.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.92),
            TextColor(if live {
                Color::srgb(1.0, 0.89, 0.54)
            } else {
                ink
            }),
            Pickable::IGNORE,
        ))
        .id();

    commands
        .entity(face)
        .add_children(&[crest, center, trailing]);
    let wrapper = if let Some(why) = reason {
        let hit = controls::hit(
            commands,
            kit,
            face,
            (Press::Ranked(Action::Join), controls::Disabled),
        );
        controls::attach_tooltip(commands, hit, kit, why.text(lang));
        hit
    } else {
        controls::hit(commands, kit, face, Press::Ranked(Action::Join))
    };
    commands
        .entity(wrapper)
        .entry::<Node>()
        .and_modify(|mut n| n.width = Val::Percent(100.0));
    wrapper
}

fn placement_help(commands: &mut Commands, parent: Entity, kit: Kit, look: &Look) {
    let lang = kit.lang();
    label(
        commands,
        parent,
        kit,
        &Phrase::RankedPublicHelp.fill(lang, &[format_name(look.format, lang)]),
        kit.m.small,
        tokens::MUTED,
    );
    // How placement works matters while one is being placed, not after.
    if look
        .own
        .is_none_or(|own| own.rank.league == League::Unranked)
    {
        label(
            commands,
            parent,
            kit,
            Phrase::RankedPlacementHelp.text(lang),
            kit.m.small,
            tokens::MUTED,
        );
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn animate(
    state: Res<LobbyState>,
    mut clocks: Query<(&mut WaitingSince, &mut Text), Without<SearchStage>>,
    mut stages: Query<(&mut SearchStage, &mut Text), Without<WaitingSince>>,
) {
    if clocks.is_empty() {
        return;
    }
    let now = state.ranked_net.central_now();
    let since = state.ranked_net.searching_since().unwrap_or(now);
    let seconds = u64::try_from(now.saturating_sub(since)).unwrap_or(0);
    let lang = state.lobby.lang();
    for (mut marker, mut text) in &mut clocks {
        if marker.seconds != Some(seconds) {
            marker.seconds = Some(seconds);
            text.0 = format!("{}:{:02}", seconds / 60, seconds % 60);
        }
    }
    let stage_id = match seconds {
        0..=14 => 0,
        15..=44 => 1,
        _ => 2,
    };
    for (mut marker, mut text) in &mut stages {
        if marker.stage != Some(stage_id) {
            marker.stage = Some(stage_id);
            search_stage_text(lang, seconds).clone_into(&mut text.0);
        }
    }
}
