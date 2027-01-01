//! Administration pictures come from other parts of the client. A plate
//! owns its decoding job and its texture. A portrait borrows the cache's
//! texture only while it belongs to the exact Central handle on the page.

use super::blocks::{self, Room};
use super::{Action, Page, code, look::Preview, stops};
use crate::hud::{UiFonts, glyph};
use crate::lobby::{LobbyState, advent::Book};
use crate::shellkit::avatar::Portraits;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::Stop;
use crate::shellkit::{px_fixed, surfaces, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::desk::sheet::PictureSource;
use baylee_client_kit::fonts::tf;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future::poll_once};
use std::sync::Arc;

#[cfg(test)]
mod tests;

fn decode(bytes: &[u8]) -> Option<Image> {
    let rgba = crate::account::desk::photo::read(bytes).ok()?;
    Some(Image::from_dynamic(rgba.into(), true, default()))
}

#[derive(Component)]
pub(super) enum Source {
    Waiting(Arc<[u8]>),
    Reading(Task<Option<Image>>),
    Cached(PictureSource, Option<AssetId<Image>>),
}

fn cached<'a>(
    source: &PictureSource,
    portraits: Option<&'a Portraits>,
    book: Option<&'a Book>,
    lobby: &LobbyState,
) -> Option<(&'a Handle<Image>, UVec2)> {
    match source {
        PictureSource::Portrait(name) => Some((&portraits?.portrait(name)?.image, UVec2::ONE)),
        PictureSource::Sleeve(id) => {
            let book = book.filter(|b| lobby.central_handle().is_some_and(|h| b.belongs_to(&h)))?;
            let sleeve = book
                .inventory()
                .iter()
                .find(|item| item.id == *id && item.kind == baylee_account::advent::Kind::Sleeve)?;
            let meta = sleeve.asset;
            Some((
                book.image(*id)?,
                UVec2::new(meta.width.into(), meta.height.into()),
            ))
        }
        PictureSource::Bytes(_) => None,
    }
}

#[derive(Component)]
pub(super) struct Plate {
    button: Entity,
    stop: Stop,
    space: Vec2,
    lang: Lang,
    small: f32,
    ink: Color,
}

fn fit(space: Vec2, pixels: UVec2) -> Vec2 {
    let size = pixels.max(UVec2::ONE).as_vec2();
    size * (space / size).min_element()
}

pub(super) fn draw(
    commands: &mut Commands,
    room: Room,
    source: &PictureSource,
    alt: &str,
    at: usize,
) -> Entity {
    let kit = room.kit;
    let card = blocks::card(commands, kit);
    let lang = kit.lang();
    let width = (room.wide - blocks::rim(kit)).max(kit.m.hit);
    let (source, height) = match source {
        PictureSource::Bytes(bytes) => (
            Source::Waiting(Arc::clone(bytes)),
            (width * 0.6).clamp(kit.m.hit, 320.0),
        ),
        PictureSource::Portrait(_) | PictureSource::Sleeve(_) => {
            commands
                .entity(card)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.display = Display::None;
                });
            let height = if matches!(source, PictureSource::Portrait(_)) {
                160.0
            } else {
                320.0
            };
            (Source::Cached(source.clone(), None), width.min(height))
        }
    };
    let button = commands
        .spawn((
            Node {
                width: percent(100),
                height: px_fixed(height),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::default(),
            BackgroundColor(kit.look().opaque),
        ))
        .with_child((
            Text::new(Phrase::ManagePictureReading.text(lang)),
            tf(kit.fonts, kit.m.small),
            TextColor(kit.look().muted),
            Pickable::IGNORE,
        ))
        .id();
    controls::attach_tooltip(commands, button, kit, Phrase::ManagePictureOpen.text(lang));
    let caption = commands
        .spawn((
            Text::new(alt),
            tf(kit.fonts, kit.m.small),
            TextColor(kit.look().ink),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(card)
        .insert((
            source,
            Plate {
                button,
                stop: stops::on_page(stops::part(at).head),
                space: Vec2::new(width, height),
                lang,
                small: kit.m.small,
                ink: kit.look().ink,
            },
        ))
        .add_children(&[button, caption]);
    card
}

impl Plate {
    fn show(&self, commands: &mut Commands, image: Handle<Image>, size: UVec2) {
        let fit = fit(self.space, size);
        commands
            .entity(self.button)
            .despawn_children()
            .insert((
                Action::Look(Preview::Picture(image.clone(), size)),
                self.stop,
            ))
            .with_child((
                Node {
                    width: px_fixed(fit.x),
                    height: px_fixed(fit.y),
                    flex_shrink: 0.0,
                    ..default()
                },
                ImageNode::new(image),
                Pickable::IGNORE,
            ));
    }
}

pub(super) fn update(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    mut images: Option<ResMut<Assets<Image>>>,
    (portraits, book, lobby): (Option<Res<Portraits>>, Option<Res<Book>>, Res<LobbyState>),
    mut plates: Query<(Entity, &Plate, &mut Source, &mut Node)>,
    mut page: ResMut<Page>,
) {
    // At most one photo's worth of decoder scratch space at once.
    let mut busy = plates
        .iter()
        .any(|(_, _, source, _)| matches!(source, Source::Reading(_)));
    for (card, plate, mut source, mut node) in &mut plates {
        match source.bypass_change_detection() {
            Source::Waiting(bytes) => {
                if !busy {
                    let bytes = Arc::clone(bytes);
                    let task = AsyncComputeTaskPool::get().spawn(async move {
                        std::panic::catch_unwind(|| decode(&bytes)).unwrap_or_default()
                    });
                    *source = Source::Reading(task);
                    busy = true;
                }
            }
            Source::Reading(task) => {
                let Some(result) = block_on(poll_once(task)) else {
                    continue;
                };
                commands.entity(card).remove::<Source>();
                if let (Some(image), Some(images)) = (result, images.as_mut()) {
                    let size = image.size();
                    plate.show(&mut commands, images.add(image), size);
                } else {
                    commands
                        .entity(plate.button)
                        .despawn_children()
                        .remove::<controls::Tooltip>()
                        .with_child((
                            Text::new(Phrase::ManagePictureFailed.text(plate.lang)),
                            tf(&fonts, plate.small),
                            TextColor(plate.ink),
                            Pickable::IGNORE,
                        ));
                }
            }
            Source::Cached(request, shown) => {
                let image = cached(request, portraits.as_deref(), book.as_deref(), &lobby);
                let next = image.map(|(handle, _)| handle.id());
                if *shown == next {
                    continue;
                }
                if let Some(Preview::Picture(was, _)) = &page.preview
                    && *shown == Some(was.id())
                {
                    page.preview = None;
                }
                *shown = next;
                if let Some((image, size)) = image {
                    node.display = Display::Flex;
                    plate.show(&mut commands, image.clone(), size);
                } else {
                    node.display = Display::None;
                    commands
                        .entity(plate.button)
                        .despawn_children()
                        .remove::<(Action, Stop)>();
                }
            }
        }
    }
}

#[derive(Component)]
pub(super) struct Stage {
    image: Entity,
    size: UVec2,
    offset: Vec2,
}

fn drag(event: On<PointerDrag>, scale: Option<Res<UiScale>>, mut stages: Query<&mut Stage>) {
    if let Ok(mut stage) = stages.single_mut() {
        stage.offset += event.delta / scale.as_deref().map_or(1.0, |s| s.0);
    }
}

fn clamp(offset: Vec2, space: Vec2, size: Vec2) -> Vec2 {
    let limit = ((size - space) * 0.5).max(Vec2::ZERO);
    offset.clamp(-limit, limit)
}

pub(super) fn position(
    page: Res<Page>,
    mut stages: Query<(&mut Stage, &ComputedNode)>,
    mut images: Query<(&mut Node, &mut UiTransform)>,
) {
    let Ok((mut stage, viewport)) = stages.single_mut() else {
        return;
    };
    let Ok((mut node, mut transform)) = images.get_mut(stage.image) else {
        return;
    };
    let space = viewport.size() * viewport.inverse_scale_factor();
    let size = fit(space, stage.size);
    let zoom = 1.0 + f32::from(page.zoom) * 0.5;
    let offset = clamp(stage.offset, space, size * zoom);
    if stage.offset != offset {
        stage.offset = offset;
    }
    if (node.width, node.height) != (px_fixed(size.x), px_fixed(size.y)) {
        node.width = px_fixed(size.x);
        node.height = px_fixed(size.y);
    }
    transform.set_if_neq(UiTransform {
        scale: Vec2::splat(zoom),
        translation: Val2::px(offset.x, offset.y),
        ..default()
    });
}

pub(super) fn large(
    commands: &mut Commands,
    kit: Kit,
    image: &Handle<Image>,
    size: UVec2,
) -> Entity {
    let surface = surfaces::dialog(
        commands,
        kit,
        percent(94),
        kit.look().border,
        Action::Nothing,
    );
    commands
        .entity(surface)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.height = percent(94);
        });
    let image = commands
        .spawn((
            ImageNode::new(image.clone()),
            Node {
                width: px_fixed(0.0),
                height: px_fixed(0.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let stage = commands
        .spawn((
            Stage {
                image,
                size,
                offset: Vec2::ZERO,
            },
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_height: px_fixed(0.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::default(),
            BackgroundColor(kit.look().opaque),
        ))
        .observe(drag)
        .add_child(image)
        .id();
    let mut buttons = Vec::new();
    for (icon, label, action, id) in [
        (
            glyph::MINUS,
            Phrase::ManageZoomOut,
            Action::Zoom(false),
            "pick0",
        ),
        (
            glyph::PLUS,
            Phrase::ManageZoomIn,
            Action::Zoom(true),
            "pick1",
        ),
        (glyph::CLOSE, Phrase::SheetClose, Action::Dismiss, "cancel"),
    ] {
        let button = controls::button_compact_squared(
            commands,
            kit,
            Some(icon),
            "",
            Weight::Secondary,
            Live::Yes,
            (action, Stop::new(stops::QUESTION.name, id)),
        );
        code::touch(commands, button, kit);
        controls::attach_tooltip(commands, button, kit, label.text(kit.lang()));
        buttons.push(button);
    }
    let bar = surfaces::dialog_button_row(commands, kit, &buttons);
    commands.entity(surface).add_children(&[stage, bar]);
    surfaces::scrim(
        commands,
        kit,
        tokens::z::SHEET + 2,
        Action::Dismiss,
        surface,
    )
}
