//! Shared paintings for the merchant, inventory and ancestry choices.
//! The realm can select a known item or ancestry, never an asset path.

use baylee_world_protocol::{Item, People};
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
};

#[derive(Resource)]
pub(crate) struct ItemArt {
    band: Handle<Image>,
    charm: Handle<Image>,
    boots: Handle<Image>,
    mantle: Handle<Image>,
    pauldrons: Handle<Image>,
    crown: Handle<Image>,
    hood: Handle<Image>,
    human: Handle<Image>,
    catfolk: Handle<Image>,
    elf: Handle<Image>,
    dwarf: Handle<Image>,
}

impl FromWorld for ItemArt {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.get_resource_mut::<Assets<Image>>();
        let mut load = |name: &str, bytes: &[u8]| {
            // Headless input tests use the same controls without image assets.
            let Some(images) = images.as_deref_mut() else {
                return Handle::default();
            };
            match Image::from_buffer(
                bytes,
                ImageType::Extension("png"),
                CompressedImageFormats::NONE,
                true,
                ImageSampler::linear(),
                RenderAssetUsages::RENDER_WORLD,
            ) {
                Ok(image) => images.add(image),
                Err(error) => {
                    error!("Could not decode Adventure icon {name}: {error}");
                    Handle::default()
                }
            }
        };
        macro_rules! icon {
            ($file:literal) => {
                load(
                    $file,
                    include_bytes!(concat!(
                        "../../baylee-client/assets/world/icons/",
                        $file,
                        ".png"
                    )),
                )
            };
        }
        Self {
            band: icon!("band"),
            charm: icon!("charm"),
            boots: icon!("boots"),
            mantle: icon!("mantle"),
            pauldrons: icon!("pauldrons"),
            crown: icon!("crown"),
            hood: icon!("hood"),
            human: icon!("human"),
            catfolk: icon!("catfolk"),
            elf: icon!("elf"),
            dwarf: icon!("dwarf"),
        }
    }
}

impl ItemArt {
    pub(crate) fn item(&self, item: Item) -> Handle<Image> {
        match item {
            Item::Band => self.band.clone(),
            Item::Charm => self.charm.clone(),
            Item::Boots => self.boots.clone(),
            Item::Mantle => self.mantle.clone(),
            Item::Pauldrons => self.pauldrons.clone(),
            Item::Crown => self.crown.clone(),
            Item::Hood => self.hood.clone(),
        }
    }

    /// An ancestry illustration, independent of the player's cosmetic choices.
    pub(crate) fn portrait(&self, people: People) -> Handle<Image> {
        match people {
            People::Human => self.human.clone(),
            People::Catfolk => self.catfolk.clone(),
            People::Elf => self.elf.clone(),
            People::Dwarf => self.dwarf.clone(),
        }
    }
}

#[test]
fn each_item_and_ancestry_has_a_distinct_square_painting() {
    let mut world = World::new();
    world.init_resource::<Assets<Image>>();
    let art = ItemArt::from_world(&mut world);
    let images = world.resource::<Assets<Image>>();
    let items = Item::ALL.map(|item| art.item(item));
    let portraits = [People::Human, People::Catfolk, People::Elf, People::Dwarf]
        .map(|people| art.portrait(people));
    let mut seen = Vec::new();
    for handle in items.into_iter().chain(portraits) {
        let painting = images.get(&handle).expect("decoded Adventure painting");
        assert_eq!(painting.size(), UVec2::splat(256));
        let pixels = painting.data.as_deref().expect("Adventure painting pixels");
        assert!(!seen.contains(&pixels));
        seen.push(pixels);
    }
}
