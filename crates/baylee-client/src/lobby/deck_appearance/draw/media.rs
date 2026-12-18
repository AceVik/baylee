//! The preview and each tile reserve their final space before any asset arrives.
use super::super::{Id, LoadReward};
use super::{
    Action, Book, Item, Kit, Page, Phrase, banner_preview, button, collection, controls, glyph,
    line, reward, stop, surfaces, tokens,
};
use crate::lobby::parts;
use bevy::prelude::*;
use bevy::ui::{ColorStop, LinearGradient};

#[derive(Component)]
pub(in crate::lobby::deck_appearance) struct Artwork {
    id: Id,
    large: bool,
    requested: Option<u64>,
}

// Retain only the visible page and its preview, including across redraws.
// A selection from another page can displace one of the four cached images.
#[derive(Default)]
pub(in crate::lobby::deck_appearance) struct Visible(
    Vec<(Id, baylee_account::advent::AssetMeta, Handle<Image>)>,
);

pub(in crate::lobby::deck_appearance) fn fill(
    mut commands: Commands,
    book: Res<Book>,
    page: Res<Page>,
    mut requests: MessageWriter<LoadReward>,
    mut pending: Query<(Entity, &mut Artwork)>,
    mut visible: Local<Visible>,
) {
    if !page.editing() || !page.authorized(&book) {
        visible.0.clear();
        return;
    }
    if pending.is_empty() {
        return;
    }
    if pending.iter().any(|(_, art)| art.requested.is_none()) {
        visible.0.retain(|(id, meta, _)| {
            pending.iter().any(|(_, art)| art.id == *id)
                && book
                    .inventory()
                    .iter()
                    .any(|i| i.id == *id && i.asset == *meta)
        });
    }
    for (entity, mut art) in &mut pending {
        if art.requested == Some(book.presentation_revision()) {
            continue;
        }
        art.requested = Some(book.presentation_revision());
        let Some(item) = book.inventory().iter().find(|i| i.id == art.id) else {
            continue;
        };
        let pinned = visible
            .0
            .iter()
            .find(|(id, meta, _)| *id == item.id && *meta == item.asset);
        let image = pinned.map(|(_, _, image)| image.clone()).or_else(|| {
            let handle = book.image(item.id)?.clone();
            visible.0.push((item.id, item.asset, handle.clone()));
            Some(handle)
        });
        if let Some(image) = image {
            let mut slot = commands.entity(entity);
            slot.remove::<Artwork>().despawn_children();
            if art.large {
                slot.insert(crate::event_cosmetics::CosmeticPreview::new(
                    image,
                    item.kind,
                    item.asset.tier,
                ));
            } else {
                slot.insert(ImageNode::new(image));
            }
        } else if book.image_error(item.id).is_none() {
            requests.write(LoadReward(item.id));
        }
    }
}

pub(super) fn label(c: &mut Commands, parent: Entity, kit: Kit, text: &str, size: f32, ink: Color) {
    let name = controls::label(c, kit, text, size, ink);
    c.entity(name)
        .insert(baylee_client_kit::elide::ElideText::new(text));
    c.entity(parent).add_child(name);
}

#[cfg(all(test, feature = "dev-control"))]
#[test]
fn arrival_fills_the_original_slot_and_preserves_its_geometry() {
    let mut app = App::new();
    app.init_resource::<Book>()
        .init_resource::<Page>()
        .add_message::<LoadReward>()
        .add_systems(Update, fill);
    app.world_mut().resource_mut::<Page>().dev_gallery();
    let slot = app
        .world_mut()
        .spawn((
            Node {
                width: percent(94),
                max_height: px(103),
                aspect_ratio: Some(5. / 7.),
                ..default()
            },
            Artwork {
                id: [2; 16],
                large: false,
                requested: None,
            },
        ))
        .id();
    app.update();
    let before = app.world().get::<Node>(slot).unwrap().clone();
    assert!(app.world().get::<ImageNode>(slot).is_none());
    let mut images = Assets::<Image>::default();
    app.world_mut()
        .resource_mut::<Book>()
        .seed_dev_lobby(&mut images);
    app.update();
    assert_eq!(app.world().get::<Node>(slot), Some(&before));
    assert!(app.world().get::<ImageNode>(slot).is_some());
    assert!(app.world().get::<Artwork>(slot).is_none());
    app.update();
    assert_eq!(app.world().get::<Node>(slot), Some(&before));
}

pub(super) fn artwork(c: &mut Commands, parent: Entity, kit: Kit, item: &Item, large: bool) {
    let ratio = f32::from(item.asset.width.max(1)) / f32::from(item.asset.height.max(1));
    let height = if large { 260. } else { 103. };
    let slot = c
        .spawn((
            Node {
                width: percent(94),
                max_width: kit.m.px(height * ratio),
                max_height: kit.m.px(height),
                aspect_ratio: Some(ratio),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(kit.m.px(if large { 10. } else { 5. })),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
            BackgroundColor(tokens::SKELETON),
            Artwork {
                id: item.id,
                large,
                requested: None,
            },
            surfaces::elevation_control(),
            ChildOf(parent),
        ))
        .id();
    if large {
        label(
            c,
            slot,
            kit,
            Phrase::AdventImageLoading.text(kit.lang()),
            kit.m.small,
            tokens::MUTED,
        );
    }
}

pub(super) fn preview_panel(c: &mut Commands, parent: Entity, kit: Kit, p: &Page, b: &Book) {
    let item = p
        .selected
        .and_then(|id| b.inventory().iter().find(|i| i.id == id));
    let accent = item.map_or(tokens::GOLD, |i| reward::tier(i.asset.tier).1);
    let frame = c
        .spawn((
            Node {
                width: percent(100),
                height: kit.m.px(384.),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(kit.m.px(15.)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::OPAQUE),
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::new(accent.with_alpha(0.18), percent(0)),
                ColorStop::new(tokens::MIST, percent(70)),
                ColorStop::new(tokens::OPAQUE, percent(100)),
            ])),
            BorderColor::all(accent.with_alpha(0.45)),
            surfaces::elevation_subcard(),
            ChildOf(parent),
        ))
        .id();
    let stage = c
        .spawn((
            Node {
                width: percent(100),
                height: kit.m.px(294.),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(8.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::horizontal(kit.m.px(8.)),
                ..default()
            },
            ChildOf(frame),
        ))
        .id();
    let Some(item) = item else {
        let mark = parts::marked_line(
            c,
            kit,
            glyph::ARTIST,
            if p.selected.is_none() {
                Phrase::DeckAppearanceDefault
            } else {
                Phrase::DeckAppearanceUnavailable
            }
            .text(kit.lang()),
            kit.m.text,
            tokens::GOLD,
        );
        c.entity(stage).add_child(mark);
        return;
    };
    if b.image_error(item.id).is_some() {
        line(c, stage, kit, Phrase::AdventImageFailed.text(kit.lang()));
        button(
            c,
            stage,
            kit,
            Phrase::DeckAppearanceRetry.text(kit.lang()),
            Action::RetryImage,
            stop("retry"),
            false,
        );
    } else if p.framing.is_some() {
        banner_preview(c, stage, kit, p);
    } else {
        artwork(c, stage, kit, item, true);
    }
    label(
        c,
        frame,
        kit,
        collection::title(item, kit.lang()),
        kit.m.head,
        tokens::INK,
    );
    let meta = parts::row(c, kit, true);
    c.entity(frame).add_child(meta);
    let (tier, ink) = reward::tier(item.asset.tier);
    let badge = parts::glyph_line(c, kit, glyph::DIAMOND, tier.text(kit.lang()), ink);
    c.entity(meta).add_child(badge);
    if let Some(source) = collection::source_label(item.source, kit.lang()) {
        label(c, meta, kit, &source, kit.m.small, tokens::MUTED);
    }
}
