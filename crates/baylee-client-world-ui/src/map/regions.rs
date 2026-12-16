//! The regions as a north-up strip. The active gate names the next region,
//! while a mark on the strip names the final destination.

use baylee_client_core::Phrase;
use baylee_client_kit::{controls, feel::Feel, glyph, px_fixed, tokens};
use baylee_world_client_core::AtlasTrip;
use baylee_world_protocol::{Snapshot, Zone};
use bevy::prelude::*;

use crate::{
    input::{Action, choice},
    projection::{travel, zone_name},
    shell::Canvas,
};

// Gate pairs are reciprocal and each destination appears once. With the
// three-region kit, a sole neighbour is also the route to the far region.
// Legacy realms have two regions and no walking edge beyond the gate.
fn order(view: &Snapshot) -> Vec<Zone> {
    let here = view.me.zone;
    match view.exits.as_slice() {
        [a, b] if a.at.z <= b.at.z => vec![a.to, here, b.to],
        [a, b] => vec![b.to, here, a.to],
        [gate] => {
            let mut rows = vec![here, gate.to];
            if gate.at != gate.edge {
                rows.extend(Zone::ALL.into_iter().filter(|&z| z != here && z != gate.to));
            }
            if gate.at.z < 0 {
                rows.reverse();
            }
            rows
        }
        _ => vec![here],
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn regions(&mut self, body: Entity, view: &Snapshot) {
        self.section(body, self.tr(Phrase::WorldMapRegions), "");
        let m = self.kit.m;
        let strip = self.node(
            body,
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                ..default()
            },
        );
        // The north gate in each region leads to the row above.
        let north_to_south = order(view);
        for (index, &zone) in north_to_south.iter().enumerate() {
            if index != 0 {
                let neighbours = &north_to_south[..index];
                let north = neighbours.contains(&view.me.zone);
                let direction = view.quest_zone.map(|to| neighbours.contains(&to));
                let link = self.node(
                    strip,
                    Node {
                        height: m.px(13.),
                        width: m.px(42.),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                );
                if direction.is_some_and(|target| target != north) {
                    let arrow = if north {
                        glyph::CHEVRON_DOWN
                    } else {
                        glyph::CHEVRON_UP
                    };
                    self.icon(link, arrow, m.scaled(11.), tokens::GOLD);
                } else {
                    let thread = self.node(
                        link,
                        Node {
                            height: Val::Percent(100.),
                            width: px_fixed(1.),
                            ..default()
                        },
                    );
                    self.cmd
                        .entity(thread)
                        .insert(BackgroundColor(tokens::MIST));
                }
            }
            let row = self.node(
                strip,
                Node {
                    min_height: m.px(58.),
                    border_radius: BorderRadius::all(m.px(16.)),
                    padding: UiRect::axes(m.px(10.), m.px(5.)),
                    column_gap: m.px(9.),
                    align_items: AlignItems::Center,
                    border: UiRect::all(px_fixed(1.)),
                    ..default()
                },
            );
            if let Some(image) = self.map_art.and_then(|art| art.landscapes.get(&zone)) {
                let backdrop = self.node(
                    row,
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        top: px_fixed(0.),
                        left: px_fixed(0.),
                        border_radius: BorderRadius::all(m.px(15.)),
                        ..default()
                    },
                );
                self.cmd
                    .entity(backdrop)
                    .insert(ImageNode::new(image.clone()));
            }
            let ink = if zone == view.me.zone {
                super::PATINA
            } else if view.quest_zone == Some(zone) {
                tokens::GOLD
            } else {
                tokens::INK
            };
            self.cmd
                .entity(row)
                .insert(BorderColor::all(ink.with_alpha(0.42)));
            self.regional_marks(row, view, zone);
            let caption = self.column(row, 0.);
            self.bold(caption, self.tr(zone_name(zone)), ink);
            // The strip is sorted geographically. Address the exit by its
            // original snapshot index so the stop still denotes the same trip.
            if let Some(i) = view.exits.iter().position(|gate| gate.to == zone) {
                let hint = travel(zone, self.lang());
                let trip = AtlasTrip::Exit(view.me.zone, zone);
                self.cmd.entity(row).insert((
                    choice(
                        "atlas-trip",
                        i as u8 + u8::from(view.me.portal.is_some()),
                        false,
                        Action::AtlasTrip(trip),
                    ),
                    Pickable::default(),
                    AccessibleLabel::new(hint.clone()),
                    controls::FocusTooltip,
                ));
                controls::attach_tooltip(self.cmd, row, self.kit, &hint);
                let shade = Color::srgba(0.02, 0.055, 0.075, 0.88);
                let arrow = self.node(
                    row,
                    Node {
                        width: m.px(33.),
                        height: m.px(33.),
                        flex_shrink: 0.,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(px_fixed(1.)),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                );
                self.cmd.entity(arrow).insert((
                    BackgroundColor(shade),
                    BorderColor::all(super::PATINA.with_alpha(0.47)),
                    Feel::tinting_to(shade, Color::srgb(0.10, 0.32, 0.30)),
                ));
                self.icon(arrow, glyph::ARROW_RIGHT, m.small, super::PATINA);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::snapshot;

    #[test]
    fn a_legacy_realm_stops_at_the_forest() {
        let mut view = snapshot();
        let gate = &mut view.exits[0];
        gate.edge = gate.at;
        assert_eq!(order(&view), [Zone::Forest, Zone::Town]);
        view.exits[0].edge.z = -235;
        assert_eq!(order(&view), [Zone::Dungeon, Zone::Forest, Zone::Town]);
        view.exits[0].to = Zone::Dungeon;
        assert_eq!(order(&view), [Zone::Forest, Zone::Dungeon, Zone::Town]);
    }
}
