//! One touch geometry for the answer tray and its decision sheet.
#[allow(clippy::wildcard_imports)] // the ledge's vocabulary
use super::*;
use crate::shellkit::{phone, tokens::HIT};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::hud) struct Controls {
    pub(super) hit: f32,
    pub(in crate::hud) gestures: bool,
    /// The width of an icon button that has not its hand's own
    /// ([`tray::Doors::sized`]). What a press reaches below it stays.
    pub(super) face: Option<f32>,
    /// A phone's bar ([`rail`]): the question from end to end, and the doors
    /// in a column of their own.
    pub(in crate::hud) phone: bool,
}

impl Controls {
    pub(in crate::hud) const PHONE: Self = Self {
        hit: HIT,
        gestures: false,
        face: None,
        phone: false,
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
            face: None,
            phone: false,
        }
    }

    /// A phone's: drawn small, with a finger's reach beyond the drawing.
    pub(in crate::hud) const fn on_a_phone() -> Self {
        Self {
            hit: phone::CONTROL,
            gestures: true,
            face: None,
            phone: true,
        }
    }

    /// The controls of this table: a finger's while a finger plays a live seat
    /// or watches one, a pointer's otherwise.
    pub(in crate::hud) fn of(
        duel: &Duel,
        input: Option<&crate::shellkit::InputClass>,
        ui: Option<&UiScale>,
    ) -> Self {
        let finger = input.copied().unwrap_or_default() == crate::shellkit::InputClass::Touch;
        if finger && duel.ending().is_none() && duel.replay.is_none() {
            if duel.canvas_frame == Some(baylee_client_core::tableview::TableFrame::Phone) {
                Self::on_a_phone()
            } else {
                Self::touch(ui.map_or(1., |s| s.0))
            }
        } else {
            Self::default()
        }
    }

    /// How wide an icon button of the shelf is: its square, or a finger.
    pub(super) fn icon(self) -> f32 {
        let own = if self.gestures { self.hit } else { icons::ICON };
        self.face.unwrap_or(own)
    }

    /// How tall its face is: a phone's is a whole finger's.
    pub(super) fn icon_tall(self) -> f32 {
        if self.phone { self.hit } else { icons::ICON }
    }

    /// An icon's own size on it.
    pub(super) fn mark(self, normal: f32) -> f32 {
        if self.phone { normal * 1.2 } else { normal }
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
    pub(in crate::hud) fn rise(self) -> f32 {
        if self.phone {
            return phone::BAR - hand::LEDGE_H;
        }
        (self.hit + 10. - hand::LEDGE_H).max(0.)
    }

    pub(super) fn middle(
        self,
        commands: &mut Commands,
        parent: Entity,
        room: Room,
        sheet: bool,
    ) -> Entity {
        if !self.gestures {
            return parent;
        }
        let rise = self.rise();
        let phone = self.phone;
        commands
            .entity(parent)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.left = px(if phone { 0. } else { room.left });
                n.right = px(if phone { 0. } else { room.right });
                n.top = px(-rise - if phone { 0. } else { LIP });
                n.bottom = px(0);
                n.padding = UiRect::default();
                n.column_gap = px(0);
            });
        if phone {
            return Self::whole_bar(commands, parent);
        }
        let max_width = room.width().max(self.hit);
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
        // The panel stands on the window's middle. The side with more room has
        // a slack that gives way before the panel does, so a wide one slides
        // off the middle instead of shrinking or running under a button.
        let slack = room.right - room.left;
        let give = commands
            .spawn((
                Node {
                    width: px(slack.abs()),
                    min_width: px(0),
                    flex_shrink: 10_000.,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let order = if slack > 0. {
            [give, panel]
        } else {
            [panel, give]
        };
        commands.entity(parent).add_children(&order);
        panel
    }

    /// A phone's bar, from one edge of the window to the other.
    fn whole_bar(commands: &mut Commands, parent: Entity) -> Entity {
        let bar = commands
            .spawn((
                Node {
                    width: percent(100),
                    height: px(phone::BAR),
                    padding: UiRect::horizontal(px(phone::EDGE)),
                    column_gap: px(phone::GAP),
                    align_items: AlignItems::Center,
                    border: UiRect::vertical(px(1)),
                    ..default()
                },
                BackgroundColor(palette::DOCK_GROUND),
                BorderColor::all(palette::DOCK_EDGE),
                palette::elevation_upward(),
                Pickable::default(),
            ))
            .id();
        commands.entity(parent).add_child(bar);
        bar
    }

    /// Gives a sentence in the tray the length it is written in. Left to
    /// its text it was laid out as wide as its longest word and ran down
    /// over the hand. Where the tray is full it gives way and wraps, and its
    /// lines may use the tray's own padding: it is not a thing to press.
    pub(super) fn hold_sentence(self, commands: &mut Commands, line: Entity, text: &str) {
        if !self.gestures {
            return;
        }
        // Two pixels over its letters: laid out on whole screen pixels, a word
        // that fitted to a hair was broken off and clipped on a phone.
        let width = crate::hud::text_width(text, self.size(SENTENCE_PT), false) + 2.;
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
            // A finger has no keys. A controller beside the screen has buttons.
            cap.filter(|cap| crate::hud::is_pad_sign(cap)),
            self.hit,
            self.size(LABEL_PT),
        );
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.min_width = px(if label_is_empty || self.phone {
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

/// Whether the table's controls stand as a phone's do: the question's bar
/// from end to end and the doors in a column, the menu at its head.
#[must_use]
pub fn stands_as_a_phone(duel: &Duel, input: Option<&crate::shellkit::InputClass>) -> bool {
    Controls::of(duel, input, None).phone
}

/// What the doors' column takes of a phone's right edge.
pub(crate) const PHONE_DOORS: f32 = phone::CONTROL + 2. * phone::EDGE;

/// How high over a phone's lower edge the question's bar reaches while the
/// hand peeks: what stands over the table keeps clear of it.
pub(crate) const PHONE_FLOOR: f32 = phone::BAR + crate::hud::hand_drawer::PEEK;

/// What a finger's tray may take between the shelf's two ends.
#[derive(Clone, Copy, Debug)]
pub(super) struct Room {
    left: f32,
    right: f32,
    window: f32,
}

impl Room {
    /// Between columns of these widths, the window's edges counted in.
    pub(super) fn between(left: f32, right: f32, window: f32) -> Self {
        Self {
            left: left + EDGE,
            right: right + EDGE,
            window,
        }
    }

    pub(super) fn width(self) -> f32 {
        self.window - self.left - self.right
    }

    /// Where a panel this wide has its middle: the window's, or as near to it
    /// as both ends leave it. The drawer over the tray stands on the same.
    pub(super) fn middle(self, panel: f32) -> f32 {
        let half = panel.min(self.width()) / 2.;
        (self.window / 2.)
            .min(self.window - self.right - half)
            .max(self.left + half)
    }
}

#[test]
fn both_opening_hand_actions_clear_the_hand_at_phone_scale() {
    use crate::shellkit::header::testing::{bounds, layout_app};
    use crate::shellkit::{InputClass, Platform};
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
