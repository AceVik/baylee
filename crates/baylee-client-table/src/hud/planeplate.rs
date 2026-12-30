//! The plane shares the arrangement switcher's row. Both it and the
//! sheet use the same live offer.

mod row;

use super::{
    Hint, HudRoot, MenuAction, MenuButton, UiFonts, glyph, icon_tf, palette, scale, seat_colour,
    seat_name, tf, tf_bold, tf_serif,
};
use crate::{Duel, cardtext::CardTexts, planeworld, textures::CardTextures, ui_button::UiButton};
use baylee_client_core::{
    Lang, Phrase,
    images::{ArtSize, ImageKey},
    planeworld::{Roll, face_name, plane},
};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_view::CardIdentity;
use bevy::{prelude::*, ui::ScrollPosition};
pub(crate) use row::clearance;

#[derive(Component)]
pub struct Plate;

#[derive(PartialEq)]
pub(crate) struct Reading {
    card: CardIdentity,
    controller: PlayerId,
    price: Option<(ObjectId, u32)>,
    rolls: [Option<Roll>; 3],
    remaining: Option<u32>,
    lang: Lang,
    words: u64,
    arrived: bool,
    still: Option<Handle<Image>>,
    pill: f32,
    inset: Vec2,
    window: Vec2,
    phone: bool,
    open: bool,
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Paper<'w, 's> {
    windows: Query<'w, 's, &'static Window>,
    ui: Option<Res<'w, UiScale>>,
    frame: Res<'w, crate::arrangement::ArrangementFrame>,
    edges: Option<Res<'w, scale::SafeEdges>>,
    faces: Res<'w, Assets<Font>>,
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
        let window = paper.windows.single().ok()?;
        let frame = &paper.frame;
        let phone = frame.class() == baylee_client_core::tableview::TableFrame::Phone;
        let pill = if phone || !frame.switchable() {
            0.
        } else {
            crate::arrangement::pill_width(
                crate::arrangement::pill_names(&duel, &paper.settings.table, frame),
                frame.compact_pill,
            ) + 6.
        };
        Some(Reading {
            card,
            controller: object.controller,
            price: planeworld::offer(&duel),
            rolls: duel.planes.rolls,
            remaining: duel.planes.remaining,
            lang: Lang::of(&paper.settings.lang),
            words: paper.texts.generation(),
            arrived: paper.textures.has_arrived(key),
            still: if duel.planes.open {
                duel.glass.poster(&duel)
            } else {
                None
            },
            window: scale::space(window, paper.ui.as_deref()),
            inset: paper.edges.as_deref().map_or(Vec2::ZERO, |e| {
                e.margin(window, paper.ui.as_deref().map_or(1., |s| s.0))
            }),
            pill,
            phone,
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
    let player = seat_name(read.lang, Some(statics), read.controller);
    let mut controller = Phrase::PlaneController.fill(read.lang, &[&player]);
    if let Some(number) = read.remaining {
        controller.push_str("   ·   ");
        controller.push_str(&Phrase::PlaneDeck.fill(read.lang, &[&number.to_string()]));
    }
    let page = Page {
        read,
        fonts: &paper.fonts,
        title: &text.name,
        image: read.arrived.then_some(image),
        rim: seat_colour(view.seat, Some(statics), read.controller),
        player: &player,
        controller,
    };
    let panel = if read.open {
        let rules = paper
            .texts
            .effect(read.card.index, read.card.face)
            .unwrap_or(text.oracle_text);
        page.sheet(&mut commands, &duel, &rules)
    } else {
        page.plate(
            &mut commands,
            &crate::face::Widths::of(paper.faces.get(&paper.fonts.bold)),
        )
    };
    commands.entity(panel).insert(Plate);
    super::add_child_if_alive(&mut commands, root, panel);
}

struct Page<'a> {
    read: &'a Reading,
    fonts: &'a UiFonts,
    title: &'a str,
    player: &'a str,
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
        } else if let Some(still) = &self.read.still {
            let landscape = commands
                .spawn((
                    Node {
                        width: px(width),
                        height: px(width * 9. / 16.),
                        ..default()
                    },
                    ImageNode::new(still.clone()),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(photo).add_child(landscape);
        } else {
            line(
                commands,
                photo,
                &glyph::GLOBE.to_string(),
                icon_tf(self.fonts, 40.),
                palette::CANDLE,
            );
        }
        photo
    }

    fn sheet(&self, commands: &mut Commands, duel: &Duel, rules: &str) -> Entity {
        let room = self.read.window;
        let w = (room.x - 2. * self.read.inset.x - 26.0).min(922.0);
        let h = (room.y - 2. * self.read.inset.y - 24.0).min(520.0);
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
                Pickable::default(),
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
        let fraction = if self.image.is_some() { 0.48 } else { 0.39 };
        let art_w = (w * fraction).min((h - 48.0) * 680.0 / 488.0).max(100.);
        let aspect = if self.image.is_none() && self.read.still.is_some() {
            9. / 16.
        } else {
            488. / 680.
        };
        let portrait = self.picture(commands, art_w, art_w * aspect);
        let copy = self.rules(commands, duel, rules, h - 36.);
        let close = self.close(commands);
        commands
            .entity(panel)
            .add_children(&[portrait, copy, close]);
        veil
    }

    fn rules(&self, commands: &mut Commands, duel: &Duel, rules: &str, height: f32) -> Entity {
        let lang = self.read.lang;
        let column = commands
            .spawn(Node {
                flex_grow: 1.,
                flex_basis: px(0),
                min_width: px(0),
                max_height: px(height),
                flex_direction: FlexDirection::Column,
                row_gap: px(14),
                ..default()
            })
            .id();
        let copy = commands
            .spawn((
                Node {
                    min_height: px(0),
                    overflow: Overflow::scroll_y(),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(9),
                    ..default()
                },
                super::Scrolls,
                ScrollPosition::default(),
                Pickable::default(),
            ))
            .id();
        commands.entity(column).add_child(copy);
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
        self.die(commands, column, true);
        column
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
                    width: px(55),
                    height: px(55),
                    flex_shrink: 0.,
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
