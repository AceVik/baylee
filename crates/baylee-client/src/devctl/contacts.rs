//! Geometry on every frame of the offline contacts film. Polling /state
//! would miss the very frames on which a tree is empty or has no layout.

use crate::notices::NoticeCard;
use crate::social::drawer::{ContactRow, DrawerPress};
use bevy::prelude::*;
use std::io::Write;

pub(super) fn install(app: &mut App) {
    if super::passive() && std::env::var_os("BAYLEE_DEV_CONTACT_FILM").is_some() {
        app.add_systems(Last, frame);
    }
}

type Sample<'a> = (
    Entity,
    &'a ComputedNode,
    &'a UiGlobalTransform,
    &'a InheritedVisibility,
    Option<&'a DrawerPress>,
    Option<&'a ContactRow>,
    Option<&'a NoticeCard>,
    &'a UiTransform,
    Has<crate::notices::Folded>,
);

type Recorded = Or<(With<DrawerPress>, With<ContactRow>, With<NoticeCard>)>;

fn frame(
    lobby: Option<Res<crate::LobbyState>>,
    nodes: Query<Sample, Recorded>,
    mut log: Local<Option<std::fs::File>>,
    time: Res<Time<Real>>,
    movement: Res<Time>,
) {
    if !lobby.is_some_and(|l| l.seeded_social && l.lobby.offline()) {
        return;
    }
    let log = log.get_or_insert_with(|| {
        let home = std::path::PathBuf::from(std::env::var_os("XDG_CONFIG_HOME").unwrap());
        std::fs::File::create(home.join("contacts.tsv")).expect("create the offline film")
    });
    let mut stamp = format!("@ {} {}\n", time.elapsed_secs_f64(), movement.delta_secs());
    for (entity, node, at, visible, press, key, notice, transform, folded) in &nodes {
        use std::fmt::Write as _;
        if !visible.get() && !folded {
            continue;
        }
        let label = if let Some(key) = key {
            format!("row-{}", key.key)
        } else if let Some(press) = press {
            format!("{press:?}")
        } else if let Some(NoticeCard(id)) = notice {
            if folded {
                let _ = writeln!(stamp, "folded-{id}\t{}", visible.get());
            }
            format!("notice-{id}")
        } else {
            continue;
        };
        let mid = at.translation * node.inverse_scale_factor;
        let size = node.size() * node.inverse_scale_factor;
        let offset = match transform.translation.y {
            Val::Px(px) => px,
            _ => 0.,
        };
        let goal = mid.y - offset;
        let _ = writeln!(
            stamp,
            "{label}\t{entity}\t{}\t{}\t{}\t{}\t{goal}",
            mid.x, mid.y, size.x, size.y
        );
    }
    let _ = log.write_all(stamp.as_bytes());
}
