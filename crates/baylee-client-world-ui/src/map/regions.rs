//! A north-up overview. The grid fixes the illustration positions, never the
//! exits. Roads, threat levels and route hints come from this realm's graph.

use baylee_client_core::Phrase;
use baylee_client_kit::{controls, feel::Feel, fonts::tf_bold, glyph, px_fixed, tokens};
use baylee_world_client_core::AtlasTrip;
use baylee_world_protocol::{Snapshot, Zone};
use bevy::{
    prelude::*,
    ui::{ColorStop, LinearGradient},
};

use super::PATINA;
use crate::{
    input::{Action, choice},
    projection::{district, travel, zone_name},
    shell::Canvas,
};

/// Even tracks carry the connecting roads. An older two- or three-zone
/// package uses only the first column and no empty district slots.
const TILES: [(Zone, i16, i16); Zone::ALL.len()] = [
    (Zone::Dungeon, 1, 1),
    (Zone::Frost, 5, 1),
    (Zone::Gorge, 7, 1),
    (Zone::Forest, 1, 3),
    (Zone::Fen, 3, 3),
    (Zone::Ridge, 5, 3),
    (Zone::Bloom, 7, 3),
    (Zone::Town, 1, 5),
    (Zone::Meadow, 3, 5),
    (Zone::Capital, 5, 5),
    (Zone::Summit, 7, 5),
    (Zone::Harbor, 5, 7),
];

pub(super) fn columns(view: &Snapshot) -> usize {
    if [Zone::Frost, Zone::Gorge, Zone::Bloom, Zone::Summit]
        .iter()
        .any(|&zone| view.routes.contains(zone))
    {
        4
    } else if TILES
        .iter()
        .any(|&(zone, x, _)| x > 1 && view.routes.contains(zone))
    {
        3
    } else {
        1
    }
}

pub(super) fn range(low: u8, high: u8) -> String {
    if low == high {
        low.to_string()
    } else {
        format!("{low}–{high}")
    }
}

/// Ordered steps to a destination, ignoring the order of the gates in
/// each local snapshot. Only the first crossing is actionable from here.
fn path(view: &Snapshot, target: Zone) -> Vec<Zone> {
    let mut at = view.me.zone;
    let mut path = vec![at];
    while let Some(next) = view.routes.next(at, target) {
        if path.contains(&next) {
            break;
        }
        path.push(next);
        at = next;
    }
    path
}

impl Canvas<'_, '_, '_> {
    pub(super) fn regions(&mut self, body: Entity, view: &Snapshot) {
        let m = self.kit.m;
        let count = columns(view);
        let expanded = count > 1;
        if !expanded {
            self.section(body, self.tr(zone_name(view.me.zone)), "");
        }
        let columns = (0..count * 2 - 1)
            .map(|i| {
                if i % 2 == 0 {
                    GridTrack::flex(1.)
                } else {
                    GridTrack::px(m.scaled(10.))
                }
            })
            .collect();
        let grid = self.node(
            body,
            Node {
                display: Display::Grid,
                flex_shrink: 0.,
                grid_template_columns: columns,
                ..default()
            },
        );
        if expanded {
            let header = self.region_note(grid, 3, 1, if count == 4 { 1 } else { 3 });
            self.road_key(header);
            let local = self.region_note(grid, 1, 7, 3);
            self.bold(local, self.tr(zone_name(view.me.zone)), PATINA);
            let line = self.row(local, 7.);
            if let Some((low, high)) = view.routes.levels(view.me.zone) {
                self.icon(line, glyph::SKULL, m.small, tokens::GOLD);
                let levels = Phrase::WorldRpgLevel.fill(self.lang(), &[&range(low, high)]);
                let label = format!("{} · {levels}", self.tr(Phrase::WorldMapEnemy));
                self.badge(line, &label, tokens::INK);
            } else {
                self.icon(line, glyph::SHIELD, m.small, PATINA);
                self.badge(line, self.tr(Phrase::WorldMapSafe), tokens::INK);
            }
        }
        let path = path(view, view.quest_zone.unwrap_or(view.me.zone));
        for (z, col, row) in TILES {
            if !view.routes.contains(z) {
                continue;
            }
            let card = self.node(
                grid,
                Node {
                    grid_column: GridPlacement::start(col),
                    grid_row: GridPlacement::start(row),
                    min_width: px_fixed(0.),
                    min_height: m.px(if expanded { 68. } else { 58. }),
                    border_radius: BorderRadius::all(m.px(13.)),
                    border: UiRect::all(px_fixed(1.)),
                    padding: UiRect::axes(m.px(if count == 4 { 4. } else { 7. }), m.px(5.)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
            );
            self.region_card(card, view, z, expanded, path.contains(&z));
            for (to, x, y) in TILES {
                if !view.routes.links(z, to)
                    || !((y == row && x == col + 2) || (x == col && y == row + 2))
                {
                    continue;
                }
                let traced = path
                    .windows(2)
                    .any(|pair| pair == [z, to] || pair == [to, z]);
                let road = self.node(
                    grid,
                    Node {
                        grid_column: GridPlacement::start(x.midpoint(col)),
                        grid_row: GridPlacement::start(y.midpoint(row)),
                        justify_self: JustifySelf::Center,
                        align_self: AlignSelf::Center,
                        width: if x == col {
                            px_fixed(2.)
                        } else {
                            Val::Percent(100.)
                        },
                        height: if y == row { px_fixed(2.) } else { m.px(10.) },
                        ..default()
                    },
                );
                self.cmd.entity(road).insert(BackgroundColor(if traced {
                    tokens::GOLD
                } else {
                    tokens::MUTED.with_alpha(0.58)
                }));
            }
        }
    }

    fn region_note(&mut self, parent: Entity, col: i16, row: i16, span: u16) -> Entity {
        self.node(
            parent,
            Node {
                grid_column: GridPlacement::start_span(col, span),
                grid_row: GridPlacement::start(row),
                flex_direction: FlexDirection::Column,
                row_gap: self.kit.m.px(4.),
                min_width: px_fixed(0.),
                justify_content: JustifyContent::Center,
                ..default()
            },
        )
    }

    fn region_card(
        &mut self,
        card: Entity,
        view: &Snapshot,
        zone: Zone,
        expanded: bool,
        traced: bool,
    ) {
        let m = self.kit.m;
        let ink = if zone == view.me.zone {
            PATINA
        } else if traced {
            tokens::GOLD
        } else {
            tokens::INK
        };
        let exit = view.exits.iter().position(|gate| gate.to == zone);
        let strength = if traced || exit.is_some() { 0.9 } else { 0.23 };
        self.cmd.entity(card).insert((
            BorderColor::all(ink.with_alpha(strength)),
            BackgroundColor(tokens::OPAQUE),
        ));
        let layer = Node {
            position_type: PositionType::Absolute,
            left: px_fixed(0.),
            top: px_fixed(0.),
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            border_radius: BorderRadius::all(m.px(12.)),
            ..default()
        };
        if let Some(art) = self.map_art {
            let backdrop = self.node(card, layer.clone());
            self.cmd
                .entity(backdrop)
                .insert(art.postcard(zone, expanded));
        }
        let shade = self.node(card, layer);
        let dark = Color::srgb(0.016, 0.04, 0.06);
        self.cmd
            .entity(shade)
            .insert(BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::percent(dark.with_alpha(0.31), 0.),
                ColorStop::percent(dark.with_alpha(0.04), 33.),
                ColorStop::percent(dark.with_alpha(0.82), 74.),
                ColorStop::percent(dark.with_alpha(0.96), 100.),
            ])));
        let row = self.row(card, 1.);
        self.danger_badge(row, view, zone, dark);
        if zone != view.me.zone {
            self.discovery_badge(row, view.me.has_waypoint(zone), dark);
        }
        self.spacer(row);
        self.regional_marks(row, view, zone);
        if zone != view.me.zone {
            self.route_hint(card, view, zone, exit);
        }
        if exit.is_some() {
            self.travel_arrow(row, dark, traced);
        }
        let label = self.tr(district(zone));
        let size = match columns(view) {
            4 if label.chars().count() > 12 => 13.,
            4 => 15.,
            _ => 17.,
        };
        self.cmd.spawn((
            Text::new(label),
            tf_bold(self.kit.fonts, m.scaled(size)),
            TextColor(ink),
            TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
            Pickable::IGNORE,
            ChildOf(card),
        ));
    }

    fn route_hint(&mut self, card: Entity, view: &Snapshot, zone: Zone, exit: Option<usize>) {
        let status = self.tr(if view.me.has_waypoint(zone) {
            Phrase::WorldWaypointSeen
        } else {
            Phrase::WorldWaypointUnknown
        });
        let walking = self.tr(Phrase::WorldWaypointWalk);
        let hint = if let Some(index) = exit {
            let trip = AtlasTrip::Exit(view.me.zone, zone);
            self.cmd.entity(card).insert((
                choice(
                    "atlas-trip",
                    index as u8 + u8::from(view.me.portal.is_some()),
                    false,
                    Action::AtlasTrip(trip),
                ),
                controls::FocusTooltip,
            ));
            format!("{walking} · {} · {status}", travel(zone, self.lang()))
        } else {
            // Only neighbours can be reached by walking directly.
            let route = path(view, zone)
                .into_iter()
                .map(|step| self.tr(district(step)))
                .collect::<Vec<_>>()
                .join(" › ");
            format!("{status} · {walking} · {route}")
        };
        controls::attach_tooltip(self.cmd, card, self.kit, &hint);
        self.cmd
            .entity(card)
            .insert((Pickable::default(), AccessibleLabel::new(hint)));
    }

    fn discovery_badge(&mut self, row: Entity, seen: bool, dark: Color) {
        let m = self.kit.m;
        let mark = self.node(
            row,
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                width: m.px(18.),
                height: m.px(18.),
                border_radius: BorderRadius::MAX,
                ..default()
            },
        );
        self.cmd
            .entity(mark)
            .insert(BackgroundColor(dark.with_alpha(0.86)));
        let (icon, tint) = if seen {
            (glyph::ENERGY, PATINA)
        } else {
            (glyph::LOCK, tokens::MUTED)
        };
        self.icon(mark, icon, m.scaled(10.), tint);
    }

    fn danger_badge(&mut self, row: Entity, view: &Snapshot, zone: Zone, dark: Color) {
        let m = self.kit.m;
        let seal = self.node(
            row,
            Node {
                align_items: AlignItems::Center,
                column_gap: m.px(4.),
                padding: UiRect::axes(m.px(5.), m.px(2.)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
        );
        self.cmd
            .entity(seal)
            .insert(BackgroundColor(dark.with_alpha(0.82)));
        if let Some((low, high)) = view.routes.levels(zone) {
            let tone = if low > view.me.level() {
                Color::srgb(1., 0.59, 0.42)
            } else {
                tokens::GOLD
            };
            self.icon(seal, glyph::SKULL, m.scaled(11.), tone);
            self.badge(seal, &range(low, high), tone);
        } else {
            self.icon(seal, glyph::SHIELD, m.scaled(13.), PATINA);
        }
    }

    fn travel_arrow(&mut self, row: Entity, dark: Color, traced: bool) {
        let m = self.kit.m;
        let arrow = self.node(
            row,
            Node {
                width: m.px(24.),
                height: m.px(24.),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
        );
        let base = dark.with_alpha(0.92);
        let accent = if traced { tokens::GOLD } else { PATINA };
        self.cmd.entity(arrow).insert((
            BackgroundColor(base),
            BorderColor::all(accent),
            Feel::tinting_to(base, Color::srgb(0.1, 0.32, 0.3)),
        ));
        self.icon(arrow, glyph::AWAY, m.scaled(13.), accent);
    }
}
