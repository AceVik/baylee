//! Bake only static features. A new snapshot can replace the scenery, but
//! neither a moving patrol nor a new arrival warrants repainting the map.

use std::collections::BTreeMap;

use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{Exit, Footprint, Point, Prop, Snapshot, Zone};
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future::poll_once},
};

use super::{fog::Discovery, ink};

#[derive(Resource, Default)]
pub(crate) struct MapArt {
    pages: BTreeMap<Zone, Page>,
    heartlands: Handle<Image>,
    districts: Handle<Image>,
    highlands: Handle<Image>,
    revision: Option<u64>,
}

struct Page {
    radius: i16,
    discovery: Option<Discovery>,
    props: Vec<Prop>,
    solids: Vec<Footprint>,
    exits: Vec<Exit>,
    plates: [Handle<Image>; 2],
}

#[derive(Default)]
pub(super) struct Jobs {
    pages: BTreeMap<Zone, Task<[Image; 2]>>,
    landscapes: Option<Task<[Option<Image>; 3]>>,
}

const SHEETS: [&[u8]; 3] = [
    include_bytes!("../../../baylee-client/assets/world/heartlands.png"),
    include_bytes!("../../../baylee-client/assets/world/regions.png"),
    include_bytes!("../../../baylee-client/assets/world/highlands.png"),
];

fn paintings(bytes: &[u8]) -> Option<Image> {
    match Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    ) {
        Ok(image) => Some(image),
        Err(error) => {
            error!("Could not decode the regional atlas: {error}");
            None
        }
    }
}

impl Jobs {
    fn pending(&self) -> bool {
        self.landscapes.is_some() || !self.pages.is_empty()
    }

    fn upload(&mut self, atlas: &MapArt, images: &mut Assets<Image>) {
        if let Some(task) = self.landscapes.as_mut()
            && let Some(backdrops) = block_on(poll_once(task))
        {
            for (sheet, image) in [&atlas.heartlands, &atlas.districts, &atlas.highlands]
                .into_iter()
                .zip(backdrops)
            {
                let Some(image) = image else { continue };
                images
                    .insert(sheet.id(), image)
                    .expect("reserved regional illustration");
            }
            self.landscapes = None;
        }
        self.pages.retain(|zone, job| {
            let Some(plates) = block_on(poll_once(job)) else {
                return true;
            };
            for (handle, image) in atlas.pages[zone].plates.iter().zip(plates) {
                images.insert(handle.id(), image).expect("reserved chart");
            }
            false
        });
    }
}

impl MapArt {
    pub(super) fn postcard(&self, zone: Zone, compact: bool) -> ImageNode {
        let (sheet, x, y) = match zone {
            Zone::Town => (&self.heartlands, 450., 150.),
            Zone::Forest => (&self.heartlands, 450., 450.),
            Zone::Dungeon => (&self.heartlands, 450., 750.),
            Zone::Meadow => (&self.districts, 255., 170.),
            Zone::Fen => (&self.districts, 765., 170.),
            Zone::Ridge => (&self.districts, 255., 510.),
            Zone::Capital => (&self.districts, 765., 510.),
            Zone::Harbor => (&self.districts, 255., 850.),
            Zone::Frost => (&self.highlands, 256., 256.),
            Zone::Gorge => (&self.highlands, 768., 256.),
            Zone::Bloom => (&self.highlands, 256., 768.),
            Zone::Summit => (&self.highlands, 768., 768.),
        };
        // The regional grid has nearly 2:1 cards, the single-column
        // legacy atlas has letterboxes. Crop at the horizon in both.
        let crop = if compact {
            Vec2::new(506., 256.)
        } else {
            Vec2::new(896., 112.)
        };
        ImageNode {
            rect: Some(Rect::from_center_size(Vec2::new(x, y), crop)),
            ..ImageNode::new(sheet.clone())
        }
    }

    pub(super) fn plate(&self, zone: Zone, mini: bool) -> Option<Handle<Image>> {
        Some(self.pages.get(&zone)?.plates[usize::from(mini)].clone())
    }

    pub(super) fn veil(&self, zone: Zone) -> Option<Handle<Image>> {
        Some(self.pages.get(&zone)?.discovery.as_ref()?.texture.clone())
    }

    fn request(
        &mut self,
        view: &Snapshot,
        images: &mut Assets<Image>,
        pool: &AsyncComputeTaskPool,
        jobs: &mut Jobs,
    ) {
        let zone = view.me.zone;
        let radius = view.routes.radius(zone);
        if self.pages.get(&zone).is_some_and(|page| {
            page.radius == radius
                && page.props == view.scenery
                && page.solids == view.obstacles
                && page.exits == view.exits
        }) {
            return;
        }
        // Reserve handles before drawing the UI. Completion uploads the
        // images in place without replacing controls or stealing focus.
        let page = Page {
            radius,
            discovery: (radius > Point::COMPACT).then(|| Discovery::new(images, &view.me)),
            props: view.scenery.clone(),
            solids: view.obstacles.clone(),
            exits: view.exits.clone(),
            plates: std::array::from_fn(|_| images.reserve_handle()),
        };
        let props = page.props.clone();
        let solids = page.solids.clone();
        let exits = page.exits.clone();
        self.pages.insert(zone, page);
        jobs.pages.insert(
            zone,
            pool.spawn(async move {
                let full = ink::landscape(zone, radius, &solids, &props, &exits);
                let mini = ink::miniature(&full);
                [texture(ink::SIZE, full), texture(ink::SIZE / 2, mini)]
            }),
        );
    }
}

fn texture(width: usize, pixels: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: (pixels.len() / 4 / width) as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

pub(super) fn prepare(
    mut commands: Commands,
    client: Option<Res<WorldClient>>,
    mut art: Option<ResMut<MapArt>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut jobs: Local<Jobs>,
) {
    let Some(client) = client.filter(|c| c.phase != Phase::Off) else {
        if art.is_some() {
            commands.remove_resource::<MapArt>();
        }
        if jobs.pending() {
            *jobs = Jobs::default();
        }
        return;
    };
    // Motion frames update the hero position without a new HUD revision.
    // Only the small discovery mask changes. The terrain stays cached.
    if let Some(view) = client.view.as_deref()
        && art
            .as_ref()
            .and_then(|a| a.pages.get(&view.me.zone))
            .and_then(|page| page.discovery.as_ref())
            .is_some_and(|mask| mask.changed(&view.me))
        && let Some(page) = art
            .as_deref_mut()
            .and_then(|a| a.pages.get_mut(&view.me.zone))
        && let Some(mask) = &mut page.discovery
        && let Some(images) = images.as_deref_mut()
    {
        mask.reveal(&view.me, images);
    }
    if !jobs.pending()
        && art
            .as_ref()
            .is_some_and(|a| a.revision == Some(client.revision))
    {
        return;
    }
    let (Some(view), Some(mut images), Some(pool)) = (
        client.view.as_deref(),
        images,
        AsyncComputeTaskPool::try_get(),
    ) else {
        return;
    };
    let mut new = MapArt::default();
    let atlas = art.as_deref_mut().unwrap_or(&mut new);
    if atlas.revision.is_none() {
        // Decode the shared illustration sheets off the render thread,
        // alongside the local chart.
        atlas.heartlands = images.reserve_handle();
        atlas.districts = images.reserve_handle();
        atlas.highlands = images.reserve_handle();
        jobs.landscapes = Some(pool.spawn(async { SHEETS.map(paintings) }));
    }
    if atlas.revision != Some(client.revision) {
        atlas.revision = Some(client.revision);
        atlas.request(view, &mut images, pool, &mut jobs);
    }
    jobs.upload(atlas, &mut images);
    if art.is_none() {
        commands.insert_resource(new);
    }
}

#[test]
fn paintings_cover_each_zone_without_overlap() {
    let size = SHEETS.map(|bytes| paintings(bytes).unwrap().size().as_vec2());
    let images = Assets::<Image>::default();
    let art = MapArt {
        heartlands: images.reserve_handle(),
        districts: images.reserve_handle(),
        highlands: images.reserve_handle(),
        ..default()
    };
    let mut placed = [Vec::<Rect>::new(), Vec::new(), Vec::new()];
    for zone in Zone::ALL {
        let node = art.postcard(zone, true);
        let sheet = if node.image == art.highlands {
            2
        } else {
            usize::from(node.image == art.districts)
        };
        let rect = node.rect.unwrap();
        assert!(rect.min.cmpge(Vec2::ZERO).all() && rect.max.cmple(size[sheet]).all());
        assert!(
            placed[sheet]
                .iter()
                .all(|other| other.intersect(rect).is_empty())
        );
        placed[sheet].push(rect);
    }
    assert_eq!(placed.map(|cards| cards.len()), [3, 5, 4]);
}
