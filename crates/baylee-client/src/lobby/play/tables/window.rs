//! Virtual table rows. The list owns only its rows and the two optional
//! spacers. Sorting, filters and feed changes mount a fresh order.

#[allow(clippy::wildcard_imports)]
use super::*;
use std::ops::Range;

const ROWS: usize = 24;
const OVERSCAN: usize = 4;

#[derive(Component)]
pub(in crate::lobby) struct TableWindow {
    order: Vec<usize>,
    page_ids: Vec<String>,
    visible: Range<usize>,
}

impl TableWindow {
    pub(super) fn mount(
        commands: &mut Commands,
        list: Entity,
        state: &LobbyState,
        kit: Kit,
        order: Vec<usize>,
        y: f32,
    ) {
        let mut window = Self {
            order,
            page_ids: Vec::new(),
            visible: 0..0,
        };
        window.show(commands, list, &[], state, kit, y);
        if window.order.len() > ROWS {
            window.page_ids = state.lobby.games().iter().map(|g| g.id.clone()).collect();
            commands.entity(list).insert(window);
        }
    }

    /// Join and Watch refer to positions in the source page. A background
    /// feed can bypass change detection, so also check the IDs in order
    /// before patching a retained list, even for equal-length pages.
    pub(in crate::lobby) fn matches_page(&self, state: &LobbyState) -> bool {
        state.lobby.games().iter().map(|g| &g.id).eq(&self.page_ids)
    }

    pub(in crate::lobby) fn show(
        &mut self,
        commands: &mut Commands,
        list: Entity,
        children: &[Entity],
        state: &LobbyState,
        kit: Kit,
        y: f32,
    ) {
        let total = self.order.len();
        let stride = kit.m.scaled(discovery::row_stride(kit.m.frame));
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let first = (y.max(0.) / stride) as usize;
        let start = first
            .saturating_sub(OVERSCAN)
            .min(total.saturating_sub(ROWS));
        let next = start..(start + ROWS).min(total);
        if next == self.visible {
            return;
        }

        // Despawn old spacers and rows that left the window. The overlap
        // stays parented and keeps its hover, focus and press state.
        let offset = usize::from(self.visible.start > 0);
        for (slot, &child) in children.iter().enumerate() {
            if !(offset..offset + self.visible.len()).contains(&slot)
                || !next.contains(&(self.visible.start + slot - offset))
            {
                commands.entity(child).despawn();
            }
        }

        let lobby = &state.lobby;
        let held = strips::strip(lobby).map(|s| match s {
            Strip::Seated { table, .. } | Strip::Playing { table, .. } => {
                Phrase::PlayJoinOff.fill(lobby.lang(), &[&table])
            }
        });
        for position in next.clone() {
            if self.visible.contains(&position) {
                continue;
            }
            let index = self.order[position];
            let row = table_row(
                commands,
                state,
                kit,
                index,
                &lobby.games()[index],
                held.as_deref(),
                position,
            );
            commands.entity(list).insert_child(position - start, row);
        }

        // Flex already inserts a gap between a spacer and its neighbour.
        let gap = kit.m.scaled(discovery::GAP);
        #[allow(clippy::cast_precision_loss)]
        let mut spacer = |count: usize| {
            commands
                .spawn((
                    Node {
                        width: percent(100),
                        height: px_fixed((count as f32 * stride - gap).max(0.)),
                        flex_shrink: 0.,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id()
        };
        let top = (start > 0).then(|| spacer(start));
        let bottom = (next.end < total).then(|| spacer(total - next.end));
        if let Some(top) = top {
            commands.entity(list).insert_child(0, top);
        }
        if let Some(bottom) = bottom {
            commands.entity(list).add_child(bottom);
        }
        self.visible = next;
    }
}
