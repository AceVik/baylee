//! The floating mana next to a seat.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::manapool::Floating;

/// The plate keeps its hit box and all its children except the mana strip
/// when mana arrives or is spent. The empty pool needs no extra node.
#[derive(Component, Default)]
pub struct Strip {
    shown: Vec<Floating>,
    mount: Option<Entity>,
}

impl Strip {
    /// Whether the strip shows exactly this mana.
    #[must_use]
    pub fn matches(&self, pool: &[Floating]) -> bool {
        self.shown == pool
    }

    pub(super) fn show(
        &mut self,
        commands: &mut Commands,
        fonts: &UiFonts,
        plate: Entity,
        player: PlayerId,
        pool: Vec<Floating>,
    ) {
        if let Some(old) = self.mount.take() {
            commands.entity(old).try_despawn();
        }
        self.shown = pool;
        if self.shown.is_empty() {
            return;
        }
        let row = spawn_seat_pool(commands, fonts, &self.shown);
        commands.entity(row).insert(PlateMark {
            player,
            kind: PlateMarkKind::Pool,
        });
        let mount = commands
            .spawn((
                PoolMount(player),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(OFFSET),
                    left: px(0),
                    right: px(0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(plate),
            ))
            .add_child(row)
            .id();
        self.mount = Some(mount);
    }
}

const OFFSET: f32 = HEADER_H + 2.;

/// The strip lives outside the plate's layout, on the side facing its mat.
#[derive(Component)]
pub struct PoolMount(PlayerId);

impl PoolMount {
    pub(in crate::hud::seatbar) fn orient(
        &self,
        layout: &baylee_client_core::layout::TableLayout,
        lens: &crate::table::Lens,
        node: &mut Mut<Node>,
    ) {
        let Some(edge) = layout.shown(self.0).and_then(|slot| mat_edge(slot, lens)) else {
            return;
        };
        // The text stays upright even when the camera orbits to the far side.
        // Measure the direction in the tilted plate's local coordinates.
        let tilt = upright(edge.along.y.atan2(edge.along.x));
        let mat_above = (Rot2::radians(-tilt) * edge.away).y > 0.;
        let (top, bottom) = if mat_above {
            (Val::Auto, px(OFFSET))
        } else {
            (px(OFFSET), Val::Auto)
        };
        if (node.top, node.bottom) != (top, bottom) {
            (node.top, node.bottom) = (top, bottom);
        }
    }
}

/// Every seat's floating mana is public. The same
/// colour/count and restricted-mana convention the owed strip's pips use,
/// in the Mana font as everywhere a symbol is drawn.
fn spawn_seat_pool(commands: &mut Commands, fonts: &UiFonts, pool: &[Floating]) -> Entity {
    let row = commands
        .spawn((
            Node {
                min_height: px(21),
                max_width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                padding: UiRect::axes(px(7), px(2)),
                border: UiRect::all(px(1)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(11)),
                column_gap: px(4),
                row_gap: px(2),
                ..default()
            },
            BorderColor::all(PLATE_RIM),
            BackgroundColor(PLATE_GROUND),
            palette::elevation_pill(),
            Pickable::IGNORE,
        ))
        .id();
    for mana in pool {
        let group = commands
            .spawn((
                Node {
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    column_gap: px(2),
                    padding: UiRect::axes(px(1), px(0)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BorderColor::all(if mana.restricted {
                    palette::DIALOG_SOFT
                } else {
                    Color::NONE
                }),
                Pickable::IGNORE,
            ))
            .id();
        let pip = crate::manaui::spawn_pip(commands, fonts, mana.pip, 12.0);
        commands.entity(pip).insert(Pickable::IGNORE);
        let count = commands
            .spawn((
                Text::new(format!("\u{00d7}{}", mana.count)),
                tf_bold(fonts, 10.5),
                TextColor(palette::DIALOG_INK),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(group).add_children(&[pip, count]);
        commands.entity(row).add_child(group);
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::{CameraRig, Canvas, Lens};
    use baylee_client_core::layout::TableLayout;

    #[test]
    fn mana_faces_its_own_battlefield_even_across_the_table() {
        let window = Vec2::new(1708., 1032.);
        let canvas = Canvas::hud(window);
        let mut world = World::new();
        let strip = world.spawn(Node::default()).id();
        let mut node = world.get_mut::<Node>(strip).unwrap();
        let mut sides = [false; 2];
        for n in 2..=8 {
            let seats = (0..n).map(PlayerId::new).collect::<Vec<_>>();
            let layout = TableLayout::new(&seats, canvas.aspect(), None);
            let lens = Lens::new(CameraRig::home(&layout, canvas), window);
            for slot in layout.on_felt() {
                let edge = mat_edge(slot, &lens).expect("mat in view");
                PoolMount(slot.player).orient(&layout, &lens, &mut node);
                let down = node.top == px(OFFSET);
                assert_eq!(node.bottom, if down { Val::Auto } else { px(OFFSET) });
                sides[usize::from(down)] = true;
                let tilt = upright(edge.along.y.atan2(edge.along.x));
                let direction = Rot2::radians(tilt) * if down { Vec2::Y } else { -Vec2::Y };
                assert!(direction.dot(edge.away) < -0.99);
            }
        }
        assert_eq!(sides, [true, true]);
    }
}
