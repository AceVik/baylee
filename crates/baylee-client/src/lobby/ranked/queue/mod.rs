//! Compact player standing hero card, single displayed deck choice, inline deck
//! rating, compact Human-only switch, explicit league-adaptive queue CTA, and
//! the last settled result.
use super::aura::{LeagueTheme, RankedAura};
use super::board::{WldSummary, league_glyph};
use super::draw::{btn, label};
use super::{
    Action, Format, Kit, Lang, League, Live, LobbyState, OwnRank, Phrase, Press, Weight, api,
    controls, format_name, league_name, orders, parts, preview, rank_name, tokens,
};
use crate::ambience::{Feel, FeelBorder, FeelShadow};
use crate::hud::{glyph, icon_tf, tf, tf_bold};
use crate::lobby::hint::HoverHint;
use crate::shellkit::{Role, metrics::px_fixed, surfaces};
use api::{Outcome, QueueState};
use baylee_client_core::aiplayers::Opponents;
use baylee_client_core::lobby::DeckSummary;
use bevy::prelude::*;
use bevy::ui::{BackgroundGradient, ColorStop, LinearGradient};

/// Marker placed on the `"Gegner suchen"` / `"Find opponent"` button face that
/// wears [`RankedAura`] and league-adaptive metallic styling.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct QueueCtaFace {
    pub(crate) league: League,
    pub(crate) live: bool,
    pub(crate) recover: bool,
}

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

    fn current_league(&self) -> League {
        self.own.map_or(League::Unranked, |own| own.rank.league)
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
    // Compact desk header with subtle public-standings info tooltip.
    let head = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                min_height: kit.m.px(28.0),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = parts::marked_line(
        commands,
        kit,
        glyph::BULLSEYE,
        Phrase::RankedQueue.text(lang),
        kit.m.head * 0.94,
        tokens::INK,
    );
    let info_badge = commands
        .spawn((
            Node {
                width: kit.m.px(22.0),
                height: kit.m.px(22.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.45)),
            BorderColor::all(tokens::BORDER.with_alpha(0.55)),
            HoverHint(Phrase::RankedPublicHelp.fill(lang, &[format_name(look.format, lang)])),
            Pickable::default(),
        ))
        .with_child((
            Text::new(glyph::INFO.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.78),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head).add_children(&[title, info_badge]);
    commands.entity(parent).add_child(head);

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
            kit.m.small,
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

/// Unified, league-tinted compact standing card: emblem, rank, highlighted Elo
/// pill, W/L/D + mini ratio bar (or 10-game placement meter), and a compact
/// 3-cell stat strip (Winrate, Season matches, Career matches) with zero lost info.
#[allow(clippy::too_many_lines)]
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
    let theme = LeagueTheme::for_league(rank.league);
    let placing = rank.league == League::Unranked;

    let card = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(7.0),
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(8.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(9.0)),
                overflow: Overflow::clip(),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(theme.bg_hot.with_alpha(0.75), Val::Percent(0.0)),
                ColorStop::new(tokens::PANEL.with_alpha(0.88), Val::Percent(100.0)),
            ])),
            BorderColor::all(theme.metal.with_alpha(0.45)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(card);

    // Subtle top metallic accent hairline inside the standing card.
    let top_bar = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                right: px_fixed(0.0),
                top: px_fixed(0.0),
                height: px_fixed(2.0),
                ..default()
            },
            BackgroundColor(theme.metal.with_alpha(0.62)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(card).add_child(top_bar);

    let top = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(card).add_child(top);

    let badge = commands
        .spawn((
            Node {
                width: kit.m.px(44.0),
                height: kit.m.px(44.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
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
    } else {
        commands.entity(badge).with_child((
            Text::new(league_glyph(rank.league).to_string()),
            icon_tf(kit.fonts, kit.m.head),
            TextColor(theme.gem),
            Pickable::IGNORE,
        ));
    }
    commands.entity(top).add_child(badge);

    let words = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(3.5),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(top).add_child(words);

    // Line 1: Bold Rank Name + right-aligned Elo pill.
    let head_line = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let name = commands
        .spawn((
            Text::new(rank_name(rank, lang)),
            tf_bold(kit.fonts, kit.m.head * 0.94),
            TextColor(theme.ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head_line).add_child(name);

    if !placing && let Some(value) = elo {
        let elo_pill = commands
            .spawn((
                Node {
                    padding: UiRect::axes(kit.m.px(8.0), px_fixed(2.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(theme.metal.with_alpha(0.18)),
                BorderColor::all(theme.metal.with_alpha(0.55)),
                Pickable::IGNORE,
            ))
            .with_child((
                Text::new(Phrase::RankedElo.fill(lang, &[&value.to_string()])),
                tf_bold(kit.fonts, kit.m.small * 0.90),
                TextColor(theme.gem),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(head_line).add_child(elo_pill);
    }
    commands.entity(words).add_child(head_line);

    // Line 2: Placements bar or W/L/D summary + mini proportional ratio bar.
    if placing {
        let place_txt = Phrase::RankedPlacements.fill(lang, &[&placements.to_string()]);
        label(
            commands,
            words,
            kit,
            &place_txt,
            kit.m.small * 0.90,
            theme.sub_ink,
        );
        let bar = parts::meter(
            commands,
            kit,
            f32::from(placements.min(10)) / 10.0,
            Val::Percent(100.0),
            theme.gem,
        );
        commands.entity(words).add_child(bar);
    } else if let Some((wins, losses, draws)) = record {
        let wld = WldSummary::from_counts(wins, losses, draws);
        let rec_line = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: kit.m.px(8.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let rec_text = commands
            .spawn((
                Text::new(wld.wld_text(lang)),
                tf(kit.fonts, kit.m.small * 0.88),
                TextColor(tokens::MUTED),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(rec_line).add_child(rec_text);
        if wld.games > 0 {
            let mini_bar = commands
                .spawn((
                    Node {
                        width: kit.m.px(74.0),
                        height: kit.m.px(4.0),
                        flex_direction: FlexDirection::Row,
                        border_radius: BorderRadius::all(px_fixed(2.0)),
                        overflow: Overflow::clip(),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(tokens::BORDER.with_alpha(0.35)),
                    Pickable::IGNORE,
                ))
                .id();
            for (frac, color) in [
                (wld.win_frac, tokens::GAIN),
                (wld.draw_frac, tokens::MUTED),
                (wld.loss_frac, tokens::DANGER.with_alpha(0.80)),
            ] {
                if frac > 0.001 {
                    let seg = commands
                        .spawn((
                            Node {
                                width: Val::Percent(frac * 100.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(color),
                            Pickable::IGNORE,
                        ))
                        .id();
                    commands.entity(mini_bar).add_child(seg);
                }
            }
            commands.entity(rec_line).add_child(mini_bar);
        }
        commands.entity(words).add_child(rec_line);
    }

    figures_strip(commands, card, kit, record, career);
}

/// Compact 3-cell stat strip integrated cleanly inside the player standing card:
/// Winrate, Season games, Career games.
fn figures_strip(
    commands: &mut Commands,
    card: Entity,
    kit: Kit,
    record: Option<(u32, u32, u32)>,
    career: Option<api::Record>,
) {
    let lang = kit.lang();
    let season = record.map_or(0, |(wins, losses, draws)| {
        wins.saturating_add(losses).saturating_add(draws)
    });
    let career_games = career.map_or(season, |c| c.games.max(season));
    if career_games == 0 {
        return;
    }
    let wld = record.map(|(w, l, d)| WldSummary::from_counts(w, l, d));
    let rate_text = wld
        .as_ref()
        .map_or_else(|| "—".to_owned(), |s| s.pct_label(lang));
    let rate_color = wld.as_ref().map_or(tokens::MUTED, WldSummary::rate_color);

    let strip = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                padding: UiRect::top(kit.m.px(6.0)),
                border: UiRect::top(px_fixed(1.0)),
                column_gap: kit.m.px(6.0),
                ..default()
            },
            BorderColor::all(tokens::BORDER.with_alpha(0.35)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(card).add_child(strip);

    for (icon, value, value_ink, caption) in [
        (
            glyph::PERCENT,
            rate_text,
            rate_color,
            Phrase::RankedStatWinRate.text(lang),
        ),
        (
            glyph::FINISH,
            season.to_string(),
            tokens::INK,
            Phrase::RankedStatSeason.text(lang),
        ),
        (
            glyph::HISTORY,
            career_games.to_string(),
            tokens::INK,
            Phrase::RankedStatCareer.text(lang),
        ),
    ] {
        spawn_figure_cell(commands, strip, kit, icon, value, value_ink, caption);
    }
}

fn spawn_figure_cell(
    commands: &mut Commands,
    strip: Entity,
    kit: Kit,
    icon: char,
    value: String,
    value_ink: Color,
    caption: &str,
) {
    let cell = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px_fixed(1.5),
                padding: UiRect::axes(kit.m.px(4.0), kit.m.px(3.5)),
                border_radius: BorderRadius::all(px_fixed(6.0)),
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.35)),
            Pickable::IGNORE,
        ))
        .id();
    let val_row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(5.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|r| {
            r.spawn((
                Text::new(icon.to_string()),
                icon_tf(kit.fonts, kit.m.small * 0.80),
                TextColor(value_ink.with_alpha(0.85)),
                Pickable::IGNORE,
            ));
            r.spawn((
                Text::new(value),
                tf_bold(kit.fonts, kit.m.small * 0.96),
                TextColor(value_ink),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
        })
        .id();
    let cap = commands
        .spawn((
            Text::new(caption),
            tf(kit.fonts, kit.m.small * 0.78),
            TextColor(tokens::MUTED),
            TextLayout::justify(Justify::Center),
            Node {
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(cell).add_children(&[val_row, cap]);
    commands.entity(strip).add_child(cell);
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
                    padding: UiRect::all(kit.m.px(9.0)),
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

/// Whether the desk shows the last game's result: only on its own format's
/// desk. A Commander victory stood beside the Standard ladder with its Elo
/// and no format of its own in sight (QA 06.12.2026, #12); another format's
/// desk is idle.
fn result_shown(look: &Look) -> bool {
    !matches!(&look.queue, QueueState::Finished { format, .. } if *format != look.format)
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
    let league = look.current_league();
    match &look.queue {
        QueueState::Idle => {}
        QueueState::Waiting { format, .. } => {
            waiting(commands, parent, kit, state, *format, look);
            leave_button(commands, parent, kit, look.busy);
            super::aidesk::opponents(commands, parent, kit, look.opponents);
            if !look.recover {
                return false;
            }
        }
        QueueState::Assigned { assignment, .. } => {
            let theme = LeagueTheme::for_league(league);
            let banner = commands
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: kit.m.px(7.0),
                        padding: UiRect::all(kit.m.px(12.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(theme.bg.with_alpha(0.92)),
                    BorderColor::all(tokens::GOLD.with_alpha(0.82)),
                    RankedAura::found(league),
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
                kit.m.head * 0.92,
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
        QueueState::Finished { .. } if !result_shown(look) => {}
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
                width: kit.m.px(30.0),
                height: kit.m.px(30.0),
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

/// The last settled game as a compact card: the result in its colour, the rank
/// before and after it, the Elo it moved and where it stands, the deck's line.
fn result_card(commands: &mut Commands, parent: Entity, kit: Kit, settled: Settled<'_>) {
    let lang = kit.lang();
    let (icon, ink) = settled.result.look();
    let card = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(4.5),
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(8.0)),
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
        kit.m.head * 0.90,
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
        kit.m.small * 0.96,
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
        kit.m.small * 0.90,
        tokens::ACCENT,
    );
}

/// Search status and elapsed time over the league-tinted arcane/ember
/// matchmaking shader surface (`AuraMode::Search`).
#[allow(clippy::too_many_lines)]
fn waiting(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    state: &LobbyState,
    format: Format,
    look: &Look,
) {
    let lang = kit.lang();
    let league = look.current_league();
    let theme = LeagueTheme::for_league(league);
    let card = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(8.0),
                padding: UiRect::all(kit.m.px(12.0)),
                flex_shrink: 0.,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(theme.bg.with_alpha(0.96)),
            BorderColor::all(theme.metal.with_alpha(0.68)),
            RankedAura::search(league),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(card);

    let head = parts::row(commands, kit, false);
    commands.entity(card).add_child(head);
    let crest = commands
        .spawn((
            Node {
                width: kit.m.px(34.0),
                height: kit.m.px(34.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(theme.metal.with_alpha(0.14)),
            BorderColor::all(theme.metal.with_alpha(0.72)),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(glyph::HOURGLASS.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(theme.gem),
            Pickable::IGNORE,
        ))
        .id();

    let title_col = super::draw::column(commands, head, kit);
    commands
        .entity(title_col)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.flex_grow = 1.0;
            n.min_width = px_fixed(0.);
            n.flex_basis = px_fixed(0.);
        });
    let title_words = Phrase::RankedSearchTitle.fill(lang, &[format_name(format, lang)]);
    let title = commands
        .spawn((
            Text::new(title_words),
            crate::hud::tf_bold(kit.fonts, kit.m.text * 0.96),
            TextColor(theme.ink),
            Pickable::IGNORE,
        ))
        .id();
    let stage = commands
        .spawn((
            SearchStage { stage: None },
            Text::new(search_stage_text(lang, 0)),
            crate::hud::tf(kit.fonts, kit.m.small * 0.92),
            TextColor(theme.sub_ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(title_col).add_child(title);
    commands.entity(card).add_child(stage);

    let clock_pill = commands
        .spawn((
            Node {
                padding: UiRect::axes(kit.m.px(9.0), kit.m.px(3.5)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_PILL)),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(5.0),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(tokens::PANEL.with_alpha(0.85)),
            BorderColor::all(theme.metal.with_alpha(0.52)),
            Pickable::IGNORE,
        ))
        .id();
    let clock_icon = commands
        .spawn((
            Text::new(glyph::STOPWATCH.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.88),
            TextColor(theme.gem),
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

    // Locked deck mini-strip so player sees their queued deck clearly.
    if let Some((_, deck_summary)) = selected(state) {
        let strip = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(8.0),
                    padding: UiRect::axes(kit.m.px(9.0), kit.m.px(5.5)),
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
                TextColor(theme.gem),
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

    // Reserve room from the first second only when this queue allows AI.
    if look.opponents != Opponents::People {
        super::aidesk::fill_in_slot(commands, card, kit);
    }
}

fn search_stage_text(lang: Lang, seconds: u64) -> &'static str {
    match seconds {
        0..=14 => Phrase::RankedSearchNear,
        15..=44 => Phrase::RankedSearchWidening,
        _ => Phrase::RankedSearchOpen,
    }
    .text(lang)
}

#[allow(clippy::too_many_lines)]
fn deck_picker(commands: &mut Commands, parent: Entity, kit: Kit, state: &LobbyState, look: &Look) {
    let lang = kit.lang();
    let format_key = look.format.as_str();
    let selected_pair = selected(state);
    if let Some((selected_id, chosen_deck)) = selected_pair {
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

/// How far inside the Queue CTA's frame its inner hairline stands, in
/// pixels: the channel between the two is where the plaque's light lies
/// (`ranked_aura.wesl`'s `CHANNEL`).
pub(super) const CTA_HAIRLINE_INSET: f32 = 3.5;
/// A corner bracket's place inside the frame, the width of its two strokes,
/// and its jewel stud's place inside the strokes and its size, in pixels.
const CTA_BRACKET_INSET: f32 = 5.5;
const CTA_BRACKET_EDGE: f32 = 1.5;
const CTA_STUD_INSET: f32 = 1.5;
const CTA_STUD_SIZE: f32 = 2.5;

/// A corner stud's centre from the corner of the CTA's padding box, along
/// either axis: where the shader lays a jewel's glow and its wink
/// (`ranked_aura.wesl`'s `STUD`, which a test holds to this).
#[cfg(test)]
pub(super) const fn cta_stud_centre() -> f32 {
    CTA_BRACKET_INSET + CTA_BRACKET_EDGE + CTA_STUD_INSET + CTA_STUD_SIZE * 0.5
}

/// Sculpted metallic filigree corner bracket + jewel stud on the Queue CTA.
fn cta_corner_filigree(
    commands: &mut Commands,
    face: Entity,
    metal: Color,
    stud_color: Color,
    top: bool,
    left: bool,
) {
    let inset = px_fixed(CTA_BRACKET_INSET);
    let edge = px_fixed(CTA_BRACKET_EDGE);
    let stud_inset = px_fixed(CTA_STUD_INSET);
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
            BorderColor::all(metal),
            Pickable::IGNORE,
        ))
        .id();
    let stud = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: if top { stud_inset } else { Val::Auto },
                bottom: if top { Val::Auto } else { stud_inset },
                left: if left { stud_inset } else { Val::Auto },
                right: if left { Val::Auto } else { stud_inset },
                width: px_fixed(CTA_STUD_SIZE),
                height: px_fixed(CTA_STUD_SIZE),
                border_radius: BorderRadius::all(px_fixed(1.0)),
                ..default()
            },
            BackgroundColor(stud_color),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(accent).add_child(stud);
    commands.entity(face).add_child(accent);
}

/// Ornate, league-adaptive double-frame matchmaking CTA ("Gegner suchen") with
/// heraldic crest medallion, metallic filigree corner brackets, jewel studs,
/// crown pins, and scenario-driven [`RankedAura`] WGSL shader (`ranked_aura.wesl`).
#[allow(clippy::too_many_lines)]
fn ornate_join_cta(
    commands: &mut Commands,
    kit: Kit,
    look: &Look,
    reason: Option<Phrase>,
) -> Entity {
    let lang = kit.lang();
    let live = reason.is_none();
    let league = look.current_league();
    let theme = LeagueTheme::for_league(league);

    let metal = if live {
        theme.metal
    } else {
        tokens::MUTED.with_alpha(0.45)
    };
    let gem = if live {
        theme.gem
    } else {
        tokens::MUTED.with_alpha(0.45)
    };
    let ink = if live { theme.ink } else { tokens::DISABLED };
    let sub_ink = if live {
        theme.sub_ink
    } else {
        tokens::DISABLED
    };
    let bg = if live {
        theme.bg
    } else {
        tokens::CONTROL.with_alpha(0.60)
    };
    let border_rest = if live {
        theme.border_rest
    } else {
        tokens::BORDER
    };

    let face = commands
        .spawn((
            Role::Button,
            QueueCtaFace {
                league,
                live,
                recover: look.recover,
            },
            Node {
                width: Val::Percent(100.0),
                min_height: kit.m.px(48.0),
                padding: UiRect::axes(kit.m.px(12.0), kit.m.px(6.0)),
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
            RankedAura::queue_cta(league, live, look.recover),
        ))
        .id();
    if live {
        commands.entity(face).insert((
            surfaces::elevation_control(),
            Feel::tinting_to(bg, theme.bg_hot),
            FeelBorder {
                rest: border_rest,
                hot: theme.border_hot,
                press: theme.border_press,
            },
            FeelShadow,
            theme.click_pulse(),
            UiTransform::default(),
        ));
    } else {
        commands
            .entity(face)
            .insert(surfaces::elevation_control_disabled());
    }

    // Inner hairline filigree frame (sculpted double metallic frame).
    let inner_frame = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(CTA_HAIRLINE_INSET),
                right: px_fixed(CTA_HAIRLINE_INSET),
                top: px_fixed(CTA_HAIRLINE_INSET),
                bottom: px_fixed(CTA_HAIRLINE_INSET),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(6.5)),
                ..default()
            },
            BorderColor::all(metal.with_alpha(if live { 0.48 } else { 0.22 })),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(face).add_child(inner_frame);

    let filigree = metal.with_alpha(if live { 0.86 } else { 0.30 });
    let stud_tint = gem.with_alpha(if live { 0.92 } else { 0.30 });
    for (top, left) in [(true, true), (true, false), (false, true), (false, false)] {
        cta_corner_filigree(commands, face, filigree, stud_tint, top, left);
    }

    // Subtle top & bottom central league crown pins.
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
                BackgroundColor(gem.with_alpha(if live { 0.72 } else { 0.24 })),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(holder).add_child(pin);
        commands.entity(face).add_child(holder);
    }

    // Left heraldic crest medallion adapting to the player's current League.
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
            BackgroundColor(metal.with_alpha(if live { 0.16 } else { 0.06 })),
            BorderColor::all(metal.with_alpha(if live { 0.88 } else { 0.32 })),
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
            BorderColor::all(gem.with_alpha(if live { 0.44 } else { 0.18 })),
            Pickable::IGNORE,
        ))
        .id();
    let crest_emblem = if league != League::Unranked
        && let Some(own) = look.own
        && let Some(art) = crate::rank_art::RankArt::badge(
            league_name(league, Lang::En),
            own.rank.division,
            false,
            own.rank.champion_place.map(u32::from),
        ) {
        commands
            .spawn((
                Node {
                    width: kit.m.px(24.0),
                    height: kit.m.px(24.0),
                    ..default()
                },
                art,
                Pickable::IGNORE,
            ))
            .id()
    } else {
        let icon = if league == League::Unranked {
            glyph::SHIELD
        } else {
            league_glyph(league)
        };
        commands
            .spawn((
                Text::new(icon.to_string()),
                icon_tf(kit.fonts, kit.m.text * 0.94),
                TextColor(if live { gem } else { ink }),
                Pickable::IGNORE,
            ))
            .id()
    };
    commands
        .entity(crest)
        .add_children(&[crest_inner, crest_emblem]);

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
            TextColor(sub_ink),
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
            BackgroundColor(metal.with_alpha(if live { 0.14 } else { 0.04 })),
            BorderColor::all(metal.with_alpha(if live { 0.62 } else { 0.22 })),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(glyph::ARROW_RIGHT.to_string()),
            icon_tf(kit.fonts, kit.m.small * 0.90),
            TextColor(if live { gem } else { ink }),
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
            kit.m.small * 0.88,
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

#[cfg(test)]
mod result_tests {
    use super::*;

    #[test]
    fn search_heading_names_the_format_and_stage_changes_on_time() {
        for lang in [Lang::De, Lang::En] {
            let heading = Phrase::RankedSearchTitle.fill(lang, &["Commander"]);
            assert!(heading.contains("Commander"));
            assert_eq!(search_stage_text(lang, 0), search_stage_text(lang, 14));
            assert_ne!(search_stage_text(lang, 14), search_stage_text(lang, 15));
            assert_ne!(search_stage_text(lang, 44), search_stage_text(lang, 45));
        }
    }

    /// QA 06.12.2026, #12: a Commander game's victory and Elo stood on the
    /// Standard and Highlander desks. The result shows on its own format's
    /// desk and nowhere else.
    #[test]
    fn a_result_shows_only_on_its_own_formats_desk() {
        let rank = api::Rank {
            league: api::League::Unranked,
            division: None,
            champion_place: None,
        };
        let mut state = LobbyState::new();
        state.ranked_net.queue = api::QueueState::Finished {
            key: [2; 16],
            match_id: [4; 16],
            format: api::Format::Commander,
            outcome: api::Outcome::FirstWins,
            seat: 0,
            elo: 1645,
            delta: 7,
            before: rank,
            after: rank,
            deck: api::DeckResult {
                before: rank,
                after: rank,
                elo: 1621,
                delta: 4,
                placement_games: 1,
            },
            opponent_ai: None,
        };
        state.ranked.queue_format = api::Format::Commander;
        assert!(result_shown(&look(&state, None, None)), "its own desk");
        state.ranked.queue_format = api::Format::Standard;
        assert!(
            !result_shown(&look(&state, None, None)),
            "the Standard desk is idle"
        );
    }
}
