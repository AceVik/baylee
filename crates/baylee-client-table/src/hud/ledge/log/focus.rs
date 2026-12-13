//! A log reference lights only an object that is still in a battlefield
//! lane of the current view. Never match names, printings or other zones.
use crate::Duel;
use baylee_client_core::gamelog::LogLine;
use baylee_core::ids::ObjectId;
use baylee_view::{LogEvent, LogObject};
use bevy::{ecs::system::EntityCommands, picking::hover::HoverMap, prelude::*};

#[derive(Component)]
pub(crate) struct References(Vec<ObjectId>);

pub(super) fn attach(row: &mut EntityCommands, line: &LogLine, event: &LogEvent) {
    let mut ids = Vec::new();
    // A continuation names only the targets in its short sentence.
    if let LogEvent::Aimed {
        source: LogObject::Known { id, .. } | LogObject::FaceDown { id },
        ..
    } = event
    {
        ids.push(*id);
    }
    for name in &line.names {
        if !ids.contains(&name.id) {
            ids.push(name.id);
        }
        // Even a reveal of an entire library leaves bounded work on hover.
        if ids.len() == 16 {
            break;
        }
    }
    if !ids.is_empty() {
        row.insert((References(ids), Pickable::default()));
    }
}

/// Public battlefield representatives under the history pointer.
#[derive(Resource, Default)]
pub struct Focus(Vec<ObjectId>);

impl Focus {
    pub(crate) fn contains(&self, id: ObjectId) -> bool {
        self.0.contains(&id)
    }
}

pub(crate) fn sync(
    duel: Res<Duel>,
    map: Option<Res<HoverMap>>,
    rows: Query<&References>,
    parents: Query<&ChildOf>,
    mut focus: ResMut<Focus>,
) {
    if !focus.0.is_empty() {
        focus.0.clear();
    }
    let (Some(board), Some(map)) = (duel.board.as_ref(), map) else {
        return;
    };
    if !duel.log_open || duel.game_menu || duel.ending().is_some() {
        return;
    }
    for hit in map.values().flat_map(|hits| hits.keys()) {
        let mut entity = *hit;
        // A hit on a card thumbnail or a sentence's individual TextSpan is
        // also a hit on its containing row.
        for _ in 0..8 {
            if let Ok(row) = rows.get(entity) {
                for &id in &row.0 {
                    let drawn = board.drawn_object(id);
                    if !focus.contains(drawn) && board.group(drawn).is_some() {
                        focus.0.push(drawn);
                    }
                }
                return;
            }
            let Ok(parent) = parents.get(entity) else {
                break;
            };
            entity = parent.parent();
        }
    }
}
