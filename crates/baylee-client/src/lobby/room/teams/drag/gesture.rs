//! Pointer capture for the host's team edit. A listing refresh can replace
//! *both* UI entities between press and release. Keep the chair and pointer,
//! resolve the destination against the current tree, then recheck the listing.
#[allow(clippy::wildcard_imports)]
use super::*;
use bevy::picking::{
    events::PointerPress,
    hover::HoverMap,
    pointer::{PointerAction, PointerButton, PointerId, PointerInput},
};
mod feedback;
use feedback::{Preview, Receipt};

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, drag.before(crate::lobby::shell::ui));
}

struct Held {
    source: Source,
    destinations: Vec<(u8, bool)>,
    pointer: PointerId,
    origin: Vec2,
    ghost: Option<Preview>,
    outlined: Option<Entity>,
    pending: Option<u8>,
}

impl Held {
    fn moved(&self, at: Vec2) -> bool {
        let threshold = if self.pointer.is_touch() {
            crate::ui_button::TOUCH_SLOP
        } else {
            8.
        };
        at.distance_squared(self.origin) > threshold * threshold
    }

    fn current(&self, state: &LobbyState) -> bool {
        !state.room_away
            && (!state.lobby.busy() || state.lobby.refreshing())
            && state.room_detail.is_none()
            && !state.mcp_sheet_open()
            && state.room_target.is_none()
            && state.place_picker.is_none()
            && state.room_setup_seat.is_none()
            && state.room_deck_seat.is_none()
            && state.team_batch.is_none()
            && self.source.session == state.lobby.session_serial()
            && host_game(state).is_some_and(|game| {
                self.source.game == game.id
                    && self.source.team_revision
                        == game.team_name_book().map(|names| names.revision)
                    && game.seats.get(self.source.seat.seat as usize) == Some(&self.source.seat)
                    && game.seats.iter().map(|s| s.team.unwrap_or(0)).eq(self
                        .source
                        .sides
                        .iter()
                        .copied())
            })
    }

    fn outline(&mut self, commands: &mut Commands, target: Option<(Entity, u8)>) {
        let entity = target.map(|(e, _)| e);
        if self.outlined == entity {
            return;
        }
        if let Some(old) = self.outlined {
            commands.entity(old).try_remove::<Outline>();
        }
        if let Some((new, team)) = target {
            commands.entity(new).try_insert(Outline::new(
                px_fixed(3.),
                px_fixed(1.),
                feedback::accent(team),
            ));
        }
        self.outlined = entity;
    }

    fn finish(mut self, commands: &mut Commands) {
        self.outline(commands, None);
        if let Some(ghost) = self.ghost {
            commands.entity(ghost.entity).try_despawn();
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct Hits<'w, 's> {
    hover: Option<Res<'w, HoverMap>>,
    parents: Query<'w, 's, &'static ChildOf>,
    sources: Query<'w, 's, (Entity, &'static Source)>,
    targets: Query<'w, 's, &'static Target>,
    presses: Query<'w, 's, &'static Press>,
    window: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
    time: Option<Res<'w, Time>>,
}

impl Hits<'_, '_> {
    fn start(&self, press: &PointerPress) -> Option<Held> {
        if press.button != PointerButton::Primary {
            return None;
        }
        // The portrait and name own a touch drag. Swipes outside the handle
        // still scroll. On desktop the unused surface of the tile works too.
        match crate::lobby::press::in_lineage(press.entity, &self.presses, &self.parents) {
            Some(Press::Room(RoomPress::Inspect(_))) => {}
            None if press.pointer.id == PointerId::Mouse => {}
            _ => return None,
        }
        let (_, source) = std::iter::once(press.entity)
            .chain(self.parents.iter_ancestors(press.entity))
            .find_map(|e| self.sources.get(e).ok())?;
        Some(Held {
            source: source.clone(),
            destinations: targets(&source.sides),
            pointer: press.pointer.id,
            origin: press.pointer.position,
            ghost: None,
            outlined: None,
            pending: None,
        })
    }

    fn destination(&self, held: &Held) -> Option<(Entity, u8)> {
        let hits = self.hover.as_deref()?.get(&held.pointer)?;
        hits.keys().find_map(|&hit| {
            std::iter::once(hit)
                .chain(self.parents.iter_ancestors(hit))
                .find_map(|entity| {
                    let &Target(team) = self.targets.get(entity).ok()?;
                    (team != held.source.seat.team.unwrap_or(0)).then_some((entity, team))
                })
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn drag(
    mut commands: Commands,
    mut presses: MessageReader<PointerPress>,
    mut inputs: MessageReader<PointerInput>,
    hits: Hits,
    mut held: Local<Option<Held>>,
    mut receipt: Local<Option<Receipt>>,
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    scale: Option<Res<UiScale>>,
    fonts: Option<Res<UiFonts>>,
) {
    for press in presses.read() {
        if held.as_ref().is_none_or(|h| h.pending.is_some()) {
            if let Some(old) = held.take() {
                old.finish(&mut commands);
            }
            *held = hits.start(press);
        }
    }
    if let Some(mut flash) = receipt.take()
        && flash.show(&mut commands, &hits, &state, held.is_some())
    {
        *receipt = Some(flash);
    }
    let Some(mut item) = held.take() else {
        inputs.clear();
        return;
    };
    if hits.sources.is_empty() || !item.current(&state) {
        inputs.clear();
        item.finish(&mut commands);
        return;
    }
    let target = hits
        .destination(&item)
        .filter(|(_, team)| item.destinations.iter().any(|(t, _)| team == t));
    let scale = scale.as_deref().map_or(1., |s| s.0);
    let mut moved = None;
    let deferred = item.pending.is_some();
    for input in inputs.read() {
        if input.pointer_id != item.pointer {
            continue;
        }
        let far = item.moved(input.location.position);
        match input.action {
            PointerAction::Cancel => {
                item.finish(&mut commands);
                return;
            }
            PointerAction::Release(PointerButton::Primary) => {
                if far && let Some((_, team)) = target {
                    item.pending = Some(team);
                    break;
                }
                item.finish(&mut commands);
                return;
            }
            PointerAction::Move { .. } if far || item.ghost.is_some() => {
                moved = Some(input.location.position / scale);
            }
            _ => {}
        }
    }
    if let Some(team) = item.pending {
        // A read-only poll can straddle the release. Preserve the *intent*,
        // then recheck the same host, roster and source before writing once.
        if state.lobby.refreshing() {
            *held = Some(item);
            return;
        }
        if (!deferred || state.lobby.tone() != Tone::Refusal)
            && let Some(request) =
                state
                    .lobby
                    .seat_team(&item.source.game, item.source.seat.seat, team)
        {
            *receipt = Some(Receipt::new(&item.source, team));
            dispatch(&mut state, &mailbox, Some(request));
        }
        item.finish(&mut commands);
        return;
    }
    if let (Some(pos), Some(fonts)) = (moved, fonts) {
        let viewport = hits
            .window
            .single()
            .map_or(Vec2::splat(f32::MAX), |w| w.resolution.size() / scale);
        let ghost = item
            .ghost
            .get_or_insert_with(|| Preview::new(&mut commands, &fonts));
        ghost.position(&mut commands, pos, viewport);
    }
    if let Some(ghost) = &mut item.ghost {
        ghost.label(&mut commands, &state, &item.source, target.map(|(_, t)| t));
        item.outline(&mut commands, target);
    }
    *held = Some(item);
}
