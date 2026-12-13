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

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, drag.before(crate::lobby::shell::ui));
}

struct Held {
    source: Source,
    pointer: PointerId,
    origin: Vec2,
    ghost: Option<Entity>,
    outlined: Option<Entity>,
}

impl Held {
    fn current(&self, state: &LobbyState) -> bool {
        !state.room_away
            && !state.lobby.busy()
            && state.team_batch.is_none()
            && self.source.session == state.lobby.session_serial()
            && host_game(state).is_some_and(|game| {
                self.source.game == game.id
                    && game.seats.get(self.source.seat.seat as usize) == Some(&self.source.seat)
            })
    }

    fn outline(&mut self, commands: &mut Commands, target: Option<Entity>) {
        if self.outlined == target {
            return;
        }
        if let Some(old) = self.outlined {
            commands.entity(old).try_remove::<Outline>();
        }
        if let Some(new) = target {
            commands
                .entity(new)
                .try_insert(Outline::new(px_fixed(2.), px_fixed(1.), tokens::GOLD));
        }
        self.outlined = target;
    }

    fn finish(mut self, commands: &mut Commands) {
        self.outline(commands, None);
        if let Some(ghost) = self.ghost {
            commands.entity(ghost).try_despawn();
        }
    }

    fn show(&mut self, commands: &mut Commands, fonts: &UiFonts, pos: Vec2) {
        let pose = UiTransform {
            translation: Val2::new(px((pos.x - 68.).max(0.)), px((pos.y - 62.).max(0.))),
            ..default()
        };
        if let Some(ghost) = self.ghost {
            commands.entity(ghost).try_insert(pose);
            return;
        }
        let ghost = commands
            .spawn((
                Text::new(self.source.label.clone()),
                crate::hud::tf_bold(fonts, 16.),
                TextColor(tokens::INK),
                TextLayout::no_wrap(),
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.),
                    top: px_fixed(0.),
                    padding: UiRect::axes(px_fixed(18.), px_fixed(12.)),
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(px_fixed(18.)),
                    ..default()
                },
                pose,
                BackgroundColor(tokens::PANEL),
                BorderColor::all(tokens::GOLD),
                surfaces::popover_shadow(),
                GlobalZIndex(tokens::z::TOOLTIP + 1),
                Pickable::IGNORE,
            ))
            .id();
        self.ghost = Some(ghost);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct Hits<'w, 's> {
    hover: Option<Res<'w, HoverMap>>,
    parents: Query<'w, 's, &'static ChildOf>,
    sources: Query<'w, 's, &'static Source>,
    targets: Query<'w, 's, &'static Target>,
    presses: Query<'w, 's, &'static Press>,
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
        let source = std::iter::once(press.entity)
            .chain(self.parents.iter_ancestors(press.entity))
            .find_map(|e| self.sources.get(e).ok())?;
        Some(Held {
            source: source.clone(),
            pointer: press.pointer.id,
            origin: press.pointer.position,
            ghost: None,
            outlined: None,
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
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    scale: Option<Res<UiScale>>,
    fonts: Option<Res<UiFonts>>,
) {
    for press in presses.read() {
        if held.is_none() {
            *held = hits.start(press);
        }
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
    let target = hits.destination(&item);
    let scale = scale.as_deref().map_or(1., |s| s.0);
    let mut moved = None;
    for input in inputs.read() {
        if input.pointer_id != item.pointer {
            continue;
        }
        let far = input.location.position.distance(item.origin) > 8.;
        match input.action {
            PointerAction::Cancel => {
                item.finish(&mut commands);
                return;
            }
            PointerAction::Release(PointerButton::Primary) => {
                if far
                    && let Some((_, team)) = target
                    && host_game(&state).is_some_and(|g| usize::from(team) <= g.seats.len())
                {
                    let request =
                        state
                            .lobby
                            .seat_team(&item.source.game, item.source.seat.seat, team);
                    dispatch(&mut state, &mailbox, request);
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
    if let (Some(pos), Some(fonts)) = (moved, fonts) {
        item.show(&mut commands, &fonts, pos);
    }
    if item.ghost.is_some() {
        item.outline(&mut commands, target.map(|(entity, _)| entity));
    }
    *held = Some(item);
}
