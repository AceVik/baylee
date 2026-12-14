//! Adventure keeps the shell's reading glass. The gold edge, corner mounts
//! and inset portraits sit on top of it and never take pointer focus.

use super::Canvas;
use baylee_client_kit::{glyph, px_fixed, tokens};
use baylee_world_protocol::{Item, People, Slot};
use bevy::{
    prelude::*,
    ui::{ColorStop, LinearGradient, UiTransform},
};

const BRASS: Color = Color::srgb(0.69, 0.51, 0.28);
const BRONZE: Color = Color::srgb(0.33, 0.23, 0.15);

pub(crate) fn rim() -> BorderColor {
    BorderColor {
        top: Color::srgb(0.86, 0.73, 0.48),
        right: BRONZE,
        bottom: Color::srgb(0.43, 0.31, 0.20),
        left: BRASS,
    }
}

pub(crate) fn hairline() -> BackgroundGradient {
    BackgroundGradient::from(LinearGradient::to_right(vec![
        ColorStop::percent(BRASS.with_alpha(0.08), 0.),
        ColorStop::percent(BRASS.with_alpha(0.8), 36.),
        ColorStop::percent(tokens::GOLD, 50.),
        ColorStop::percent(BRASS.with_alpha(0.8), 64.),
        ColorStop::percent(BRASS.with_alpha(0.08), 100.),
    ]))
}

impl Canvas<'_, '_, '_> {
    pub(crate) fn engrave(&mut self, pane: Entity) {
        let m = self.kit.m;
        let trim = m.px(5.);
        let frame = self.node(
            pane,
            Node {
                position_type: PositionType::Absolute,
                top: trim,
                right: trim,
                bottom: trim,
                left: trim,
                border: UiRect::all(px_fixed(1.)),
                ..default()
            },
        );
        self.cmd
            .entity(frame)
            .insert(BorderColor::all(BRASS.with_alpha(0.42)));
        for (x, y) in [(0., 0.), (0., 100.), (100., 0.), (100., 100.)] {
            self.cmd.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(y),
                    left: Val::Percent(x),
                    margin: UiRect::all(m.px(-4.)),
                    width: m.px(8.),
                    height: m.px(8.),
                    border: UiRect::all(px_fixed(1.)),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::radians(std::f32::consts::FRAC_PI_4)),
                BackgroundColor(BRONZE),
                rim(),
                Pickable::IGNORE,
                ChildOf(frame),
            ));
        }
    }

    pub(crate) fn portrait(&mut self, parent: Entity, people: People, side: f32) {
        let image = ImageNode::new(self.art.portrait(people));
        self.mount(parent, side, 10., image);
    }

    /// The portrait and the conversation always refer to the same NPC.
    pub(crate) fn speaker_text(&mut self, parent: Entity, id: u16) -> Entity {
        let Some(art) = self.speaker.filter(|portrait| portrait.id == id) else {
            return parent;
        };
        let m = self.kit.m;
        let narrow = self.size.x * 0.48 < m.scaled(400.);
        let side = if narrow { 88. } else { 146. };
        let row = self.row(parent, 14.);
        let frame = self.mount(row, side, 9., ImageNode::new(art.image.clone()));
        self.cmd
            .entity(frame)
            .insert(BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::percent(Color::srgb(0.25, 0.27, 0.31), 0.),
                ColorStop::percent(Color::srgb(0.105, 0.155, 0.20), 60.),
                ColorStop::percent(tokens::OPAQUE, 100.),
            ])));
        self.column(row, 8.)
    }

    pub(crate) fn item_art(&mut self, parent: Entity, item: Item, side: f32, available: bool) {
        let mut image = ImageNode::new(self.art.item(item));
        if !available {
            image.color = Color::srgba(0.81, 0.84, 0.88, 0.62);
        }
        let frame = self.mount(parent, side, 5., image);
        let grade = crate::projection::rarity_color(item.rarity());
        self.cmd.entity(frame).insert((
            BorderColor::all(grade.with_alpha(if available { 0.96 } else { 0.51 })),
            BackgroundColor(grade.with_alpha(if available { 0.28 } else { 0.09 })),
        ));
        if !available {
            let m = self.kit.m;
            let seal = self.node(
                frame,
                Node {
                    position_type: PositionType::Absolute,
                    right: m.px(-4.),
                    top: m.px(-4.),
                    width: m.px(22.),
                    height: m.px(22.),
                    border_radius: BorderRadius::MAX,
                    border: UiRect::all(px_fixed(1.)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            );
            self.cmd
                .entity(seal)
                .insert((BackgroundColor(tokens::OPAQUE), rim()));
            self.icon(seal, glyph::LOCK, m.small * 0.88, tokens::SILVER);
        }
    }

    pub(crate) fn empty_slot(&mut self, parent: Entity, slot: Slot, side: f32) {
        let symbol = match slot {
            Slot::Ring | Slot::Cargo => glyph::DIAMOND,
            Slot::Neck => glyph::SUN,
            Slot::Feet => glyph::AWAY,
            Slot::Head => glyph::CROWN,
            Slot::Shoulders => glyph::SHIELD,
        };
        let frame = self.setting(parent, side, BorderRadius::all(self.kit.m.px(5.)));
        self.icon(frame, symbol, self.kit.m.scaled(side * 0.37), BRASS);
    }

    fn mount(&mut self, parent: Entity, side: f32, curve: f32, image: ImageNode) -> Entity {
        let radius = BorderRadius::all(self.kit.m.px(curve));
        let frame = self.setting(parent, side, radius);
        self.cmd.spawn((
            image,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                border_radius: radius,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(frame),
        ));
        frame
    }

    fn setting(&mut self, parent: Entity, side: f32, radius: BorderRadius) -> Entity {
        let m = self.kit.m;
        let frame = self.node(
            parent,
            Node {
                width: m.px(side),
                height: m.px(side),
                flex_shrink: 0.,
                padding: UiRect::all(m.px(2.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: radius,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
        self.cmd
            .entity(frame)
            .insert((BackgroundColor(tokens::OPAQUE), rim()));
        frame
    }
}
