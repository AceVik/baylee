//! Display and filter one public Central ladder with compact header toggles,
//! a single-row League + Division bar, computed WLD ratios, hover player
//! profile previews, rich AI info and shader-driven podium/hover animations.
use super::draw::{btn, column, label};
use super::{
    Action, Kit, LEAGUES, Lang, League, ORDER, Phrase, Press, Track, Ui, api, controls, divisions,
    league_name, numeral, orders, parts, rank_name, tokens, win_rate,
};
use crate::ambience::{ClickPulse, Feel, FeelBorder, FeelShadow};
use crate::hud::{glyph, icon_tf, tf_bold};
use crate::lobby::hint::HoverHint;
use crate::shellkit::{Role, focus::Stop, px_fixed, sheen::Sheen};
use baylee_client_core::aiplayers;
use bevy::prelude::*;

/// Several highlighted deck versions can belong to the same player.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(crate) struct SelfBoardRow(pub(super) Option<[u8; 32]>);

/// Computed Win/Loss/Draw statistics for a leaderboard standing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WldSummary {
    pub(crate) games: u32,
    pub(crate) wins: u32,
    pub(crate) losses: u32,
    pub(crate) draws: u32,
    pub(crate) win_pct: Option<u32>,
    pub(crate) win_frac: f32,
    pub(crate) draw_frac: f32,
    pub(crate) loss_frac: f32,
}

impl WldSummary {
    #[must_use]
    pub(crate) fn from_counts(wins: u32, losses: u32, draws: u32) -> Self {
        let games = wins.saturating_add(losses).saturating_add(draws);
        let win_pct = win_rate(wins, games);
        let (win_frac, draw_frac, loss_frac) = if games > 0 {
            let total = games as f32;
            (
                wins as f32 / total,
                draws as f32 / total,
                losses as f32 / total,
            )
        } else {
            (0.0, 0.0, 0.0)
        };
        Self {
            games,
            wins,
            losses,
            draws,
            win_pct,
            win_frac,
            draw_frac,
            loss_frac,
        }
    }

    #[must_use]
    pub(crate) fn from_standing(standing: &api::Standing) -> Self {
        Self::from_counts(standing.wins, standing.losses, standing.draws)
    }

    #[must_use]
    pub(crate) fn pct_label(&self, lang: Lang) -> String {
        self.win_pct.map_or_else(
            || "—".to_owned(),
            |rate| Phrase::UpdatePercent.fill(lang, &[&rate.to_string()]),
        )
    }

    #[must_use]
    pub(crate) fn wld_text(&self, lang: Lang) -> String {
        Phrase::RankedRecord.fill(
            lang,
            &[
                &self.wins.to_string(),
                &self.losses.to_string(),
                &self.draws.to_string(),
            ],
        )
    }

    #[must_use]
    pub(crate) fn rate_color(&self) -> Color {
        match self.win_pct {
            Some(pct) if pct >= 55 => tokens::GAIN,
            Some(pct) if pct < 45 => tokens::DANGER,
            Some(_) => tokens::READY,
            None => tokens::MUTED,
        }
    }
}

/// Builds a rich multi-line hover player profile preview for a leaderboard row.
#[must_use]
pub(crate) fn hover_profile_preview(row: &api::Row, lang: Lang) -> String {
    let standing = &row.standing;
    let handle = row
        .name
        .as_ref()
        .zip(row.tag)
        .map(|(name, tag)| format!("{name}#{tag:04x}"));
    let name = handle
        .as_deref()
        .or(row.name.as_deref())
        .unwrap_or_else(|| Phrase::RankedUnnamed.text(lang));

    let name = row
        .ai
        .as_ref()
        .map_or(name, |_| aiplayers::display_name(name));
    let rank = rank_name(standing.rank, lang);
    let elo = Phrase::RankedElo.fill(lang, &[&standing.elo.to_string()]);
    let mut lines = vec![format!("{name}  ·  {rank} ({elo})")];

    if standing.rank.league == League::Unranked {
        lines.push(Phrase::RankedPlacements.fill(lang, &[&standing.placement_games.to_string()]));
    } else {
        let season = WldSummary::from_standing(standing);
        let season_label = Phrase::ProfileSeason.text(lang);
        lines.push(format!(
            "{season_label}: {} ({})",
            season.wld_text(lang),
            season.pct_label(lang)
        ));
    }

    let career = WldSummary::from_counts(
        standing.career.wins,
        standing.career.losses,
        standing.career.draws,
    );
    if career.games > 0 {
        let career_label = Phrase::ProfileCareer.text(lang);
        lines.push(format!(
            "{career_label}: {} ({})",
            career.wld_text(lang),
            career.pct_label(lang)
        ));
    }

    if let Some(badge) = &row.ai {
        lines.push(aiplayers::hint(badge, lang));
    }

    lines.push(Phrase::RankedStandingOpenProfile.text(lang).to_owned());
    lines.join("\n")
}

/// Fitting fallback icon glyph for a league when badge art is unavailable.
pub(super) fn league_glyph(league: League) -> char {
    match league {
        League::Unranked => glyph::QUESTION_CIRCLE,
        League::Paper | League::Wood => glyph::LIBRARY,
        League::Iron | League::Bronze | League::Silver => glyph::SHIELD,
        League::Gold | League::Platinum => glyph::MEDAL,
        League::Diamond => glyph::DIAMOND,
        League::Master | League::Grandmaster => glyph::TROPHY,
        League::Champion => glyph::CROWN,
    }
}

/// Accent tint for each league's direct icon button and division pill strip.
pub(super) fn league_tint(league: League) -> Color {
    match league {
        League::Unranked => tokens::MUTED,
        League::Paper => Color::srgb(0.84, 0.80, 0.72),
        League::Wood => Color::srgb(0.68, 0.48, 0.30),
        League::Iron => Color::srgb(0.62, 0.66, 0.72),
        League::Bronze => Color::srgb(0.80, 0.52, 0.32),
        League::Silver => Color::srgb(0.78, 0.84, 0.90),
        League::Gold => tokens::GOLD,
        League::Platinum => Color::srgb(0.45, 0.86, 0.88),
        League::Diamond => Color::srgb(0.46, 0.74, 1.00),
        League::Master => Color::srgb(0.76, 0.48, 0.98),
        League::Grandmaster => Color::srgb(0.96, 0.38, 0.44),
        League::Champion => Color::srgb(1.00, 0.82, 0.32),
    }
}

/// Track (`Spieler / Decks`) and player-group (`Alle / Menschen / KIs`) toggles,
/// rendered directly inside the top header row between `Rangliste` and Refresh.
pub(super) fn header_filters(commands: &mut Commands, parent: Entity, kit: Kit, ui: &Ui) {
    let lang = kit.lang();
    let tracks = [
        (Track::Player, Phrase::RankedPlayers.text(lang)),
        (Track::Deck, Phrase::RankedDecks.text(lang)),
    ];
    let track_labels: Vec<&str> = tracks.iter().map(|(_, label)| *label).collect();
    let selected_track = usize::from(ui.track == Track::Deck);
    let track_control =
        controls::segmented_compact(commands, kit, &track_labels, selected_track, |i| {
            (
                Press::Ranked(Action::Track(tracks[i].0)),
                Stop::item(ORDER.name, "track", u8::try_from(i).unwrap_or(u8::MAX)),
            )
        });
    commands.entity(parent).add_child(track_control);
    players(commands, parent, kit, ui);
}

/// Single horizontal League + Division bar:
/// - Left-aligned: the 11 League emblem buttons (`Paper..=Champion`)
/// - Right-aligned on the same row: Division pills (`IV`, `III`, `II`, `I`) +
///   an icon-only `"Alle Divisionen"` (`glyph::VIEW_GRID`) button with tooltip.
#[allow(clippy::too_many_lines)]
pub(super) fn filters(commands: &mut Commands, p: Entity, kit: Kit, ui: &Ui) {
    let lang = kit.lang();
    let bar = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                min_height: kit.m.px(36.0),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(5.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(p).add_child(bar);

    // Left-aligned 11 League emblem buttons (Paper..=Champion).
    let league_strip = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexStart,
                column_gap: kit.m.px(4.0),
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(bar).add_child(league_strip);

    for (i, league) in LEAGUES.into_iter().enumerate() {
        let active = league == ui.league;
        let tint = league_tint(league);
        let name = league_name(league, lang);
        let rest_bg = if active {
            tint.with_alpha(0.24)
        } else {
            tokens::CONTROL.with_alpha(0.60)
        };
        let rest_rim = if active {
            tint.with_alpha(0.95)
        } else {
            tokens::BORDER.with_alpha(0.75)
        };
        let button = commands
            .spawn((
                Role::Button,
                Node {
                    width: kit.m.px(34.0),
                    min_width: kit.m.px(34.0),
                    height: kit.m.px(34.0),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px_fixed(if active { 1.5 } else { 1.0 })),
                    border_radius: BorderRadius::all(px_fixed(7.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(rest_bg),
                BorderColor::all(rest_rim),
                Feel::tinting_to(rest_bg, tint.with_alpha(0.32)),
                FeelBorder {
                    rest: rest_rim,
                    hot: tint,
                    press: tint.with_alpha(0.70),
                },
                FeelShadow,
                Sheen,
                HoverHint(name.to_owned()),
                Press::Ranked(Action::League(league)),
                crate::shellkit::focus::Current(active),
            ))
            .id();
        orders::item(commands, button, &ORDER, "league-choice", i);

        // Real league emblem icon (with fallback glyph in headless/no-art builds).
        let emblem = commands
            .spawn((
                Node {
                    width: kit.m.px(23.0),
                    height: kit.m.px(23.0),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        if let Some(art) = crate::rank_art::RankArt::badge(
            league_name(league, Lang::En),
            None,
            ui.track == Track::Deck,
            (league == League::Champion).then_some(1),
        ) {
            commands.entity(emblem).insert(art);
        } else {
            commands.entity(emblem).with_child((
                Text::new(league_glyph(league).to_string()),
                icon_tf(kit.fonts, kit.m.small * 0.95),
                TextColor(tint),
                Pickable::IGNORE,
            ));
        }
        commands.entity(button).add_child(emblem);

        // Crisp luminous bottom accent pip on the selected league.
        if active {
            let pip = commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: px_fixed(1.5),
                        width: kit.m.px(14.0),
                        height: px_fixed(2.0),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(tint),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(button).add_child(pip);
        }

        commands.entity(league_strip).add_child(button);
    }

    // Right-aligned on the same horizontal row: Division pills (IV..=I) + icon-only All Divisions.
    let count = divisions(ui.league);
    if count > 0 {
        let tint = league_tint(ui.league);
        let div_capsule = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px_fixed(3.0),
                    padding: UiRect::all(px_fixed(2.5)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(8.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(tokens::CONTROL.with_alpha(0.50)),
                BorderColor::all(tint.with_alpha(0.32)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(bar).add_child(div_capsule);

        for (i, div) in (1..=count).rev().enumerate() {
            let active = ui.division == Some(div);
            let pill = division_pill(
                commands,
                kit,
                tint,
                active,
                Action::Division(Some(div)),
                format!("{} {}", league_name(ui.league, lang), numeral(div)),
                i + 1,
                false,
            );
            let txt = commands
                .spawn((
                    Text::new(numeral(div)),
                    tf_bold(kit.fonts, kit.m.small * 0.92),
                    TextColor(if active { tokens::INK } else { tokens::MUTED }),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(pill).add_child(txt);
            commands.entity(div_capsule).add_child(pill);
        }

        // Hairline separator between individual divisions and the icon-only "All Divisions" button.
        let sep = commands
            .spawn((
                Node {
                    width: px_fixed(1.0),
                    height: kit.m.px(16.0),
                    margin: UiRect::horizontal(px_fixed(1.5)),
                    ..default()
                },
                BackgroundColor(tokens::BORDER.with_alpha(0.55)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(div_capsule).add_child(sep);

        let all_active = ui.division.is_none();
        let all_btn = division_pill(
            commands,
            kit,
            tint,
            all_active,
            Action::Division(None),
            Phrase::RankedAllDivisions.text(lang).to_owned(),
            0,
            true,
        );
        let all_icon = commands
            .spawn((
                Text::new(glyph::VIEW_GRID.to_string()),
                icon_tf(kit.fonts, kit.m.small * 0.90),
                TextColor(if all_active { tint } else { tokens::MUTED }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(all_btn).add_child(all_icon);
        commands.entity(div_capsule).add_child(all_btn);
    }
}

#[allow(clippy::too_many_arguments)]
fn division_pill(
    commands: &mut Commands,
    kit: Kit,
    tint: Color,
    active: bool,
    action: Action,
    hint: String,
    order_idx: usize,
    square: bool,
) -> Entity {
    let rest_bg = if active {
        tint.with_alpha(0.24)
    } else {
        Color::NONE
    };
    let rest_rim = if active {
        tint.with_alpha(0.82)
    } else {
        Color::NONE
    };
    let button = commands
        .spawn((
            Role::Button,
            Node {
                width: if square { kit.m.px(28.0) } else { Val::Auto },
                min_width: kit.m.px(28.0),
                height: kit.m.px(28.0),
                padding: if square {
                    UiRect::ZERO
                } else {
                    UiRect::horizontal(kit.m.px(6.0))
                },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(6.0)),
                ..default()
            },
            BackgroundColor(rest_bg),
            BorderColor::all(rest_rim),
            Feel::tinting_to(rest_bg, tint.with_alpha(if active { 0.32 } else { 0.16 })),
            FeelBorder {
                rest: rest_rim,
                hot: tint.with_alpha(0.85),
                press: tint.with_alpha(0.55),
            },
            ClickPulse::secondary(&crate::shellkit::look::TAVERN),
            HoverHint(hint),
            Press::Ranked(action),
            crate::shellkit::focus::Current(active),
        ))
        .id();
    orders::item(commands, button, &ORDER, "division", order_idx);
    button
}

/// Whom the ladder lists: everyone, people only or AI players only.
fn players(commands: &mut Commands, p: Entity, kit: Kit, ui: &Ui) {
    let lang = kit.lang();
    let items: Vec<&str> = aiplayers::BOARD_PLAYERS
        .iter()
        .map(|players| aiplayers::board_players_name(*players).text(lang))
        .collect();
    let control = controls::segmented_compact(
        commands,
        kit,
        &items,
        aiplayers::board_players_index(ui.players),
        |i| {
            (
                Press::Ranked(Action::Players(aiplayers::BOARD_PLAYERS[i])),
                Stop::item(ORDER.name, "players", u8::try_from(i).unwrap_or(u8::MAX)),
            )
        },
    );
    commands.entity(p).add_child(control);
}

#[allow(clippy::too_many_lines)]
pub(in crate::lobby) fn board_row(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    row: &api::Row,
    placement: (usize, Option<usize>),
    i: usize,
    is_self: bool,
) {
    let lang = kit.lang();
    let standing = &row.standing;
    let (ordinal, total) = placement;
    let position = standing.rank.champion_place.map_or(ordinal, usize::from);
    let medal = parts::medal(position);
    let base_bg = if is_self {
        tokens::GOLD.with_alpha(0.15)
    } else if let Some(medal_color) = medal {
        medal_color.with_alpha(0.08)
    } else if i.is_multiple_of(2) {
        tokens::CONTROL.with_alpha(0.85)
    } else {
        tokens::PANEL.with_alpha(0.75)
    };
    let hover_bg = if is_self {
        tokens::GOLD.with_alpha(0.25)
    } else {
        medal.map_or_else(|| tokens::SELECTED.with_alpha(0.55), |c| c.with_alpha(0.18))
    };
    let rest_border = if is_self {
        tokens::GOLD.with_alpha(0.75)
    } else {
        medal.map_or_else(|| tokens::BORDER.with_alpha(0.45), |c| c.with_alpha(0.55))
    };
    let hot_border = if is_self {
        Color::srgb(1.0, 0.88, 0.48)
    } else {
        medal.unwrap_or(tokens::ACCENT).with_alpha(0.85)
    };

    let band = commands
        .spawn((
            Node {
                width: percent(100),
                min_height: kit.m.px(56.0),
                flex_shrink: 0.0,
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(5.5)),
                column_gap: kit.m.px(10.0),
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                border: UiRect {
                    left: px_fixed(if is_self { 4.5 } else { 3.0 }),
                    top: px_fixed(1.0),
                    right: px_fixed(1.0),
                    bottom: px_fixed(1.0),
                },
                border_radius: BorderRadius::all(px_fixed(8.0)),
                ..default()
            },
            BackgroundColor(base_bg),
            BorderColor::all(rest_border),
            Feel::tinting_to(base_bg, hover_bg),
            FeelBorder {
                rest: rest_border,
                hot: hot_border,
                press: hot_border.with_alpha(0.60),
            },
            FeelShadow,
            Sheen,
            Name::new(hover_profile_preview(row, lang)),
        ))
        .id();
    crate::social::card::attach(
        commands,
        band,
        crate::lobby::ranked_profile::table::Preview::standing(row, position, total, lang),
    );
    if is_self {
        commands.entity(band).insert((
            SelfBoardRow(standing.deck),
            super::aura::RankedAura::self_row(),
        ));
    } else if let Some(medal_color) = medal {
        commands
            .entity(band)
            .insert(super::aura::RankedAura::podium(medal_color));
    }
    commands.entity(parent).add_child(band);
    rank_marker(commands, band, kit, standing, ordinal);
    identity(commands, band, kit, row, i, is_self);
    record_and_elo(commands, band, kit, standing, medal, is_self);
    if is_self {
        // Glowing left accent bar placed after `identity` so `insert_children(2, &[portrait])`
        // stays aligned with the portrait slot.
        let accent_bar = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.0),
                    top: px_fixed(0.0),
                    bottom: px_fixed(0.0),
                    width: px_fixed(4.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(1.0, 0.85, 0.36)),
                BoxShadow(vec![ShadowStyle {
                    color: tokens::GOLD.with_alpha(0.65),
                    x_offset: px_fixed(2.0),
                    y_offset: px_fixed(0.0),
                    spread_radius: px_fixed(1.0),
                    blur_radius: px_fixed(10.0),
                }]),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(band).add_child(accent_bar);
    }
}

fn rank_marker(
    commands: &mut Commands,
    band: Entity,
    kit: Kit,
    standing: &api::Standing,
    ordinal: usize,
) {
    let rank = standing.rank;
    let position = rank.champion_place.map_or(ordinal, usize::from);
    // The place as every ranking draws it: a medal before the first three.
    let order = parts::place_cell(
        commands,
        kit,
        position,
        kit.m.px(48.0),
        kit.m.small,
        tokens::MUTED,
    );
    commands.entity(band).add_child(order);
    let art = commands
        .spawn((
            Node {
                width: kit.m.px(38.0),
                height: kit.m.px(38.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(mark) = crate::rank_art::RankArt::badge(
        league_name(rank.league, Lang::En),
        rank.division,
        standing.track == Track::Deck,
        rank.champion_place.map(u32::from),
    ) {
        commands.entity(art).insert(mark);
    }
    commands.entity(band).add_child(art);
}

fn spawn_name_and_badge(
    commands: &mut Commands,
    who: Entity,
    kit: Kit,
    row: &api::Row,
    name: &str,
    lang: Lang,
    is_self: bool,
) {
    let name_line = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(7.0),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(who).add_child(name_line);

    if let Some(badge) = &row.ai {
        crate::aibadge::named(commands, name_line, kit, name, kit.m.text, badge, false);
    } else {
        let name_node = commands
            .spawn((
                Text::new(name),
                tf_bold(kit.fonts, kit.m.text),
                TextColor(if is_self {
                    Color::srgb(1.0, 0.94, 0.78)
                } else {
                    tokens::INK
                }),
                TextLayout::no_wrap(),
                crate::buildui::ElideText::new(name),
                Node {
                    flex_shrink: 1.0,
                    min_width: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(name_line).add_child(name_node);
    }

    if is_self {
        let you_pill = commands
            .spawn((
                Node {
                    padding: UiRect::axes(kit.m.px(7.0), px_fixed(1.5)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(tokens::GOLD.with_alpha(0.22)),
                BorderColor::all(tokens::GOLD.with_alpha(0.84)),
                Pickable::IGNORE,
            ))
            .with_child((
                Text::new(Phrase::You.text(lang)),
                tf_bold(kit.fonts, kit.m.small * 0.84),
                TextColor(Color::srgb(1.0, 0.89, 0.48)),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(name_line).add_child(you_pill);
    }
}

fn identity(
    commands: &mut Commands,
    band: Entity,
    kit: Kit,
    row: &api::Row,
    i: usize,
    is_self: bool,
) {
    let lang = kit.lang();
    let standing = &row.standing;
    let rank = standing.rank;
    let who = column(commands, band, kit);
    commands.entity(who).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.0;
        n.flex_basis = px(0);
        n.overflow = Overflow::clip();
        n.row_gap = px(2);
    });
    let handle = row
        .name
        .as_ref()
        .zip(row.tag)
        .map(|(name, tag)| format!("{name}#{tag:04x}"));
    let name = handle
        .as_deref()
        .or(row.name.as_deref())
        .unwrap_or_else(|| Phrase::RankedUnnamed.text(lang));

    spawn_name_and_badge(commands, who, kit, row, name, lang, is_self);

    let profile = if let Some(h) = handle {
        if standing.track == Track::Player {
            let size = kit.m.scale * 34.0;
            let portrait = if let Some(badge) = &row.ai {
                crate::aibadge::disc(commands, kit, badge, size)
            } else {
                crate::shellkit::avatar::disc(commands, kit.fonts, &h, size)
            };
            commands
                .entity(portrait)
                .insert(crate::lobby::ranked_profile::BoardPortrait);
            if let Some(frame) = crate::rank_art::RankArt::frame(
                league_name(rank.league, Lang::En),
                rank.division,
                rank.champion_place.map(u32::from),
            ) {
                let rim = commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            width: percent(100),
                            height: percent(100),
                            ..default()
                        },
                        frame,
                        ZIndex(2),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(portrait).add_child(rim);
            }
            commands.entity(band).insert_children(2, &[portrait]);
        }
        crate::lobby::ranked_profile::OpenProfile(h)
    } else {
        crate::lobby::ranked_profile::OpenProfile::account(row.account)
    };
    commands
        .entity(band)
        .insert((crate::ui_button::UiButton, profile));
    orders::item(commands, band, &ORDER, "rows", i);

    let tier = rank.division.map_or_else(
        || league_name(rank.league, lang).to_owned(),
        |d| format!("{} {}", league_name(rank.league, lang), numeral(d)),
    );
    let mut sub_parts = vec![tier];
    if let Some(d) = standing.deck {
        sub_parts.push(format!("{:02X}{:02X}{:02X}{:02X}", d[0], d[1], d[2], d[3]));
    }
    if let Some(badge) = &row.ai {
        let kind_label = aiplayers::kind_name(badge.kind).text(lang);
        sub_parts.push(format!("AI · {kind_label}"));
    }
    let sub = sub_parts.join(" · ");
    label(commands, who, kit, &sub, kit.m.small, tokens::MUTED);
}

/// Renders the computed WLD record, win-rate percentage, visual 3-segment
/// W/D/L ratio bar, and highlighted Elo badge pill.
#[allow(clippy::too_many_lines)]
fn record_and_elo(
    commands: &mut Commands,
    band: Entity,
    kit: Kit,
    standing: &api::Standing,
    medal: Option<Color>,
    is_self: bool,
) {
    let lang = kit.lang();
    let rank = standing.rank;
    let compact = matches!(
        kit.m.frame,
        crate::shellkit::Frame::Phone | crate::shellkit::Frame::Compact
    );

    if rank.league == League::Unranked {
        let placing = Phrase::RankedPlacements.fill(lang, &[&standing.placement_games.to_string()]);
        label(commands, band, kit, &placing, kit.m.small, tokens::MUTED);
    } else if !compact {
        let wld = WldSummary::from_standing(standing);
        let stats_col = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    row_gap: kit.m.px(3.0),
                    min_width: kit.m.px(116.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let top = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(6.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let counts = parts::line(
            commands,
            kit,
            &wld.wld_text(lang),
            kit.m.small,
            tokens::MUTED,
        );
        let pct = commands
            .spawn((
                Text::new(wld.pct_label(lang)),
                tf_bold(kit.fonts, kit.m.small),
                TextColor(wld.rate_color()),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(top).add_children(&[counts, pct]);
        commands.entity(stats_col).add_child(top);

        // Mini visual Win / Draw / Loss proportional bar
        if wld.games > 0 {
            let bar = commands
                .spawn((
                    Node {
                        width: kit.m.px(108.0),
                        height: kit.m.px(4.0),
                        flex_direction: FlexDirection::Row,
                        border_radius: BorderRadius::all(px_fixed(2.0)),
                        overflow: Overflow::clip(),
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
                    commands.entity(bar).add_child(seg);
                }
            }
            commands.entity(stats_col).add_child(bar);
        }
        commands.entity(band).add_child(stats_col);
    }

    // Highlighted Elo pill
    let elo_color = if is_self {
        tokens::GOLD
    } else {
        medal.unwrap_or(tokens::ACCENT)
    };
    let elo_pill = commands
        .spawn((
            Node {
                min_width: kit.m.px(74.0),
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(4.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(elo_color.with_alpha(0.14)),
            BorderColor::all(elo_color.with_alpha(0.42)),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(Phrase::RankedElo.fill(lang, &[&standing.elo.to_string()])),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(elo_color),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(band).add_child(elo_pill);
}

pub(super) fn seasons(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    seasons: &[api::Season],
    busy: bool,
    failed: bool,
) {
    let lang = kit.lang();
    btn(
        commands,
        parent,
        kit,
        Phrase::RankedCurrentSeason.text(lang),
        Action::Season(None),
        (&ORDER, "season-choice", 0),
        true,
    );
    if failed || busy && seasons.is_empty() {
        label(
            commands,
            parent,
            kit,
            if failed {
                Phrase::RankedBoardFailed
            } else {
                Phrase::ChallengeLoading
            }
            .text(lang),
            kit.m.small,
            tokens::MUTED,
        );
    }
    for (i, s) in seasons.iter().enumerate() {
        let start = time::OffsetDateTime::from_unix_timestamp(s.starts)
            .ok()
            .map(|d| d.date().to_string());
        let date = start.map_or_else(|| s.name.clone(), |day| format!("{} · {day}", s.name));
        btn(
            commands,
            parent,
            kit,
            &date,
            Action::Season(Some(s.id)),
            (&ORDER, "season-choice", i + 1),
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wld_summary_computes_fractions_and_percentage_accurately() {
        let wld = WldSummary::from_counts(12, 6, 2);
        assert_eq!(wld.games, 20);
        assert_eq!(wld.win_pct, Some(60));
        assert!((wld.win_frac - 0.6).abs() < 0.001);
        assert!((wld.draw_frac - 0.1).abs() < 0.001);
        assert!((wld.loss_frac - 0.3).abs() < 0.001);
        assert_eq!(wld.pct_label(Lang::En), "60%");
        assert_eq!(wld.pct_label(Lang::De), "60\u{a0}%");

        let empty = WldSummary::from_counts(0, 0, 0);
        assert_eq!(empty.win_pct, None);
        assert_eq!(empty.pct_label(Lang::En), "—");
    }

    #[test]
    fn hover_profile_preview_includes_wld_career_and_ai_info() {
        let row = api::Row {
            account: [1; 16],
            name: Some("Haus-KI".into()),
            tag: Some(0x1234),
            standing: api::Standing {
                format: api::Format::Standard,
                track: Track::Player,
                deck: None,
                elo: 1720,
                games: 10,
                wins: 7,
                losses: 2,
                draws: 1,
                placement_games: 10,
                career: api::Record {
                    games: 30,
                    wins: 18,
                    losses: 10,
                    draws: 2,
                },
                rank: api::Rank {
                    league: League::Gold,
                    division: Some(2),
                    champion_place: None,
                },
            },
            ai: Some(api::ai::AiBadge {
                kind: api::ai::AiKind::House,
                label: "Haus-KI · Expert".into(),
            }),
        };
        let preview = hover_profile_preview(&row, Lang::De);
        assert!(preview.contains("Haus-KI  ·"));
        assert!(!preview.contains("#1234"));
        assert!(preview.contains("70\u{a0}%"));
        assert!(preview.contains("60\u{a0}%"));
        assert!(preview.contains("Haus-KI · Expert"));
        for lang in Lang::ALL {
            let preview = hover_profile_preview(&row, lang);
            assert!(preview.contains(Phrase::ProfileSeason.text(lang)));
            assert!(preview.contains(Phrase::ProfileCareer.text(lang)));
            assert!(preview.ends_with(Phrase::RankedStandingOpenProfile.text(lang)));
        }
    }
}
