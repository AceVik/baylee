//! A private deck banner uses an earned sleeve or playmat. It never crops
//! Scryfall artwork or changes which cosmetic the player wears in a game.
use super::{Book, Id, LoadReward, LobbyState, Page};
use crate::{
    prefs::Prefs,
    shellkit::tokens,
};
use baylee_account::advent::AssetMeta;
use baylee_client_core::lobby::shelf::labels::Banner;
use bevy::prelude::*;
use bevy::ui::CalculatedClip;

#[derive(Clone, Copy)]
pub(super) struct Framing {
    original: Option<Banner>,
    x: u8,
    y: u8,
    close: bool,
}

impl Page {
    pub(super) fn begin_banner(&mut self, prefs: &Prefs, images: &mut MessageWriter<LoadReward>) {
        let Some(deck) = &self.deck else { return };
        let original = prefs
            .all()
            .deck_labels
            .get(&deck.id.to_string())
            .and_then(|l| l.banner);
        self.start_frame(original);
        self.gallery_index = None;
        self.problem = None;
        self.saved = false;
        if let Some(id) = self.selected {
            images.write(LoadReward(id));
        }
    }

    pub(super) fn banner_item(&self) -> Option<Id> {
        self.framing?.original.map(|banner| banner.item)
    }

    pub(super) fn reset_banner(&mut self) {
        self.start_frame(self.framing.and_then(|frame| frame.original));
    }

    fn start_frame(&mut self, original: Option<Banner>) {
        self.framing = Some(Framing {
            original,
            x: original.map_or(50, |b| b.x.min(100)),
            y: original.map_or(50, |b| b.y.min(100)),
            close: original.is_some_and(|b| b.close),
        });
        self.selected = original.map(|b| b.item);
    }

    pub(super) fn current_banner(&self) -> Option<Banner> {
        let f = self.framing?;
        Some(Banner {
            item: self.selected?,
            x: f.x,
            y: f.y,
            close: f.close,
        })
    }

    pub(super) fn matches_banner(&self) -> bool {
        self.framing
            .is_some_and(|f| f.original == self.current_banner())
    }

    pub(super) fn shift(&mut self, x: i8, y: i8) {
        if let Some(f) = self.framing.as_mut() {
            f.x = f.x.saturating_add_signed(x).min(100);
            f.y = f.y.saturating_add_signed(y).min(100);
            self.saved = false;
        }
    }

    pub(super) fn zoom(&mut self) {
        if let Some(f) = self.framing.as_mut() {
            f.close = !f.close;
            self.saved = false;
        }
    }

    /// The small image cache may have evicted a visible banner. Ownership
    /// comes from the current inventory, independent of the cache contents.
    pub(super) fn can_apply_banner(&self, book: &Book) -> bool {
        self.editing()
            && self.framing.is_some()
            && self.selected.is_none_or(|id| {
                book.image_error(id).is_none() && book.inventory().iter().any(|r| r.id == id)
            })
    }

    pub(super) fn save_banner(&mut self, book: &Book, prefs: &mut Prefs) {
        let Some(deck) = &self.deck else { return };
        if !self.can_apply_banner(book) {
            return;
        }
        let id = deck.id.to_string();
        let banner = self.current_banner();
        if prefs.all().deck_labels.get(&id).and_then(|l| l.banner)
            != self.framing.and_then(|f| f.original)
        {
            self.problem = Some(baylee_account::Error::Conflict);
            return;
        }
        prefs
            .edit()
            .edit_labels(&id, |labels| labels.banner = banner);
        if let Some(f) = self.framing.as_mut() {
            f.original = banner;
        }
        self.saved = true;
    }
}

/// Fit without stretching, then move the available crop window between
/// the image edges. No bytes are modified and the full source stays cached.
fn crop(banner: Banner, size: Vec2, target: Vec2) -> Rect {
    let scale = (size / target).min_element() / if banner.close { 1.65 } else { 1.0 };
    let window = (target * scale).min(size);
    let point = Vec2::new(f32::from(banner.x.min(100)), f32::from(banner.y.min(100))) * 0.01;
    let min = (size - window) * point;
    Rect {
        min,
        max: (min + window).min(size),
    }
}

#[derive(Component)]
pub(in crate::lobby) struct Strip {
    banner: Banner,
    /// Retry after the bounded media queue makes progress.
    requested: Option<u64>,
    /// The inventory cache only keeps the last four owned images. A visible
    /// strip can continue showing its own handle after cache eviction.
    displayed: Option<AssetMeta>,
}

/// Lays a banner in: how wide it may get, and how round its corners are.
pub(in crate::lobby) fn attach(
    c: &mut Commands,
    parent: Entity,
    (most, round): (Val, Val),
    banner: Banner,
) {
    let node = c
        .spawn((
            Strip {
                banner,
                requested: None,
                displayed: None,
            },
            Node {
                width: percent(100),
                max_width: most,
                aspect_ratio: Some(4.0),
                align_self: AlignSelf::Center,
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(round),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tokens::OPAQUE),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(parent).add_child(node);
}

/// Crop only assets still owned by this exact signed-in account. A newly
/// measured strip uses its actual size, including after a viewport resize.
#[allow(clippy::type_complexity)] // The layout and clip of the same visible image.
pub(super) fn paint(
    mut commands: Commands,
    lobby: Res<LobbyState>,
    book: Res<Book>,
    mut images: MessageWriter<LoadReward>,
    mut strips: Query<(
        Entity,
        &ComputedNode,
        &UiGlobalTransform,
        Option<&CalculatedClip>,
        &mut Strip,
        Option<&ImageNode>,
    )>,
) {
    if strips.is_empty() {
        return;
    }
    let active = lobby.central_handle().is_some_and(|h| book.belongs_to(&h));
    #[cfg(feature = "dev-control")]
    let active = active || book.dev_prize(2).is_some();
    for (entity, node, place, clip, mut strip, current) in &mut strips {
        let target = node.size();
        let bounds = Rect::from_center_size(place.translation, target);
        let visible = active
            && target.min_element() > 0.0
            && clip
                .and_then(crate::shellkit::clip_bounds)
                .is_none_or(|viewport| !bounds.intersect(viewport).is_empty());
        let id: Id = strip.banner.item;
        let Some(item) = visible
            .then(|| book.inventory().iter().find(|r| r.id == id))
            .flatten()
        else {
            if current.is_some() {
                commands.entity(entity).try_remove::<ImageNode>();
            }
            if strip.displayed.is_some() || strip.requested.is_some() {
                strip.displayed = None;
                strip.requested = None;
            }
            continue;
        };
        let retained = current.filter(|_| strip.displayed == Some(item.asset));
        let Some(handle) = retained
            .map(|image| &image.image)
            .or_else(|| book.image(id))
        else {
            if current.is_some() {
                commands.entity(entity).try_remove::<ImageNode>();
                strip.displayed = None;
            }
            let revision = book.presentation_revision();
            if strip.requested != Some(revision) && book.image_error(id).is_none() {
                images.write(LoadReward(id));
                strip.requested = Some(revision);
            }
            continue;
        };
        let size = Vec2::new(
            f32::from(item.asset.width.max(1)),
            f32::from(item.asset.height.max(1)),
        );
        let rect = crop(strip.banner, size, target);
        if current.is_none_or(|image| image.image != *handle || image.rect != Some(rect)) {
            strip.displayed = Some(item.asset);
            commands
                .entity(entity)
                .try_insert(ImageNode::new(handle.clone()).with_rect(rect));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_and_zoom_keep_the_preview_inside_landscape_and_portrait_sources() {
        for size in [Vec2::new(1920., 1080.), Vec2::new(600., 900.)] {
            for close in [true, false] {
                for focus in [0, 25, 50, 100, 255] {
                    let banner = Banner {
                        item: [0; 16],
                        x: focus,
                        y: focus,
                        close,
                    };
                    let rect = crop(banner, size, Vec2::new(480., 120.));
                    assert!(rect.min.min_element() >= 0.0);
                    assert!(rect.max.cmple(size).all());
                    assert!((rect.width() / rect.height() - 4.0).abs() < 0.001);
                }
            }
        }
    }
}
