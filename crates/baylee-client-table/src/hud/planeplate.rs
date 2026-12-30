//! A plane lies across its plate. The die, result and controller have their
//! own ground and never cover a printing.
use super::{
    CardLens, CardTextures, Hint, HudRoot, LogLink, MenuAction, MenuButton, UiFonts, glyph,
    icon_tf, palette, scale, seat_colour, seat_name, tf, tf_bold, tf_serif,
};
use crate::{Duel, cardtext::CardTexts, planeworld, ui_button::UiButton};
use baylee_client_core::{
    Lang, Phrase,
    images::{ArtSize, ImageKey},
    planeworld::{Roll, face_name, plane},
};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_view::CardIdentity;
use bevy::prelude::*;

#[derive(Component)]
pub(crate) struct Plate;

#[derive(PartialEq)]
pub(crate) struct Reading {
    card: CardIdentity,
    controller: PlayerId,
    price: Option<(ObjectId, u32)>,
    rolls: [Option<Roll>; 3],
    badge: Option<Roll>,
    lang: Lang,
    words: u64,
    arrived: bool,
    window: Vec2,
    phone: bool,
    open: bool,
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Paper<'w, 's> {
    windows: Query<'w, 's, &'static Window>,
    ui: Option<Res<'w, UiScale>>,
    input: Option<Res<'w, crate::shellkit::InputClass>>,
    fonts: Res<'w, UiFonts>,
    texts: Res<'w, CardTexts>,
    settings: Res<'w, crate::settings::ClientSettings>,
    textures: ResMut<'w, CardTextures>,
    assets: Res<'w, AssetServer>,
}

pub(crate) fn sync(
    mut commands: Commands,
    duel: Res<Duel>,
    mut paper: Paper,
    roots: Query<Entity, With<HudRoot>>,
    plates: Query<Entity, With<Plate>>,
    mut last: Local<Option<Reading>>,
) {
    let next = duel.view.as_ref().and_then(plane).and_then(|object| {
        let card = object.card?;
        let key = ImageKey::of(card, ArtSize::Normal);
        Some(Reading {
            card,
            controller: object.controller,
            price: planeworld::offer(&duel),
            rolls: duel.planes.rolls,
            badge: duel.planes.badge(),
            lang: Lang::of(&paper.settings.lang),
            words: paper.texts.generation(),
            arrived: paper.textures.has_arrived(key),
            window: scale::window_space(&paper.windows, paper.ui.as_deref())?,
            phone: super::stands_as_a_phone(&duel, paper.input.as_deref()),
            open: duel.planes.open,
        })
    });
    if *last == next && plates.is_empty() == next.is_none() {
        return;
    }
    *last = next;
    for entity in &plates {
        commands.entity(entity).try_despawn();
    }
    let (Some(read), Ok(root), Some(statics), Some(view)) = (
        last.as_ref(),
        roots.single(),
        duel.display_statics(),
        duel.view.as_ref(),
    ) else {
        return;
    };
    let text = paper.texts.face(read.card.index, read.card.face);
    let Some(text) = text else {
        return;
    };
    let image = paper.textures.get(
        ImageKey::of(read.card, ArtSize::Normal),
        statics,
        &paper.assets,
    );
    let page = Page {
        read,
        fonts: &paper.fonts,
        title: &text.name,
        image: read.arrived.then_some(image),
        rim: seat_colour(view.seat, Some(statics), read.controller),
        controller: Phrase::PlaneController.fill(
            read.lang,
            &[&seat_name(read.lang, Some(statics), read.controller)],
        ),
    };
    let panel = if read.open {
        let rules = paper
            .texts
            .effect(read.card.index, read.card.face)
            .unwrap_or(text.oracle_text);
        page.sheet(&mut commands, &duel, &rules)
    } else {
        page.plate(&mut commands)
    };
    commands.entity(panel).insert(Plate);
    super::add_child_if_alive(&mut commands, root, panel);
}

struct Page<'a> {
    read: &'a Reading,
    fonts: &'a UiFonts,
    title: &'a str,
    image: Option<Handle<Image>>,
    rim: Color,
    controller: String,
}

fn line(commands: &mut Commands, parent: Entity, word: &str, font: TextFont, ink: Color) {
    let label = commands
        .spawn((Text::new(word), font, TextColor(ink), Pickable::IGNORE))
        .id();
    commands.entity(parent).add_child(label);
}

fn tile(commands: &mut Commands, node: Node, edge: Color) -> Entity {
    commands
        .spawn((
            node,
            BorderColor::all(edge),
            BackgroundColor(palette::DOCK_GROUND),
            BoxShadow::new(Color::BLACK.with_alpha(0.52), px(0), px(4), px(1), px(12)),
        ))
        .id()
}

impl Page<'_> {
    fn picture(&self, commands: &mut Commands, width: f32, height: f32) -> Entity {
        let photo = tile(
            commands,
            Node {
                width: px(width + 4.0),
                height: px(height + 4.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(7)),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                ..default()
            },
            self.rim,
        );
        if let Some(image) = &self.image {
            let card = commands
                .spawn((
                    Node {
                        width: px(height),
                        height: px(width),
                        flex_shrink: 0.,
                        ..default()
                    },
                    ImageNode::new(image.clone()),
                    UiTransform::from_rotation(Rot2::degrees(90.0)),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(photo).add_child(card);
        } else if self.read.phone && !self.read.open {
            line(
                commands,
                photo,
                &glyph::GLOBE.to_string(),
                icon_tf(self.fonts, 23.0),
                palette::CANDLE,
            );
        } else {
            line(
                commands,
                photo,
                self.title,
                tf_serif(self.fonts, if self.read.open { 21.0 } else { 15.0 }, 700),
                palette::DOCK_INK,
            );
            if !self.read.open {
                line(
                    commands,
                    photo,
                    &self.controller,
                    tf(self.fonts, 11.0),
                    palette::PARCHMENT,
                );
            }
        }
        photo
    }

    fn plate(&self, commands: &mut Commands) -> Entity {
        let phone = self.read.phone;
        let width = if phone { 64.0 } else { 220.0 };
        let height = if !phone && self.image.is_none() {
            66.0
        } else {
            width * 488.0 / 680.0
        };
        let total = width + if phone { 4.0 } else { 116.0 };
        let panel = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px(if phone { 60.0 } else { 10.0 }),
                    left: if phone {
                        Val::Auto
                    } else {
                        px((self.read.window.x - total) * 0.5)
                    },
                    right: if phone { px(9) } else { Val::Auto },
                    column_gap: px(6),
                    align_items: AlignItems::Center,
                    ..default()
                },
                ZIndex(super::Z_STACK),
                Pickable::IGNORE,
            ))
            .id();
        let card = self.picture(commands, width, height);
        commands.entity(card).insert((
            UiButton,
            MenuButton {
                action: MenuAction::TogglePlane,
            },
            LogLink {
                card: Some(self.read.card),
                token: None,
            },
            CardLens,
            Hint(format!("{} · {}", self.title, self.controller)),
        ));
        commands.entity(panel).add_child(card);
        if !phone {
            let side = tile(
                commands,
                Node {
                    width: px(106),
                    padding: UiRect::all(px(5)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(8)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(4),
                    ..default()
                },
                palette::DOCK_EDGE,
            );
            if self.image.is_some() {
                line(
                    commands,
                    side,
                    &self.controller,
                    tf(self.fonts, 11.),
                    palette::DOCK_INK,
                );
            }
            self.die(commands, side);
            if let Some(roll) = self.read.badge {
                line(
                    commands,
                    side,
                    face_name(roll.face).text(self.read.lang),
                    tf_bold(self.fonts, 12.),
                    palette::CANDLE,
                );
            }
            commands.entity(panel).add_child(side);
        }
        panel
    }

    fn die(&self, commands: &mut Commands, parent: Entity) {
        let lang = self.read.lang;
        let available = self.read.price;
        let button = commands
            .spawn((
                UiButton,
                Node {
                    min_height: px(50),
                    min_width: px(86),
                    padding: UiRect::axes(px(6), px(4)),
                    border_radius: BorderRadius::all(px(6)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: px(5),
                    ..default()
                },
                BackgroundColor(if available.is_some() {
                    palette::CANDLE
                } else {
                    Color::srgb(0.13, 0.16, 0.18)
                }),
            ))
            .id();
        let ink = if available.is_some() {
            palette::PARCHMENT_INK
        } else {
            palette::PARCHMENT
        };
        line(
            commands,
            button,
            &glyph::DICE.to_string(),
            icon_tf(self.fonts, 17.0),
            ink,
        );
        if let Some((id, cost)) = available {
            commands.entity(button).insert((
                MenuButton {
                    action: MenuAction::RollPlanarDie(id, cost),
                },
                Hint(planeworld::roll_label(lang, cost)),
            ));
            if cost == 0 {
                line(
                    commands,
                    button,
                    Phrase::PlaneRollFree.text(lang),
                    tf_bold(self.fonts, 11.5),
                    ink,
                );
            } else {
                let pip = commands
                    .spawn((
                        Node {
                            min_width: px(25),
                            height: px(25),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border_radius: BorderRadius::all(percent(50)),
                            ..default()
                        },
                        BackgroundColor(palette::DOCK_INK),
                        Pickable::IGNORE,
                    ))
                    .id();
                line(
                    commands,
                    pip,
                    &cost.to_string(),
                    tf_bold(self.fonts, 14.),
                    ink,
                );
                commands.entity(button).add_child(pip);
            }
        } else {
            commands.entity(button).insert((
                bevy::ui::InteractionDisabled,
                Hint(Phrase::PlaneRollWhy.text(lang).to_owned()),
            ));
            line(
                commands,
                button,
                Phrase::PlaneRoll.text(lang),
                tf_bold(self.fonts, 11.),
                ink,
            );
        }
        commands.entity(parent).add_child(button);
    }

    fn sheet(&self, commands: &mut Commands, duel: &Duel, rules: &str) -> Entity {
        let room = self.read.window;
        let w = (room.x - 26.0).min(922.0);
        let h = (room.y - 24.0).min(520.0);
        let veil = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                ZIndex(super::Z_MENU),
                BackgroundColor(Color::BLACK.with_alpha(0.63)),
            ))
            .id();
        let panel = tile(
            commands,
            Node {
                width: px(w),
                max_height: px(h),
                padding: UiRect::all(px(16)),
                column_gap: px(20),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(14)),
                align_items: AlignItems::Center,
                ..default()
            },
            self.rim,
        );
        commands.entity(veil).add_child(panel);
        let art_w = (w * 0.39).min((h - 132.0) * 680.0 / 488.0).max(100.);
        let portrait = commands
            .spawn(Node {
                width: px(art_w + 4.),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                align_items: AlignItems::Center,
                ..default()
            })
            .id();
        let picture = self.picture(commands, art_w, art_w * 488.0 / 680.0);
        commands.entity(portrait).add_child(picture);
        self.die(commands, portrait);
        let copy = self.rules(commands, duel, rules, w - art_w - 115.);
        let close = self.close(commands);
        commands
            .entity(panel)
            .add_children(&[portrait, copy, close]);
        veil
    }

    fn rules(&self, commands: &mut Commands, duel: &Duel, rules: &str, width: f32) -> Entity {
        let lang = self.read.lang;
        let copy = commands
            .spawn(Node {
                width: px(width),
                flex_direction: FlexDirection::Column,
                row_gap: px(9),
                ..default()
            })
            .id();
        line(
            commands,
            copy,
            self.title,
            tf_serif(self.fonts, 21., 700),
            palette::DOCK_INK,
        );
        line(
            commands,
            copy,
            &self.controller,
            tf_bold(self.fonts, 13.),
            palette::CANDLE,
        );
        line(
            commands,
            copy,
            rules,
            tf_serif(self.fonts, 14., 400),
            palette::DOCK_INK,
        );
        line(
            commands,
            copy,
            Phrase::PlaneDice.text(lang),
            tf(self.fonts, 12.),
            palette::PARCHMENT,
        );
        if self.read.price.is_none() {
            line(
                commands,
                copy,
                Phrase::PlaneRollWhy.text(lang),
                tf(self.fonts, 12.),
                palette::PARCHMENT,
            );
        }
        for roll in self.read.rolls.iter().flatten() {
            let who = seat_name(lang, duel.display_statics(), roll.player);
            let result = face_name(roll.face).text(lang);
            line(
                commands,
                copy,
                &format!("{who} · {result}"),
                tf_bold(self.fonts, 12.),
                palette::DOCK_INK,
            );
        }
        copy
    }

    fn close(&self, commands: &mut Commands) -> Entity {
        let close = commands
            .spawn((
                UiButton,
                MenuButton {
                    action: MenuAction::TogglePlane,
                },
                Node {
                    align_self: AlignSelf::FlexStart,
                    width: px(48),
                    height: px(48),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .id();
        line(
            commands,
            close,
            &glyph::CLOSE.to_string(),
            icon_tf(self.fonts, 20.),
            palette::DOCK_INK,
        );
        close
    }
}
