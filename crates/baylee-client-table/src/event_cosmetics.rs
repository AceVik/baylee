//! Account-authorized table cosmetics. Materials belong to visible seats.
//! The engine, card identity and object IDs have no role in their appearance.
use baylee_core::ids::PlayerId;
use bevy::prelude::*;

// PLATFORM-TODO(browser): sleeves and playmats of the players at the table. The gateway hands
// them to any seat; the download and the check of a file still want a folder of the client's.
mod admission;
pub use admission::{Art, MatchLooks};
mod framing;
mod inlay;
mod preview;
#[cfg(test)]
mod tests;
pub use preview::{CosmeticPreview, PaintPreviews};

/// The baked image and the authored, UV-locked surface finish (0, 1, or 2).
#[derive(Clone, PartialEq)]
pub struct Paint {
    /// The baked picture.
    pub image: Handle<Image>,
    /// The finish tier of the surface, 0, 1 or 2.
    pub tier: u8,
}

#[derive(Default)]
struct Seat {
    sleeve: Option<(Paint, Handle<crate::cardmat::CardMaterial>)>,
    mat: Option<MatPaint>,
}

#[derive(Clone, PartialEq)]
struct MatPaint {
    paint: Paint,
    pixels: Vec2,
    framing: framing::Framing,
}

/// Only the current participant's authorized images, released on table change.
#[derive(Resource, Default)]
pub struct Worn([Seat; 8]);

impl Worn {
    /// Only admitted participant art can request playback on the table.
    pub fn wears(&self, image: AssetId<Image>) -> bool {
        self.0.iter().any(|seat| {
            seat.sleeve
                .as_ref()
                .is_some_and(|(paint, _)| paint.image.id() == image)
                || seat
                    .mat
                    .as_ref()
                    .is_some_and(|mat| mat.paint.image.id() == image)
        })
    }

    /// The card material of `seat`'s sleeve, if it wears one.
    pub fn sleeve(&self, seat: PlayerId) -> Option<&Handle<crate::cardmat::CardMaterial>> {
        self.0
            .get(usize::from(seat.get()))?
            .sleeve
            .as_ref()
            .map(|(_, m)| m)
    }
    fn mat(&self, seat: PlayerId) -> Option<&MatPaint> {
        self.0.get(usize::from(seat.get()))?.mat.as_ref()
    }
    /// The paint of `seat`'s sleeve, if it wears one.
    pub fn sleeve_paint(&self, seat: PlayerId) -> Option<&Paint> {
        self.0
            .get(usize::from(seat.get()))?
            .sleeve
            .as_ref()
            .map(|(p, _)| p)
    }
}

/// The library, its fan and every physical reverse share a seat's back.
#[derive(Component)]
pub struct LibrarySleeve(pub PlayerId, pub Handle<crate::cardmat::CardMaterial>);

/// An existing UI card displaying its physical reverse, with a public owner.
#[derive(Component)]
pub struct HiddenPreview(pub PlayerId);

#[derive(Component)]
struct Attached {
    face: Entity,
    paint: Paint,
}

fn apply_previews(
    mut commands: Commands,
    worn: Res<Worn>,
    slots: Query<(Entity, Ref<HiddenPreview>, Option<&Attached>)>,
    children: Query<&Children>,
    detached: Query<&Attached, Without<HiddenPreview>>,
    mut removed: RemovedComponents<HiddenPreview>,
) {
    for slot in removed.read() {
        if let Ok(old) = detached.get(slot) {
            commands.entity(old.face).despawn();
            commands.entity(slot).remove::<Attached>();
        }
    }
    for (slot, owner, current) in &slots {
        if !worn.is_changed() && !owner.is_changed() {
            continue;
        }
        let paint = worn.sleeve_paint(owner.0);
        if current.map(|c| &c.paint) == paint {
            continue;
        }
        match (paint, current) {
            (Some(p), Some(old)) => {
                commands.entity(old.face).insert(CosmeticPreview(p.clone()));
                commands.entity(slot).insert(Attached {
                    face: old.face,
                    paint: p.clone(),
                });
            }
            (Some(p), None) => {
                let face = commands
                    .spawn((
                        CosmeticPreview(p.clone()),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            top: px(0),
                            width: percent(100),
                            height: percent(100),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .id();
                // Cover the base print while keeping later public indicators on top.
                let above_base = usize::from(children.get(slot).is_ok_and(|c| !c.is_empty()));
                commands
                    .entity(slot)
                    .insert_children(above_base, &[face])
                    .insert(Attached {
                        face,
                        paint: p.clone(),
                    });
            }
            (None, Some(old)) => {
                commands.entity(old.face).despawn();
                commands.entity(slot).remove::<Attached>();
            }
            (None, None) => {}
        }
    }
}

/// A concealed object's already public owner. A missing printing on a
/// visible object is never interpreted as a hidden card.
pub fn concealed(object: &baylee_view::PublicObject) -> Option<PlayerId> {
    (object.card.is_none() && (object.status.is_face_down() || object.name == "Face-down"))
        .then_some(object.owner)
}

/// A concealed card always has a drawable back, even when its owner has
/// not equipped a special sleeve. Preserve explicit requests for text.
pub(crate) fn shown_back(
    owner: Option<PlayerId>,
    art: Option<baylee_client_core::images::ImageKey>,
    mode: &crate::face::FaceMode,
    settings: &crate::settings::ClientSettings,
) -> Option<PlayerId> {
    owner.filter(|_| art.is_none() && !mode.held && !settings.prefer_text_view)
}

/// The reverse of a card already visible in a public zone or an expressly
/// shown hand. No hidden zone is indexed or reconstructed.
pub fn visible_owner(
    view: &baylee_view::PlayerView,
    id: baylee_core::ids::ObjectId,
) -> Option<PlayerId> {
    view.object(id)
        .map(|o| o.owner)
        .or_else(|| {
            view.hand
                .iter()
                .any(|card| card.id == id)
                .then_some(view.seat)
        })
        .or_else(|| {
            view.shared_hands
                .iter()
                .chain(&view.controlled_hands)
                .find(|hand| hand.cards.iter().any(|card| card.id == id))
                .map(|hand| hand.player)
        })
}

#[derive(Resource, Default)]
struct TrimmedLibraries([Option<Handle<crate::cardmat::CardMaterial>>; 8]);

fn release_trim(mut trimmed: ResMut<TrimmedLibraries>) {
    *trimmed = TrimmedLibraries::default();
}

fn apply_surfaces(
    #[cfg(feature = "dev-control")] mut trial: TrialMats,
    worn: Res<Worn>,
    (atlas, ranks): (
        Option<Res<crate::rank_art::table::Engravings>>,
        Option<Res<crate::rank_art::table::Standings>>,
    ),
    mats: Query<(
        &crate::table::SeatMat,
        &MeshMaterial3d<crate::matmat::MatMaterial>,
    )>,
    mut assets: ResMut<Assets<crate::matmat::MatMaterial>>,
    (mut cards, mut trimmed): (
        Option<ResMut<Assets<crate::cardmat::CardMaterial>>>,
        Option<ResMut<TrimmedLibraries>>,
    ),
    mut libraries: Query<(
        &LibrarySleeve,
        &mut MeshMaterial3d<crate::cardmat::CardMaterial>,
    )>,
) {
    for (seat, handle) in &mats {
        let Some(current) = assets.get(handle) else {
            continue;
        };
        let mat = worn.mat(seat.0);
        #[cfg(feature = "dev-control")]
        let mat = mat.or_else(|| trial.at(seat.0));
        let image = mat.map(|m| &m.paint.image);
        let trim = ranks.as_ref().map_or(Vec4::ZERO, |ranks| {
            crate::rank_art::table::trim(ranks.of(seat.0).player)
        });
        let engraving = atlas.as_ref().filter(|_| trim.w > 0.0).map(|a| &a.0);
        let decoration = UVec4::new(
            mat.map_or(0, |m| u32::from(m.paint.tier) + 1),
            trim.x.to_bits(),
            trim.y.to_bits(),
            trim.w.to_bits(),
        );
        let viewport = mat.map_or(Vec4::ZERO, |m| {
            m.framing
                .viewport(current.params.size, m.pixels, current.params.corner)
        });
        if (current.artwork.as_ref() != image
            || current.engraving.as_ref() != engraving
            || current.decoration != decoration
            || current.viewport != viewport)
            && let Some(mut m) = assets.get_mut(handle)
        {
            m.artwork = image.cloned();
            m.engraving = engraving.cloned();
            m.decoration = decoration;
            m.viewport = viewport;
        }
    }
    for (sleeve, mut material) in &mut libraries {
        let base = worn.sleeve(sleeve.0).unwrap_or(&sleeve.1);
        let trim = ranks.as_ref().map_or(Vec4::ZERO, |ranks| {
            crate::rank_art::table::trim(ranks.of(sleeve.0).deck)
        });
        let wanted = if trim.w > 0.0
            && let Some(atlas) = atlas.as_ref()
            && let (Some(cards), Some(trimmed)) = (cards.as_deref_mut(), trimmed.as_deref_mut())
            && let Some(cache) = trimmed.0.get_mut(usize::from(sleeve.0.get()))
        {
            library_trim(cards, cache, base, trim, &atlas.0)
        } else {
            base
        };
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
    }
}

fn library_trim<'a>(
    cards: &mut Assets<crate::cardmat::CardMaterial>,
    cache: &'a mut Option<Handle<crate::cardmat::CardMaterial>>,
    base: &'a Handle<crate::cardmat::CardMaterial>,
    trim: Vec4,
    engraving: &Handle<Image>,
) -> &'a Handle<crate::cardmat::CardMaterial> {
    let Some(source) = cards.get(base) else {
        return base;
    };
    let mut params = source.params;
    params.ranked_corner = trim;
    if let Some(handle) = cache.as_ref()
        && cards
            .get(handle)
            .is_some_and(|paint| paint.params == params && paint.art == source.art)
    {
        return cache.as_ref().unwrap_or(base);
    }
    let paint = crate::cardmat::CardMaterial {
        art: source.art.clone(),
        engraving: Some(engraving.clone()),
        params,
    };
    if let Some(handle) = cache.as_ref()
        && let Some(mut worn) = cards.get_mut(handle)
    {
        *worn = paint;
    } else {
        *cache = Some(cards.add(paint));
    }
    cache.as_ref().unwrap_or(base)
}

/// Two unrelated landscapes stand in for private prints in offline captures.
#[cfg(feature = "dev-control")]
#[derive(bevy::ecs::system::SystemParam)]
struct TrialMats<'w, 's> {
    duel: Option<Res<'w, crate::Duel>>,
    images: Option<ResMut<'w, Assets<Image>>>,
    paints: Local<'s, [Option<MatPaint>; 2]>,
}

#[cfg(feature = "dev-control")]
impl TrialMats<'_, '_> {
    fn at(&mut self, player: PlayerId) -> Option<&MatPaint> {
        use crate::planeworld::pictures;
        if !self.duel.as_ref()?.glass.mats {
            return None;
        }
        let i = usize::from(player.get()) % 2;
        let slot = &mut self.paints[i];
        if slot.is_none() {
            let image = pictures::jpeg(&pictures::trial([14, 37][i], "jpg", 2 * 1024 * 1024)?)?;
            *slot = Some(MatPaint {
                paint: Paint {
                    image: self.images.as_mut()?.add(image),
                    tier: 0,
                },
                pixels: Vec2::new(1280.0, 720.0),
                framing: framing::Framing::default(),
            });
        }
        slot.as_ref()
    }
}

/// Adds the worn cosmetics and the systems that apply them to the table, and on native targets the admission of the match's looks.
pub fn install(app: &mut App) {
    bevy::asset::embedded_asset!(app, "shaders/event_preview.wesl");
    bevy::asset::embedded_asset!(app, "shaders/back_inlay.wesl");
    app.init_resource::<Worn>()
        .init_resource::<TrimmedLibraries>()
        .add_systems(OnEnter(crate::DuelPhase::Closed), release_trim)
        .add_systems(
            Update,
            apply_surfaces
                .after(crate::table::sync_scene)
                .after(crate::table::sync_zones)
                .in_set(crate::DuelSet::Present),
        );
    app.init_resource::<MatchLooks>()
        .init_resource::<Art>()
        .add_systems(OnEnter(crate::DuelPhase::Closed), admission::leave)
        .add_systems(
            Update,
            admission::refresh
                .after(crate::outside::TellTheTable)
                .before(crate::DuelSet::Present),
        );
    preview::install(app);
    inlay::install(app);
    app.add_systems(
        Update,
        apply_previews
            .after(crate::hud::sync_overlay)
            .in_set(crate::DuelSet::Present),
    );
}
