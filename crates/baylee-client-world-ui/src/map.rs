//! A north-up atlas and a camera-aligned travelling chart. Both are part of
//! the existing Adventure input surface, including tab order and modality.

mod atlas;
mod fog;
mod ink;
mod labels;
mod markers;
mod regions;
#[cfg(test)]
mod tests;
mod track;
mod tracker;
mod waypoints;
pub(crate) use tracker::Tracker;
pub(crate) use waypoints::waypoint_hint;

use baylee_client_core::Phrase;
use baylee_client_kit::{
    Role, controls, feel::Feel, glyph, px_fixed, surfaces::ModalScrim, tokens,
};
use baylee_world_client_core::WorldUiSet;
use baylee_world_protocol::Snapshot;
use bevy::{prelude::*, ui::UiSystems};

use crate::{
    input::{Action, Panel, button},
    projection::{Goal, district, words},
    shell::{Canvas, frame},
};
pub(crate) use atlas::MapArt;
use track::Chart;

const PATINA: Color = Color::srgb(0.27, 0.87, 0.78);

pub(crate) struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            atlas::prepare.in_set(WorldUiSet).before(crate::shell::draw),
        )
        .add_systems(
            PostUpdate,
            track::follow
                .before(UiSystems::Prepare)
                .before(UiSystems::Content)
                .before(UiSystems::Layout)
                .before(UiSystems::Stack),
        )
        .add_systems(
            PostUpdate,
            labels::place
                .after(UiSystems::Layout)
                .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
        );
    }
}

impl Canvas<'_, '_, '_> {
    pub(crate) fn minimap(&mut self, view: &Snapshot) {
        let m = self.kit.m;
        let mut chart = Chart::travelling(m.factor, view.routes.radius(view.me.zone));
        chart.size = chart.size.min(self.size * Vec2::new(0.30, 0.32));
        let rail = self.node(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                top: m.px(16.),
                right: m.px(20.),
                width: px_fixed(chart.size.x + m.scaled(10.) + 2.),
                max_height: px_fixed((self.size.y - m.scaled(144.)).max(0.)),
                row_gap: m.px(8.),
                flex_direction: FlexDirection::Column,
                ..default()
            },
        );
        let frame = self.glass(
            rail,
            Node {
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(m.px(5.)),
                ..default()
            },
        );
        let label = AccessibleLabel::new(self.tr(Phrase::WorldMap));
        self.cmd.entity(frame).insert((
            Name::new("Adventure · minimap"),
            baylee_client_kit::glass::ground(baylee_client_kit::glass::Density::Clear),
            label,
            button("map", Action::Open(Panel::Map)),
        ));
        self.plot(frame, view, chart);
        let foot = self.node(
            frame,
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: m.px(8.),
                padding: UiRect::top(m.px(5.)),
                ..default()
            },
        );
        self.icon(foot, glyph::COMPASS, m.small, PATINA);
        self.bold(foot, self.tr(district(view.me.zone)), tokens::INK);
        if let Some((low, high)) = view.routes.levels(view.me.zone) {
            self.badge(foot, &regions::range(low, high), tokens::GOLD);
        }
        if let Some(cap) = controls::key_cap(self.cmd, self.kit, Panel::Map.shortcut()) {
            self.cmd.entity(foot).add_child(cap);
        }
        self.report_button(rail);
        self.quest_tracker(rail, view);
    }

    // Keep this outside the map's own hit area. Opening the report must
    // never also open the atlas or select a destination.
    fn report_button(&mut self, rail: Entity) {
        let m = self.kit.m;
        let label = self.tr(Phrase::ShellReportProblem);
        let control = self.node(
            rail,
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(0.),
                left: px_fixed(-m.hit - m.scaled(8.)),
                width: px_fixed(m.hit),
                height: px_fixed(m.hit),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::MAX,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
        let fill = tokens::CONTROL.with_alpha(0.9);
        self.cmd.entity(control).insert((
            Name::new("Adventure · report"),
            button("report", Action::Report),
            Role::Button,
            Pickable::default(),
            AccessibleLabel::new(label),
            controls::FocusTooltip,
            BackgroundColor(fill),
            baylee_client_kit::glass::rim(),
            baylee_client_kit::surfaces::elevation_control(),
            Feel::tinting_to(fill, fill.mix(&tokens::GOLD, 0.22)),
        ));
        self.icon(control, glyph::BUG, m.text, tokens::GOLD);
        controls::attach_tooltip(self.cmd, control, self.kit, label);
    }

    pub(crate) fn map(&mut self, view: &Snapshot) {
        let m = self.kit.m;
        let veil = self
            .cmd
            .spawn((
                ModalScrim,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(tokens::SCRIM),
                Pickable::default(),
                ChildOf(self.root),
            ))
            .id();
        let wide = regions::columns(view) == 4;
        let width = if wide {
            m.scaled(602.).min(self.size.x * 0.47)
        } else {
            m.scaled(474.).min(self.size.x * 0.38)
        };
        let side = (self.size.y * 0.93 - m.pad * 2.)
            .min(self.size.x * (if wide { 0.97 } else { 0.94 }) - width - m.pad * 3.)
            .min(m.scaled(1100.))
            .max(1.);
        let frame = self.glass(
            veil,
            Node {
                padding: UiRect::all(px_fixed(m.pad)),
                column_gap: px_fixed(m.pad),
                ..default()
            },
        );
        self.cmd
            .entity(frame)
            .insert(Name::new("Adventure · atlas"));
        self.engrave(frame);
        self.plot(
            frame,
            view,
            Chart::region(side, view.routes.radius(view.me.zone)),
        );
        let legend = self.node(
            frame,
            Node {
                width: px_fixed(width),
                height: px_fixed(side),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(m.gap),
                ..default()
            },
        );
        let row = self.row(legend, 8.);
        let heading = self.column(row, 0.);
        self.headline(heading, glyph::COMPASS, self.tr(Phrase::WorldMap));
        self.close_icon(row);
        self.movable(frame, row);
        self.rule(legend);
        let body = self.scroller(legend);
        self.regions(body, view);
        self.waypoints(body, view);
        self.objective(body, view);
        self.rule(body);
        self.key(body, view);
    }

    fn objective(&mut self, body: Entity, view: &Snapshot) {
        let Some(quest) = &view.quest else {
            self.bold(body, self.tr(Phrase::WorldComplete), tokens::GAIN);
            return;
        };
        let goal = Goal::for_quest(view, quest);
        let m = self.kit.m;
        let pane = self.node(
            body,
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                row_gap: m.px(7.),
                padding: UiRect::axes(m.px(13.), m.px(11.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(m.px(16.)),
                ..default()
            },
        );
        self.cmd.entity(pane).insert((
            BorderColor::all(PATINA.with_alpha(0.20)),
            BackgroundColor(Color::srgba(0.025, 0.07, 0.09, 0.72)),
        ));
        self.section(pane, self.tr(Phrase::WorldQuest), "");
        self.title(pane, words(&quest.title, self.lang()));
        let step = self.row(pane, 10.);
        self.icon(step, glyph::DIAMOND, m.small, tokens::GOLD);
        let instruction = self.column(step, 0.);
        self.bold(
            instruction,
            &goal.instruction(view, self.lang()),
            tokens::GOLD,
        );
        self.note(pane, words(&quest.description, self.lang()), tokens::INK);
    }

    fn plot(&mut self, parent: Entity, view: &Snapshot, chart: Chart) {
        let size = chart.size;
        let corners = BorderRadius::all(self.kit.m.px(if chart.mini { 12. } else { 18. }));
        let plot = self.node(
            parent,
            Node {
                width: px_fixed(size.x),
                height: px_fixed(size.y),
                flex_shrink: 0.,
                overflow: Overflow::clip(),
                border_radius: corners,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
        self.cmd
            .entity(plot)
            .insert(BackgroundColor(tokens::OPAQUE));
        if !chart.mini {
            self.cmd.entity(plot).insert(labels::Frame);
        }
        if let Some(image) = self
            .map_art
            .and_then(|art| art.plate(view.me.zone, chart.mini))
        {
            let root = chart.terrain(self.cmd, plot);
            self.cmd.entity(root).insert(ImageNode::new(image));
            if let Some(mask) = self.map_art.and_then(|art| art.veil(view.me.zone)) {
                self.cmd.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px_fixed(0.),
                        top: px_fixed(0.),
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        border_radius: if chart.mini {
                            BorderRadius::ZERO
                        } else {
                            corners
                        },
                        ..default()
                    },
                    ImageNode::new(mask),
                    Pickable::IGNORE,
                    ChildOf(root),
                ));
            }
            if !chart.mini {
                self.cmd
                    .entity(root)
                    .entry::<Node>()
                    .and_modify(move |mut n| n.border_radius = corners);
            }
        }
        self.pins(plot, view, chart);
        if chart.mini {
            self.cmd.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: corners,
                    ..default()
                },
                frame::rim(),
                Pickable::IGNORE,
                ChildOf(plot),
            ));
        }
    }
}
