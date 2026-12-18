//! Public waypoints and the private return route share a destination tray.
//! Neighbouring road cards always mean walking, even after discovery.

use baylee_client_core::Phrase;
use baylee_client_kit::{controls, feel::Feel, fonts::tf_bold, glyph, px_fixed, tokens};
use baylee_world_client_core::AtlasTrip;
use baylee_world_protocol::{Snapshot, Zone};
use bevy::prelude::*;

use super::{PATINA, regions};
use crate::{
    input::{Action, choice},
    projection::{district, travel, zone_name},
    shell::Canvas,
};

pub(crate) fn waypoint_hint(view: &Snapshot) -> Phrase {
    if view.me.zone.is_town() {
        Phrase::WorldWaypointTown
    } else if view.can_reach_portal(view.waypoint()) {
        Phrase::WorldWaypointHere
    } else {
        Phrase::WorldWaypointNear
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn road_key(&mut self, parent: Entity) {
        for (glyph, name, color) in [
            (glyph::AWAY, Phrase::WorldWaypointWalk, tokens::INK),
            (glyph::ENERGY, Phrase::WorldWaypointSeen, PATINA),
            (glyph::LOCK, Phrase::WorldWaypointUnknown, tokens::MUTED),
        ] {
            let line = self.row(parent, 7.);
            self.icon(line, glyph, self.kit.m.small, color);
            let text = self.column(line, 0.);
            self.note(text, self.tr(name), color);
        }
    }

    pub(super) fn waypoints(&mut self, body: Entity, view: &Snapshot) {
        let m = self.kit.m;
        let available = Zone::ALL.into_iter().filter(|&z| view.routes.contains(z));
        let total = available.clone().count();
        let visited = available.filter(|&zone| view.me.has_waypoint(zone));
        let count = visited.clone().count();
        let mut destinations = visited.filter(|&zone| zone != view.me.zone).peekable();
        let any = destinations.peek().is_some() || view.me.portal.is_some();
        let guidance = self.tr(if any {
            waypoint_hint(view)
        } else {
            Phrase::WorldWaypointUnlock
        });
        let heading = self.row(body, 8.);
        self.icon(heading, glyph::ENERGY, m.small, PATINA);
        self.bold(heading, self.tr(Phrase::WorldWaypointRide), PATINA);
        let status = self.column(heading, 0.);
        self.note(status, guidance, tokens::INK);
        self.badge(heading, &format!("{count} / {total}"), tokens::MUTED);
        if !any {
            return;
        }
        let columns = regions::columns(view).max(2);
        let tray = self.node(
            body,
            Node {
                display: Display::Grid,
                flex_shrink: 0.,
                grid_template_columns: vec![GridTrack::flex(1.); columns],
                column_gap: m.px(5.),
                row_gap: m.px(5.),
                ..default()
            },
        );
        if let Some(place) = view.me.portal {
            let label = self.tr(Phrase::WorldReturnPortal);
            let hint = format!("{label} · {}", self.tr(zone_name(place.origin)));
            self.destination(tray, label, &hint, AtlasTrip::Return(place));
        }
        for zone in destinations {
            let label = self.tr(district(zone));
            let hint = format!("{} · {guidance}", travel(zone, self.lang()));
            self.destination(tray, label, &hint, AtlasTrip::Waypoint(view.me.zone, zone));
        }
    }

    fn destination(&mut self, tray: Entity, label: &str, hint: &str, trip: AtlasTrip) {
        let (id, index, hue, base) = match trip {
            AtlasTrip::Return(_) => (
                "atlas-trip",
                0,
                tokens::GOLD,
                Color::srgba(0.26, 0.16, 0.06, 0.81),
            ),
            AtlasTrip::Waypoint(_, to) => (
                "atlas-waypoint",
                to as u8,
                PATINA,
                Color::srgba(0.03, 0.17, 0.19, 0.81),
            ),
            AtlasTrip::Exit(..) => return,
        };
        let m = self.kit.m;
        let tile = self.node(
            tray,
            Node {
                min_width: px_fixed(0.),
                min_height: px_fixed(m.hit),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(m.px(11.)),
                padding: UiRect::axes(m.px(3.), m.px(4.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
        self.cmd.entity(tile).insert((
            BackgroundColor(base),
            BorderColor::all(hue.with_alpha(0.51)),
            Feel::tinting_to(base, hue.with_alpha(0.24)),
            choice(id, index, false, Action::AtlasTrip(trip)),
            AccessibleLabel::new(hint.to_owned()),
            controls::FocusTooltip,
            Pickable::default(),
        ));
        controls::attach_tooltip(self.cmd, tile, self.kit, hint);
        self.cmd.spawn((
            Text::new(label),
            tf_bold(
                self.kit.fonts,
                m.scaled(if label.chars().count() > 12 { 13. } else { 15. }),
            ),
            TextColor(hue),
            TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
            Pickable::IGNORE,
            ChildOf(tile),
        ));
    }
}
