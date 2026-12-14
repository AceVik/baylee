//! Bake only static features. A new snapshot can replace the scenery, but
//! neither a moving patrol nor a new arrival warrants repainting the map.

use std::collections::BTreeMap;

use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{Exit, Footprint, Prop, Snapshot, Zone};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future::poll_once},
};

use super::ink;

#[derive(Resource, Default)]
pub(crate) struct MapArt {
    pages: BTreeMap<Zone, Page>,
    pub(super) landscapes: BTreeMap<Zone, Handle<Image>>,
    revision: Option<u64>,
}

struct Page {
    props: Vec<Prop>,
    solids: Vec<Footprint>,
    exits: Vec<Exit>,
    plates: [Handle<Image>; 2],
}

#[derive(Default)]
pub(super) struct Jobs {
    pages: BTreeMap<Zone, Task<[Image; 2]>>,
    landscapes: Option<Task<[Image; Zone::ALL.len()]>>,
}

impl Jobs {
    fn pending(&self) -> bool {
        self.landscapes.is_some() || !self.pages.is_empty()
    }

    fn upload(&mut self, atlas: &MapArt, images: &mut Assets<Image>) {
        if let Some(task) = self.landscapes.as_mut()
            && let Some(backdrops) = block_on(poll_once(task))
        {
            for (zone, image) in Zone::ALL.into_iter().zip(backdrops) {
                images
                    .insert(atlas.landscapes[&zone].id(), image)
                    .expect("reserved landscape");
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
    pub(super) fn plate(&self, zone: Zone, mini: bool) -> Option<Handle<Image>> {
        Some(self.pages.get(&zone)?.plates[usize::from(mini)].clone())
    }

    fn request(
        &mut self,
        view: &Snapshot,
        images: &Assets<Image>,
        pool: &AsyncComputeTaskPool,
        jobs: &mut Jobs,
    ) {
        let zone = view.me.zone;
        if self.pages.get(&zone).is_some_and(|page| {
            page.props == view.scenery && page.solids == view.obstacles && page.exits == view.exits
        }) {
            return;
        }
        // Reserve handles before drawing the UI. Completion uploads the
        // images in place without replacing controls or stealing focus.
        let page = Page {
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
                let full = ink::landscape(zone, &solids, &props, &exits);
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
    images: Option<ResMut<Assets<Image>>>,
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
    if atlas.landscapes.is_empty() {
        // The three painted regional backdrops used to monopolise the
        // first frame of the walk. Bake them beside the static charts.
        for zone in Zone::ALL {
            atlas.landscapes.insert(zone, images.reserve_handle());
        }
        jobs.landscapes = Some(
            pool.spawn(async { Zone::ALL.map(|zone| texture(ink::SIZE, ink::panorama(zone))) }),
        );
    }
    if atlas.revision != Some(client.revision) {
        atlas.revision = Some(client.revision);
        atlas.request(view, &images, pool, &mut jobs);
    }
    jobs.upload(atlas, &mut images);
    if art.is_none() {
        commands.insert_resource(new);
    }
}
