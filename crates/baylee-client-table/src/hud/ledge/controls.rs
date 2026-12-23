//! One touch geometry for the answer tray and its decision sheet.
#[allow(clippy::wildcard_imports)] // the ledge's vocabulary
use super::*;
use crate::shellkit::InputClass;
use crate::shellkit::tokens::HIT;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::hud) struct Controls {
    pub(super) hit: f32,
    pub(super) gestures: bool,
}

/// The kind of input a sheet is laid out for: the last one, but never changed
/// under a finger. The first touch after a mouse makes the input a finger's;
/// a sheet redrawn for it between the touch and its lift would take the
/// pressed button away, and the tap with it.
#[derive(Clone, Copy, Debug, Default)]
pub struct HeldInput(InputClass);

/// What [`HeldInput::of`] reads: the last kind of input, and the fingers down.
pub type InputNow<'w> = (Option<Res<'w, InputClass>>, Option<Res<'w, Touches>>);

impl HeldInput {
    pub(in crate::hud) fn of(&mut self, (input, fingers): &InputNow) -> InputClass {
        self.under(input.as_deref(), fingers.as_deref())
    }

    fn under(&mut self, input: Option<&InputClass>, fingers: Option<&Touches>) -> InputClass {
        // The frame of the lift still belongs to the tap it ends.
        let pressing = fingers
            .is_some_and(|fingers| fingers.iter().next().is_some() || fingers.any_just_released());
        if !pressing {
            self.0 = input.copied().unwrap_or_default();
        }
        self.0
    }
}

impl Controls {
    pub(in crate::hud) const PHONE: Self = Self {
        hit: HIT,
        gestures: false,
    };

    pub(in crate::hud) fn touch(ui: f32) -> Self {
        Self {
            // Round outward and leave one layout pixel for snapping. Bound
            // the compensation below even a 640 × 360 fit.
            hit: if ui < 1. {
                (HIT / ui.max(0.5)).ceil() + 1.
            } else {
                HIT
            },
            gestures: true,
        }
    }

    pub(super) fn roomy(self) -> bool {
        self.hit > 56.
    }

    pub(in crate::hud) fn size(self, normal: f32) -> f32 {
        if self.roomy() { normal * 1.32 } else { normal }
    }

    /// How tall what a finger presses is.
    pub(in crate::hud) fn finger(self) -> f32 {
        self.hit.max(HIT)
    }

    pub(super) fn panel_width(self) -> f32 {
        if self.roomy() { 876. } else { drawer::MAX_W }
    }

    /// The hand keeps its resting position. Only the middle of the rail
    /// rises, taking the sheet above it along.
    pub(super) fn rise(self) -> f32 {
        (self.hit + 10. - hand::LEDGE_H).max(0.)
    }

    pub(super) fn middle(
        self,
        commands: &mut Commands,
        parent: Entity,
        available: f32,
        sheet: bool,
    ) -> Entity {
        if !self.gestures {
            return parent;
        }
        let rise = self.rise();
        commands
            .entity(parent)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.top = px(-rise - LIP);
                n.bottom = px(0);
                n.padding = UiRect::default();
            });
        let max_width = available.max(self.hit);
        let panel = commands
            .spawn((
                Node {
                    max_width: px(max_width),
                    min_width: px(if sheet {
                        self.panel_width().min(max_width)
                    } else {
                        0.
                    }),
                    height: px(self.hit + 10.),
                    padding: UiRect::axes(px(8), px(4)),
                    column_gap: px(12),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::top(px(10)),
                    ..default()
                },
                BackgroundColor(palette::DOCK_GROUND),
                BorderColor::all(palette::DOCK_EDGE),
                palette::elevation_upward(),
                Pickable::default(),
            ))
            .id();
        commands.entity(parent).add_child(panel);
        panel
    }

    /// Gives a sentence in the tray the length it is written in. Left to
    /// its text it was laid out as wide as its longest word and ran down
    /// over the hand. Where the tray is full it gives way and wraps, and its
    /// lines may use the tray's own padding: it is not a thing to press.
    pub(super) fn hold_sentence(self, commands: &mut Commands, line: Entity, text: &str) {
        if !self.gestures {
            return;
        }
        let width = crate::hud::text_width(text, self.size(SENTENCE_PT), false);
        commands
            .entity(line)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.width = px(width);
                n.min_width = px(0);
                n.max_height = px(self.hit + 8.);
                n.overflow = Overflow::clip();
            });
    }

    pub(in crate::hud) fn answer(
        self,
        commands: &mut Commands,
        fonts: &UiFonts,
        label: &str,
        weight: Weight,
        cap: Option<&str>,
    ) -> Entity {
        if !self.gestures {
            return answer(commands, fonts, label, weight, cap);
        }
        let label_is_empty = label.is_empty();
        let button = answer_sized(
            commands,
            fonts,
            label,
            weight,
            None,
            self.hit,
            self.size(LABEL_PT),
        );
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.min_width = px(if label_is_empty {
                    self.hit
                } else {
                    self.hit.max(self.size(84.))
                });
                n.height = px(self.hit);
                n.flex_shrink = 1.;
                n.justify_content = JustifyContent::Center;
                n.border_radius = BorderRadius::all(px(7));
            });
        button
    }
}

/// The first tap at a table played with the mouse so far: the sheet stands
/// still under the finger and is a finger's from the next frame.
#[test]
fn a_sheet_is_not_redrawn_under_a_finger() {
    use bevy::input::touch::{TouchInput, TouchPhase, touch_screen_input_system};
    let mut app = App::new();
    app.add_message::<TouchInput>()
        .init_resource::<Touches>()
        .add_systems(Update, touch_screen_input_system);
    let mut held = HeldInput::default();
    let mut frame = |phase: Option<TouchPhase>, input: InputClass| {
        if let Some(phase) = phase {
            app.world_mut().write_message(TouchInput {
                phase,
                position: Vec2::ONE,
                window: Entity::PLACEHOLDER,
                force: None,
                id: 1,
            });
        }
        app.update();
        held.under(Some(&input), Some(app.world().resource::<Touches>()))
    };
    let (mouse, finger) = (InputClass::Pointer, InputClass::Touch);
    assert_eq!(frame(None, mouse), mouse);
    assert_eq!(frame(Some(TouchPhase::Started), finger), mouse);
    assert_eq!(frame(None, finger), mouse);
    assert_eq!(frame(Some(TouchPhase::Ended), finger), mouse);
    assert_eq!(frame(None, finger), finger);
}

/// The widest a finger's tray may stand between the hand's tools and the
/// table's doors, about the middle of a `window_w`-wide window.
#[allow(clippy::cast_precision_loss)] // logical window width
pub(super) fn tray_room(window_w: i32) -> f32 {
    window_w as f32 - 2. * (EDGE + TOOLS_NARROW).max(RIGHT_RESERVED + 2. * tray::CHAT_DOOR)
}

#[test]
fn both_opening_hand_actions_clear_the_hand_at_phone_scale() {
    use crate::shellkit::Platform;
    use crate::shellkit::header::testing::{bounds, layout_app};
    use baylee_client_core::{Interaction, test_support::ViewBuilder};
    use baylee_engine::choice::Pending;

    let view = ViewBuilder::new(2).build();
    let pending = Pending::Mulligan {
        player: view.seat,
        taken: 0,
        next_is_free: false,
        can_take: true,
    };
    let duel = Duel {
        interaction: Some(Interaction::new(pending, view.seat)),
        view: Some(view),
        ..Duel::default()
    };
    let (mut app, fonts) = layout_app();
    let size = Vec2::new(844., 390.);
    let scale = crate::hud::scale::fit_scale(size, Platform::Mobile);
    app.insert_resource(duel)
        .insert_resource(fonts)
        .insert_resource(UiScale(scale))
        .insert_resource(InputClass::Touch)
        .init_resource::<LedgeRevision>()
        .init_resource::<LedgeLayout>()
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::cardtext::CardTexts>()
        .add_systems(Update, sync_ledge);
    app.world_mut().spawn(Window {
        resolution: bevy::window::WindowResolution::new(844, 390).with_scale_factor_override(1.),
        ..default()
    });
    let mut commands = app.world_mut().commands();
    let frame = commands
        .spawn(Node {
            width: px(size.x / scale),
            height: px(size.y / scale),
            ..default()
        })
        .id();
    let shelf = spawn_ledge(&mut commands, None);
    commands.entity(frame).add_child(shelf);
    app.world_mut().flush();
    for _ in 0..3 {
        app.update();
    }
    let world = app.world_mut();
    let frame = bounds(world, frame);
    let to_window = size.x / frame.width();
    let mut buttons = world.query::<(Entity, &PromptButton)>();
    let mut right = frame.min.x;
    for action in [PromptAction::Keep, PromptAction::Mulligan] {
        let (entity, _) = buttons
            .iter(world)
            .find(|(_, button)| button.action == action)
            .expect("opening hand action");
        let rect = bounds(world, entity);
        assert!(
            rect.size().min_element() * to_window >= HIT - 0.1,
            "{action:?} at {rect:?}"
        );
        assert!(rect.min.x > right && rect.max.x < frame.max.x);
        assert!(
            rect.max.y <= bounds(world, shelf).max.y,
            "{action:?} obscures the hand"
        );
        right = rect.max.x;
    }
}
