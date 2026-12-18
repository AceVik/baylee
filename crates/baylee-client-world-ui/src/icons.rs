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
    pub(crate) world_tree: Handle<Image>,
    pub(crate) talismans: Handle<Image>,
    pub(crate) branches: Handle<Image>,
    pub(crate) plaque: Handle<Image>,
    pub(crate) bezel: Handle<Image>,
    pub(crate) actions: Handle<Image>,
    items: [Handle<Image>; Item::ALL.len()],
    human: Handle<Image>,
    catfolk: Handle<Image>,
    elf: Handle<Image>,
    dwarf: Handle<Image>,
    foxfolk: Handle<Image>,
    riverfolk: Handle<Image>,
    stoneborn: Handle<Image>,
    vampire: Handle<Image>,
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
            world_tree: load(
                "talent-tree",
                include_bytes!("../../baylee-client/assets/world/talent-tree.png"),
            ),
            talismans: load(
                "talent-icons",
                include_bytes!("../../baylee-client/assets/world/talent-icons.png"),
            ),
            branches: load(
                "talent-branch",
                include_bytes!("../../baylee-client/assets/world/talent-branch.png"),
            ),
            plaque: load(
                "plaque",
                include_bytes!("../../baylee-client/assets/world/plaque.png"),
            ),
            bezel: load(
                "bezel",
                include_bytes!("../../baylee-client/assets/world/bezel.png"),
            ),
            actions: load(
                "actions",
                include_bytes!("../../baylee-client/assets/world/actions.png"),
            ),
            items: Item::ALL.map(|item| load(item.key(), baylee_client_world::item_png(item))),
            human: icon!("human"),
            catfolk: icon!("catfolk"),
            elf: icon!("elf"),
            dwarf: icon!("dwarf"),
            foxfolk: icon!("foxfolk"),
            riverfolk: icon!("riverfolk"),
            stoneborn: icon!("stoneborn"),
            vampire: icon!("vampire"),
        }
    }
}

impl ItemArt {
    pub(crate) fn item(&self, item: Item) -> Handle<Image> {
        self.items[item as usize].clone()
    }

    /// An ancestry illustration, independent of the player's cosmetic choices.
    pub(crate) fn portrait(&self, people: People) -> Handle<Image> {
        match people {
            People::Human => self.human.clone(),
            People::Catfolk => self.catfolk.clone(),
            People::Elf => self.elf.clone(),
            People::Dwarf => self.dwarf.clone(),
            People::Foxfolk => self.foxfolk.clone(),
            People::Riverfolk => self.riverfolk.clone(),
            People::Stoneborn => self.stoneborn.clone(),
            People::Vampire => self.vampire.clone(),
        }
    }
}

#[test]
fn each_item_and_ancestry_has_a_distinct_square_painting() {
    let mut world = World::new();
    world.init_resource::<Assets<Image>>();
    let art = ItemArt::from_world(&mut world);
    let images = world.resource::<Assets<Image>>();
    for sheet in [&art.talismans, &art.branches] {
        assert_eq!(images.get(sheet).unwrap().size(), UVec2::splat(1254));
    }
    assert_eq!(
        images.get(&art.world_tree).unwrap().size(),
        UVec2::new(1536, 1024)
    );
    let items = Item::ALL.map(|item| art.item(item));
    let portraits = People::ALL.map(|people| art.portrait(people));
    let mut seen = Vec::new();
    for handle in items.into_iter().chain(portraits) {
        let painting = images.get(&handle).expect("decoded Adventure painting");
        assert_eq!(painting.size(), UVec2::splat(256));
        let pixels = painting.data.as_deref().expect("Adventure painting pixels");
        assert!(!seen.contains(&pixels));
        seen.push(pixels);
    }
}
