//! The shelf in a window of its own, with the systems that fill it, those a
//! press on it reaches, and Bevy's own layout and picking under them: what
//! stands there is measured and pressed where it stands.
use super::*;
use crate::shellkit::header::testing::{bounds, layout_app};
use crate::shellkit::{InputClass, Platform};
use baylee_client_core::prefs::{AutoRule, AutoRules};
use baylee_client_core::test_support::ViewBuilder;
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{LegalActions, Pending, PlayerAction};
use bevy::camera::{ComputedCameraValues, NormalizedRenderTarget, RenderTargetInfo};
use bevy::input::ButtonState;
use bevy::input::mouse::MouseButtonInput;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
use bevy::window::{PrimaryWindow, WindowRef, WindowResolution};
use std::time::Duration;

/// The one finger there is.
pub(super) const FINGER: PointerId = PointerId::Touch(1);

pub(super) struct Shelf {
    pub(super) app: App,
    window: Entity,
    /// The view's number, one more on every view.
    seq: u64,
}

/// The table's scale in a window of this size, as `scale::follow_the_window`
/// sets it.
pub(super) fn ui_scale(size: UVec2) -> f32 {
    let size = size.as_vec2();
    let fit = crate::hud::scale::fit_scale(size, Platform::Desktop);
    fit * crate::hud::scale::table_scale(size / fit)
}

/// A game of this many seats in the turn of `active`, with nobody asked.
pub(super) fn game(seats: u8, active: u8) -> Duel {
    let mut view = ViewBuilder::new(seats).build();
    view.active = PlayerId::new(active);
    let mut duel = Duel::default();
    duel.receive_view(view);
    duel
}

/// Priority with `player`, who could do nothing with it.
pub(super) fn priority(player: u8) -> Pending {
    Pending::Priority {
        player: PlayerId::new(player),
        legal: Box::new(LegalActions::default()),
    }
}

/// A decision of this seat's that no standing order may answer.
pub(super) fn decision() -> Pending {
    Pending::Mulligan {
        player: PlayerId::new(0),
        taken: 0,
        next_is_free: false,
        can_take: true,
    }
}

impl Shelf {
    pub(super) fn new(duel: Duel, size: UVec2, input: InputClass) -> Self {
        Self::at(duel, size, ui_scale(size), input)
    }

    pub(super) fn at(duel: Duel, size: UVec2, scale: f32, input: InputClass) -> Self {
        let (mut app, mut fonts) = layout_app();
        // The face a sentence is written in: the stand-in is wider.
        let face =
            include_bytes!("../../../../../baylee-client/assets/fonts/AlegreyaSans-Italic.ttf");
        fonts.italic = app
            .world_mut()
            .resource_mut::<Assets<Font>>()
            .add(Font::from_bytes(face.to_vec()));
        crate::ui_button::install(&mut app);
        app.insert_resource(duel)
            .insert_resource(fonts)
            .insert_resource(UiScale(scale))
            .insert_resource(input)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(16),
            ))
            .init_resource::<LedgeRevision>()
            .init_resource::<LedgeLayout>()
            .init_resource::<crate::hud::SkipHold>()
            .init_resource::<tray::StripRevision>()
            .init_resource::<crate::hud::hint::seat::Request>()
            .init_resource::<crate::settings::ClientSettings>()
            .init_resource::<crate::prefs::Prefs>()
            .init_resource::<crate::cardtext::CardTexts>()
            .init_resource::<crate::table::CameraRig>()
            .init_resource::<crate::touch::Touched>()
            .init_resource::<crate::input::TrayGlide>()
            .init_resource::<bevy::input_focus::InputFocus>()
            .add_systems(
                Update,
                (
                    crate::standing_orders(),
                    crate::input::close_the_sheet_on_a_press_outside_it,
                    crate::input::pointer,
                    sync_ledge,
                    tray::sync_tray_strip,
                    switches::sync_switches,
                    crate::hud::show_hint,
                    crate::ambience::feel,
                )
                    .chain(),
            )
            .add_systems(
                PostUpdate,
                (
                    show_what_is_not_hidden,
                    crate::hud::hint::place
                        .after(bevy::ui::UiSystems::Layout)
                        .before(bevy::ui::UiSystems::PostLayout),
                ),
            );
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: WindowResolution::new(size.x, size.y)
                        .with_scale_factor_override(1.),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        app.world_mut().spawn((
            Camera2d,
            bevy::ui::IsDefaultUiCamera,
            Camera {
                computed: ComputedCameraValues {
                    target_info: Some(RenderTargetInfo {
                        physical_size: size,
                        scale_factor: 1.,
                    }),
                    ..default()
                },
                ..default()
            },
        ));
        app.world_mut().spawn(FINGER);
        let mut commands = app.world_mut().commands();
        let table = commands
            .spawn((
                Node {
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let shelf = spawn_ledge(&mut commands, None);
        let strip = tray::spawn_tray_strip(&mut commands);
        commands.entity(table).add_children(&[shelf, strip]);
        app.world_mut().flush();
        let mut table = Self {
            app,
            window,
            seq: 1,
        };
        table.settle();
        table
    }

    /// Everything drawn, laid out and seen by the pointer.
    pub(super) fn settle(&mut self) {
        self.frames(4);
    }

    pub(super) fn frames(&mut self, count: usize) {
        for _ in 0..count {
            self.app.update();
        }
    }

    pub(super) fn duel(&mut self) -> Mut<'_, Duel> {
        self.app.world_mut().resource_mut::<Duel>()
    }

    /// The engine asks, on a view of its own as it does in a game.
    pub(super) fn ask(&mut self, question: Pending) {
        self.view();
        self.duel().receive_choice(question);
    }

    /// A new view: the shelf is drawn anew.
    pub(super) fn view(&mut self) {
        self.seq += 1;
        let seq = self.seq;
        let mut duel = self.duel();
        let mut view = duel.view.clone().expect("a game");
        view.seq = seq;
        duel.receive_view(view);
    }

    pub(super) fn sent(&self) -> Vec<PlayerAction> {
        self.app.world().resource::<Duel>().outbox().to_vec()
    }

    pub(super) fn orders(&self) -> AutoRules {
        *self.app.world().resource::<crate::prefs::Prefs>().auto()
    }

    pub(super) fn is_on(&self, rule: AutoRule) -> bool {
        rule.get(&self.orders())
    }

    pub(super) fn set(&mut self, rule: AutoRule, on: bool) {
        if self.is_on(rule) != on {
            let mut prefs = self.app.world_mut().resource_mut::<crate::prefs::Prefs>();
            rule.toggle(&mut prefs.edit().auto);
        }
    }

    pub(super) fn all<C: Component>(&mut self) -> Vec<Entity> {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<C>>()
            .iter(world)
            .collect()
    }

    pub(super) fn switch(&mut self, rule: AutoRule) -> Option<Entity> {
        let world = self.app.world_mut();
        world
            .query::<(Entity, &switches::ShelfSwitch)>()
            .iter(world)
            .find(|(_, switch)| **switch == switches::ShelfSwitch::Order(rule))
            .map(|(entity, _)| entity)
    }

    pub(super) fn door(&mut self, action: MenuAction) -> Option<Entity> {
        let world = self.app.world_mut();
        world
            .query::<(Entity, &MenuButton)>()
            .iter(world)
            .find(|(_, door)| door.action == action)
            .map(|(entity, _)| entity)
    }

    /// Where it stands in the window.
    pub(super) fn stands(&self, entity: Entity) -> Rect {
        bounds(self.app.world(), entity)
    }

    pub(super) fn has<C: Component>(&self, entity: Entity) -> bool {
        self.app.world().get::<C>(entity).is_some()
    }

    /// Whether `ancestor` holds `entity`, or is it.
    pub(super) fn within(&self, entity: Entity, ancestor: Entity) -> bool {
        std::iter::successors(Some(entity), |at| {
            self.app.world().get::<ChildOf>(*at).map(ChildOf::parent)
        })
        .any(|at| at == ancestor)
    }

    /// The pointer does this here, on the next frame.
    pub(super) fn point(&mut self, id: PointerId, at: Vec2, does: PointerAction) {
        let target = WindowRef::Primary
            .normalize(Some(self.window))
            .expect("the window");
        let location = Location {
            target: NormalizedRenderTarget::Window(target),
            position: at,
        };
        let world = self.app.world_mut();
        // A finger is somewhere from the moment it is down.
        let arrives = PointerAction::Move { delta: Vec2::ZERO };
        world.write_message(PointerInput::new(id, location.clone(), arrives));
        if !matches!(does, PointerAction::Move { .. }) {
            world.write_message(PointerInput::new(id, location, does));
        }
        if id == PointerId::Mouse {
            let mut window = world.get_mut::<Window>(self.window).expect("the window");
            window.set_cursor_position(Some(at));
            let state = match does {
                PointerAction::Press(_) => ButtonState::Pressed,
                PointerAction::Release(_) => ButtonState::Released,
                _ => return,
            };
            world.write_message(MouseButtonInput {
                button: MouseButton::Left,
                state,
                window: self.window,
            });
        }
    }

    /// Goes there and stays.
    /// The whole window, in points.
    pub(super) fn glass(&self) -> Rect {
        let window = self.app.world().get::<Window>(self.window);
        let size = window.expect("the window").size();
        Rect::from_corners(Vec2::ZERO, size)
    }

    pub(super) fn rest_at(&mut self, id: PointerId, at: Vec2) {
        self.point(id, at, PointerAction::Move { delta: Vec2::ZERO });
        self.settle();
    }

    pub(super) fn press(&mut self, id: PointerId, at: Vec2) {
        self.point(id, at, PointerAction::Press(PointerButton::Primary));
        self.app.update();
    }

    pub(super) fn release(&mut self, id: PointerId, at: Vec2) {
        self.point(id, at, PointerAction::Release(PointerButton::Primary));
        self.app.update();
    }

    /// What lies on top under the pointer.
    pub(super) fn under(&self, id: PointerId) -> Option<Entity> {
        let hover = self.app.world().resource::<HoverMap>();
        let hits = hover.get(&id)?.iter();
        hits.min_by(|(_, a), (_, b)| a.depth.total_cmp(&b.depth))
            .map(|(entity, _)| *entity)
    }
}

/// Bevy hands visibility down with its renderer, which is not here.
fn show_what_is_not_hidden(mut nodes: Query<(&Visibility, &mut InheritedVisibility)>) {
    for (own, mut seen) in &mut nodes {
        seen.set_if_neq(if *own == Visibility::Hidden {
            InheritedVisibility::HIDDEN
        } else {
            InheritedVisibility::VISIBLE
        });
    }
}
