//! The one profile preview under the pointer, built from the public row.
use super::{
    Kit, Lang, League, Phrase, Track, api, board::WldSummary, draw, format_name, league_name,
    parts, rank_name, tokens,
};
use crate::hud::{UiFonts, glyph};
use crate::shellkit::{ShellMetrics, px_fixed, surfaces};
use bevy::prelude::*;

#[derive(Component)]
pub(in crate::lobby) struct StandingPreview {
    row: api::Row,
    position: usize,
    metrics: ShellMetrics,
    lang: Lang,
}

impl StandingPreview {
    pub(super) fn new(row: &api::Row, position: usize, metrics: ShellMetrics, lang: Lang) -> Self {
        Self {
            row: row.clone(),
            position,
            metrics,
            lang,
        }
    }

    pub(in crate::lobby) fn draw(
        &self,
        commands: &mut Commands,
        fonts: &UiFonts,
        fallback: Vec2,
        canvas: Vec2,
    ) -> Entity {
        let kit = Kit {
            fonts,
            m: self.metrics,
            language: self.lang,
        };
        let accent = parts::medal(self.position).unwrap_or(tokens::ACCENT);
        let panel = commands
            .spawn((
                PointerPreview(fallback),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: kit.m.px(352.0),
                    max_width: px((canvas.x - 20.0).max(0.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: kit.m.space(1),
                    padding: UiRect::all(kit.m.space(2)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                    ..default()
                },
                UiTransform::default(),
                BackgroundColor(tokens::PANEL.with_alpha(0.99)),
                BorderColor::all(accent.with_alpha(0.68)),
                surfaces::elevation_popover(),
                GlobalZIndex(tokens::z::TOOLTIP),
                Visibility::Hidden,
                Pickable::IGNORE,
            ))
            .id();
        self.heading(commands, panel, kit, accent);
        preview_stats(commands, panel, kit, &self.row.standing, accent);
        if let Some(badge) = &self.row.ai {
            draw::label(
                commands,
                panel,
                kit,
                &baylee_client_core::aiplayers::hint(badge, self.lang),
                kit.m.small,
                tokens::MUTED,
            );
        }
        draw::label(
            commands,
            panel,
            kit,
            Phrase::RankedStandingOpenProfile.text(self.lang),
            kit.m.small,
            accent,
        );
        panel
    }

    fn heading(&self, commands: &mut Commands, panel: Entity, kit: Kit, accent: Color) {
        let standing = &self.row.standing;
        let rank = standing.rank;
        let head = parts::row(commands, kit, false);
        commands.entity(panel).add_child(head);
        let emblem = commands
            .spawn((
                Node {
                    width: kit.m.px(46.0),
                    height: kit.m.px(46.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        if let Some(art) = crate::rank_art::RankArt::badge(
            league_name(rank.league, Lang::En),
            rank.division,
            standing.track == Track::Deck,
            rank.champion_place.map(u32::from),
        ) {
            commands.entity(emblem).insert(art);
        }
        commands.entity(head).add_child(emblem);
        let words = draw::column(commands, head, kit);
        commands.entity(words).entry::<Node>().and_modify(|mut n| {
            n.flex_grow = 1.0;
            n.row_gap = px(2);
        });
        let handle = self.row.name.as_deref().map_or_else(
            || Phrase::RankedUnnamed.text(self.lang).to_owned(),
            |name| {
                self.row
                    .tag
                    .map_or_else(|| name.to_owned(), |tag| format!("{name}#{tag:04x}"))
            },
        );
        if let Some(badge) = &self.row.ai {
            crate::aibadge::named(commands, words, kit, &handle, kit.m.text, badge, false);
        } else {
            let title = parts::line(commands, kit, &handle, kit.m.text, tokens::INK);
            commands
                .entity(title)
                .insert(crate::hud::tf_bold(kit.fonts, kit.m.text));
            commands.entity(words).add_child(title);
        }
        let track = match standing.track {
            Track::Player => Phrase::RankedPlayers,
            Track::Deck => Phrase::RankedDecks,
        };
        draw::label(
            commands,
            words,
            kit,
            &format!(
                "#{} · {} · {}",
                self.position,
                format_name(standing.format, self.lang),
                track.text(self.lang),
            ),
            kit.m.small,
            tokens::MUTED,
        );
        let rating = parts::badge(
            commands,
            kit,
            &Phrase::RankedElo.fill(self.lang, &[&standing.elo.to_string()]),
            accent,
        );
        commands.entity(head).add_child(rating);
        draw::label(
            commands,
            panel,
            kit,
            &rank_name(rank, self.lang),
            kit.m.text,
            accent,
        );
    }
}

fn preview_stats(
    commands: &mut Commands,
    panel: Entity,
    kit: Kit,
    standing: &api::Standing,
    accent: Color,
) {
    let lang = kit.lang();
    if standing.rank.league == League::Unranked {
        draw::label(
            commands,
            panel,
            kit,
            &Phrase::RankedPlacements.fill(lang, &[&standing.placement_games.to_string()]),
            kit.m.small,
            tokens::INK,
        );
        score_bar(
            commands,
            panel,
            kit,
            &[(f32::from(standing.placement_games) / 10.0, accent)],
        );
    }
    let season = WldSummary::from_standing(standing);
    let stats = parts::row(commands, kit, false);
    commands
        .entity(stats)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.align_items = AlignItems::Stretch;
        });
    commands.entity(panel).add_child(stats);
    for (icon, value, phrase) in [
        (
            glyph::TROPHY,
            season.pct_label(lang),
            Phrase::RankedStatWinRate,
        ),
        (
            glyph::PLAY,
            season.games.to_string(),
            Phrase::RankedStatSeason,
        ),
        (
            glyph::HISTORY,
            standing.career.games.to_string(),
            Phrase::RankedStatCareer,
        ),
    ] {
        parts::stat(commands, stats, kit, icon, &value, phrase.text(lang));
    }
    if season.games > 0 {
        score_bar(
            commands,
            panel,
            kit,
            &[
                (season.win_frac, tokens::GAIN),
                (season.draw_frac, tokens::MUTED),
                (season.loss_frac, tokens::DANGER),
            ],
        );
        draw::label(
            commands,
            panel,
            kit,
            &format!(
                "{} · {}",
                Phrase::ProfileSeason.text(lang),
                season.wld_text(lang)
            ),
            kit.m.small,
            tokens::MUTED,
        );
    }
    if standing.career.games > season.games {
        let career = WldSummary::from_counts(
            standing.career.wins,
            standing.career.losses,
            standing.career.draws,
        );
        draw::label(
            commands,
            panel,
            kit,
            &format!(
                "{} · {} · {}",
                Phrase::ProfileCareer.text(lang),
                career.wld_text(lang),
                career.pct_label(lang)
            ),
            kit.m.small,
            tokens::MUTED,
        );
    }
}

fn score_bar(commands: &mut Commands, panel: Entity, kit: Kit, parts: &[(f32, Color)]) {
    let bar = commands
        .spawn((
            Node {
                height: kit.m.px(5.0),
                border_radius: BorderRadius::all(px_fixed(3.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::CONTROL),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            for &(fraction, ink) in parts {
                row.spawn((
                    Node {
                        width: percent(100.0 * fraction.clamp(0.0, 1.0)),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(ink),
                    Pickable::IGNORE,
                ));
            }
        })
        .id();
    commands.entity(panel).add_child(bar);
}

#[derive(Component)]
pub(super) struct PointerPreview(Vec2);

/// Place the measured card next to the current mouse position. Moving the
/// pointer across the same row changes only the transform.
pub(super) fn place(
    touch: Option<Res<crate::ui_button::TouchHelp>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui: Option<Res<UiScale>>,
    mut panel: Query<(
        Entity,
        &PointerPreview,
        &ComputedNode,
        &mut Visibility,
        &mut UiTransform,
    )>,
    children: Query<&Children>,
    mut transforms: Query<&mut UiGlobalTransform>,
) {
    let Ok((entity, fallback, measured, mut visibility, mut local)) = panel.single_mut() else {
        return;
    };
    let inv = measured.inverse_scale_factor();
    let size = measured.size() * inv;
    if !size.cmpgt(Vec2::ZERO).all() {
        return;
    }
    let window = windows.single().ok();
    let canvas = window.map_or(Vec2::new(1280.0, 800.0), |w| {
        crate::hud::scale::space(w, ui.as_deref())
    });
    let pointer = window
        .filter(|_| !touch.is_some_and(|t| t.active()))
        .and_then(Window::cursor_position)
        .map_or(fallback.0, |p| {
            p / ui.as_deref().map_or(1.0, |scale| scale.0)
        });
    let at = pointer_anchor(pointer, size, canvas);
    let local_at = Val2::px(at.x, at.y);
    if local.translation != local_at {
        local.translation = local_at;
    }
    if let Ok(central) = transforms.get(entity) {
        let delta = (at - (central.translation * inv - size / 2.0)) / inv;
        if delta.length_squared() > 0.01 {
            for target in std::iter::once(entity).chain(children.iter_descendants(entity)) {
                if let Ok(mut transform) = transforms.get_mut(target) {
                    let moved = bevy::math::Affine2 {
                        matrix2: transform.matrix2,
                        translation: transform.translation + delta,
                    };
                    *transform = UiGlobalTransform::from(moved);
                }
            }
        }
    }
    visibility.set_if_neq(Visibility::Visible);
}

fn pointer_anchor(pointer: Vec2, detail: Vec2, canvas: Vec2) -> Vec2 {
    let gap = Vec2::new(16.0, 18.0);
    let inset = Vec2::splat(10.0);
    let near = pointer + gap;
    let away = pointer - gap - detail;
    let at = Vec2::new(
        if near.x + detail.x <= canvas.x - inset.x {
            near.x
        } else {
            away.x
        },
        if near.y + detail.y <= canvas.y - inset.y {
            near.y
        } else {
            away.y
        },
    );
    at.clamp(inset, (canvas - detail - inset).max(inset))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_follows_the_pointer_and_flips_at_the_window_edges() {
        let canvas = Vec2::new(1280.0, 800.0);
        let detail = Vec2::new(352.0, 250.0);
        assert_eq!(
            pointer_anchor(Vec2::new(250.0, 300.0), detail, canvas),
            Vec2::new(266.0, 318.0)
        );
        let pointer = Vec2::new(1255.0, 785.0);
        let at = pointer_anchor(pointer, detail, canvas);
        assert_eq!(at + detail, pointer - Vec2::new(16.0, 18.0));
    }
}
