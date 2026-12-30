//! The menu round the stick as it is drawn: eight equal slices with a deed in
//! each, the chosen one filled, and a middle that says what it does and which
//! button does it.

use std::f32::consts::{FRAC_PI_4, FRAC_PI_8, TAU};

use baylee_client_core::i18n::Phrase;
use baylee_client_core::padmap::Door;
use baylee_client_core::padmap::wheel::{WHEEL, does, name as wheel_name};
use baylee_client_kit::glyph;
use bevy::ui::{AngularColorStop, UiTransform};

#[allow(clippy::wildcard_imports)] // the overlay's own vocabulary
use super::*;
use crate::hud::{icon_tf, keycap, palette};

/// The menu, as it was drawn: what is chosen, by which signs, and how large.
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) struct Menu(Wheel, crate::pad::Signs, f32);

/// A deed's place in the menu, clockwise from the top; none for the middle.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::pad) struct Part(pub(in crate::pad) Option<usize>);

/// The size at a desk, in the window's own points: the ground, and the middle.
pub(in crate::pad) const GROUND: f32 = 540.0;
pub(in crate::pad) const HUB: f32 = 204.0;
/// How much of a low window's height it takes.
const TALL: f32 = 0.95;
/// Where the words stand between the middle and the edge, and their room.
const FAR: f32 = 188.0;
const ROOM_W: f32 = 104.0;
const ROOM_H: f32 = 78.0;
/// The type at a desk, and the smallest that is still read on a telephone.
const NAME_PT: f32 = 13.0;
const SAYS_PT: f32 = 14.0;
const SMALLEST: f32 = 8.0;

/// The pictures a deed has in the bar: the large one, and the small one at its
/// corner.
const fn marks(deed: Action) -> (char, Option<char>) {
    match deed {
        Action::HoldForStack => (glyph::LIBRARY, Some(glyph::FORWARD_STEP)),
        Action::HoldForTurn => (glyph::FORWARD_STEP, None),
        Action::AutoPassStack => (glyph::LIBRARY, Some(glyph::FORWARD_FAST)),
        Action::AutoPassTurns => (glyph::FORWARD_FAST, None),
        Action::Remember => (glyph::BOOKMARK, None),
        Action::ChatOpen => (glyph::CHAT, None),
        Action::ToggleLog => (glyph::LOG, None),
        _ => (glyph::ZONES, None),
    }
}

/// How large the menu is drawn in a window `high` points tall, as a share of
/// its size at a desk, and how much is left free under it: the hand and the
/// answers, where the table over them has the room.
pub(in crate::pad) fn stands(high: f32, ui: f32) -> (f32, f32) {
    /// The menu is not made smaller than this to leave them free.
    const LEAST: f32 = 0.85;
    let foot = crate::hud::HAND_ZONE_H * ui;
    let share = |high: f32| (high * TALL / GROUND).min(1.0);
    if share(high - foot) >= LEAST {
        (share(high - foot), foot)
    } else {
        (share(high), 0.0)
    }
}

/// The slice `at` filled, and the rest left as the ground is.
fn slice(at: usize) -> BackgroundGradient {
    #[allow(clippy::cast_precision_loss)] // one of eight
    let from = (at as f32 * FRAC_PI_4 - FRAC_PI_8).rem_euclid(TAU);
    let clear = CANDLE.with_alpha(0.0);
    BackgroundGradient::from(
        ConicGradient::new(
            UiPosition::CENTER,
            vec![
                AngularColorStop::new(CANDLE, 0.0),
                AngularColorStop::new(CANDLE, FRAC_PI_4),
                AngularColorStop::new(clear, FRAC_PI_4),
                AngularColorStop::new(clear, TAU),
            ],
        )
        .with_start(from),
    )
}

/// What the menu is drawn with, and one length of it in the interface's units.
struct Draws<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    fonts: &'a UiFonts,
    lang: Lang,
    signs: crate::pad::Signs,
    /// The share of the size at a desk.
    by: f32,
    /// How many of the window's points one unit of the interface is.
    ui: f32,
}

impl Draws<'_, '_, '_> {
    fn long(&self, points: f32) -> f32 {
        points * self.by / self.ui
    }

    /// Type of `pt` points at a desk.
    fn type_of(&self, pt: f32) -> f32 {
        (pt * self.by).max(SMALLEST) / self.ui
    }

    /// The fine line between two slices, the `nth` of them.
    fn divider(&mut self, nth: usize) -> Entity {
        #[allow(clippy::cast_precision_loss)] // one of eight
        let turned = nth as f32 * FRAC_PI_4 + FRAC_PI_8;
        let (aside, up) = turned.sin_cos();
        let (reach, middle) = ((GROUND - HUB) / 2.0, (GROUND + HUB) / 4.0);
        let line = 1.0 / self.ui;
        let across = self.long(GROUND) / 2.0;
        let (x, y) = (
            across + aside * self.long(middle),
            across - up * self.long(middle),
        );
        self.commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x - line / 2.0),
                    top: px(y - self.long(reach) / 2.0),
                    width: px(line),
                    height: px(self.long(reach)),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::radians(turned)),
                BackgroundColor(DOCK_EDGE.with_alpha(0.55)),
                Pickable::IGNORE,
            ))
            .id()
    }

    fn icon(&mut self, mark: char, pt: f32, ink: Color) -> Entity {
        self.commands
            .spawn((
                Text::new(mark.to_string()),
                icon_tf(self.fonts, self.long(pt)),
                TextColor(ink),
                Pickable::IGNORE,
            ))
            .id()
    }

    /// A deed in the middle of its slice: its picture, and its name under it.
    fn deed(&mut self, at: usize, deed: Action, lit: bool) -> Entity {
        #[allow(clippy::cast_precision_loss)] // one of eight
        let (aside, up) = (at as f32 * FRAC_PI_4).sin_cos();
        let across = self.long(GROUND) / 2.0;
        let (w, h) = (self.long(ROOM_W), self.long(ROOM_H));
        let (x, y) = (
            across + aside * self.long(FAR),
            across - up * self.long(FAR),
        );
        let ink = if lit {
            DOCK_GROUND.with_alpha(1.0)
        } else {
            DOCK_INK
        };
        let (large, small) = marks(deed);
        let place = self
            .commands
            .spawn((
                Part(Some(at)),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x - w / 2.0),
                    top: px(y - h / 2.0),
                    width: px(w),
                    height: px(h),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: px(self.long(5.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let mark = self
            .commands
            .spawn((
                Node {
                    align_items: AlignItems::FlexEnd,
                    column_gap: px(self.long(1.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let picture = if lit { ink } else { CANDLE };
        let large = self.icon(large, 22.0, picture);
        self.commands.entity(mark).add_child(large);
        if let Some(small) = small {
            let small = self.icon(small, 10.0, picture);
            self.commands.entity(mark).add_child(small);
        }
        let size = self.type_of(NAME_PT);
        let text = words(
            self.commands,
            self.fonts,
            wheel_name(deed, self.lang),
            size,
            ink,
        );
        self.commands.entity(place).add_children(&[mark, text]);
        place
    }

    /// The middle: what the chosen deed does and the button that does it, or
    /// how one is chosen.
    fn middle(&mut self, chosen: Option<Action>) -> Entity {
        let (family, choice) = self.signs;
        let hub = disc(self.commands, self.long(HUB));
        let gap = px(self.long(8.0));
        self.commands
            .entity(hub)
            .insert(Part(None))
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.flex_direction = FlexDirection::Column;
                node.row_gap = gap;
            });
        if let Some(says) = chosen.and_then(does) {
            let size = self.type_of(SAYS_PT);
            let text = words(
                self.commands,
                self.fonts,
                says.text(self.lang),
                size,
                DOCK_INK,
            );
            let wide = px(self.long(HUB * 0.8));
            self.commands.entity(text).insert(Node {
                max_width: wide,
                ..default()
            });
            self.commands.entity(hub).add_child(text);
        }
        let (sign, says) = if chosen.is_some() {
            let button = Door::Shift.button(choice.side(family));
            (glyph::pad::button(button, family), Phrase::WheelLetsGo)
        } else {
            (glyph::pad::STICK, Phrase::WheelPush)
        };
        let row = self
            .commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(self.long(6.0)),
                    max_width: px(self.long(HUB * 0.86)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let size = self.type_of(NAME_PT);
        let cap = keycap(
            self.commands,
            self.fonts,
            &sign.to_string(),
            DOCK_GROUND,
            CANDLE,
            DOCK_EDGE,
            size,
        );
        let text = words(
            self.commands,
            self.fonts,
            says.text(self.lang),
            size,
            palette::CANDLE,
        );
        self.commands.entity(row).add_children(&[cap, text]);
        self.commands.entity(hub).add_child(row);
        hub
    }
}

/// The eight deeds round the middle, the chosen one filled.
pub(super) fn menu(
    wheel: Res<Wheel>,
    hand: crate::pad::InHand,
    fonts: Option<Res<UiFonts>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    (ui, windows): Scaled,
    standing: Query<(Entity, &Menu)>,
    mut commands: Commands,
) {
    let high = windows.single().map_or(720.0, Window::height);
    let ui = ui.map_or(1.0, |ui| ui.0.max(f32::EPSILON));
    let (by, foot) = stands(high, ui);
    let drawn = hand
        .signs()
        .filter(|_| wheel.open)
        .map(|signs| Menu(*wheel, signs, by));
    if standing.iter().any(|(_, menu)| Some(*menu) == drawn) {
        return;
    }
    for (menu, _) in &standing {
        commands.entity(menu).despawn();
    }
    let Some((fonts, drawn)) = fonts.zip(drawn) else {
        return;
    };
    let mut draws = Draws {
        commands: &mut commands,
        fonts: &fonts,
        lang: settings.map_or(Lang::En, |settings| Lang::of(&settings.lang)),
        signs: drawn.1,
        by,
        ui,
    };
    let across = draws.long(GROUND);
    let ground = disc(draws.commands, across);
    draws
        .commands
        .entity(ground)
        .insert(palette::elevation_sheet());
    if let Some(at) = wheel.at {
        draws.commands.entity(ground).insert(slice(at));
    }
    let mut parts: Vec<Entity> = (0..WHEEL.len()).map(|nth| draws.divider(nth)).collect();
    for (at, deed) in WHEEL.into_iter().enumerate() {
        parts.push(draws.deed(at, deed, wheel.at == Some(at)));
    }
    parts.push(draws.middle(wheel.at.map(|at| WHEEL[at])));
    draws.commands.entity(ground).add_children(&parts);
    commands
        .spawn((drawn, middle(px(foot / ui))))
        .add_child(ground);
}
