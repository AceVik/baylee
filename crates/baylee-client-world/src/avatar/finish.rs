//! Equipment colours follow the inventory paintings. A finish belongs only
//! to the fitted piece, even on joints shared with a face, glove or coat.
//! Keep the original trim choices for the seven founding templates.

use baylee_world_protocol::Item;

use super::palette::{Paint, Palette};

#[derive(Clone, Copy)]
pub(super) struct Setting {
    pub metal: Paint,
    pub gem: Paint,
    pub glint: Paint,
}

impl Setting {
    pub fn new(p: &Palette, item: Item) -> Self {
        let rgb = |metal, gem, glint| Self {
            metal: Paint::from(metal),
            gem: Paint::from(gem),
            glint: Paint::from(glint),
        };
        match item {
            Item::Band => Self {
                metal: p.gold,
                gem: Paint::from([71, 183, 226]),
                glint: Paint::from([222, 251, 255]),
            },
            Item::FrostSignet => rgb([185, 218, 253], [23, 99, 252], [165, 250, 255]),
            Item::BriarBand => rgb([180, 122, 38], [227, 22, 65], [255, 175, 154]),
            Item::SunSeal => rgb([255, 182, 42], [242, 81, 9], [255, 252, 149]),
            Item::Eclipse => rgb([104, 76, 128], [215, 72, 255], [255, 223, 251]),
            Item::Charm => Self {
                metal: p.gold,
                gem: Paint::from([254, 172, 44]),
                glint: Paint::from([255, 242, 165]),
            },
            Item::BoneTorc => rgb([126, 73, 48], [231, 195, 139], [254, 244, 208]),
            Item::Tideglass => rgb([205, 207, 204], [15, 154, 151], [156, 255, 223]),
            Item::EmberHeart => rgb([242, 147, 42], [219, 26, 13], [255, 159, 32]),
            Item::OracleEye => rgb([190, 163, 209], [151, 42, 220], [255, 174, 237]),
            Item::Crown => Self {
                metal: p.gold,
                gem: Paint::from([241, 111, 28]),
                glint: p.ivory,
            },
            Item::StarCirclet => rgb([194, 214, 242], [34, 87, 222], [201, 252, 255]),
            Item::SunMask => rgb([255, 185, 45], [238, 57, 8], [255, 246, 145]),
            Item::ThornDiadem => rgb([109, 80, 115], [204, 59, 248], [255, 188, 253]),
            _ => unreachable!("only rings, pendants and crowns have settings"),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Mantle {
    pub dye: Paint,
    pub fur: Paint,
    pub metal: Paint,
    pub gem: Paint,
    pub sheen: f32,
}

impl Mantle {
    pub fn new(p: &Palette, item: Item) -> Self {
        let rgb = |dye, fur, metal, gem, sheen| Self {
            dye: Paint::from(dye),
            fur: Paint::from(fur),
            metal: Paint::from(metal),
            gem: Paint::from(gem),
            sheen,
        };
        match item {
            Item::Mantle => Self {
                dye: Paint::from([172, 75, 27]),
                fur: p.ivory,
                metal: p.gold,
                gem: p.jewel,
                sheen: 0.,
            },
            Item::MossCape => rgb(
                [76, 99, 28],
                [150, 164, 64],
                [233, 177, 64],
                [255, 219, 97],
                0.53,
            ),
            Item::PhoenixCloak => rgb(
                [188, 31, 18],
                [255, 113, 24],
                [255, 203, 61],
                [255, 48, 11],
                1.26,
            ),
            Item::Nightveil => rgb(
                [52, 33, 115],
                [132, 85, 193],
                [246, 181, 87],
                [247, 217, 255],
                0.93,
            ),
            _ => unreachable!("only mantles use this cape"),
        }
    }
}

pub(super) struct Boots {
    pub leather: Paint,
    pub cuff: Paint,
    pub trim: Paint,
    pub metal: Paint,
    pub toe: Paint,
    pub lace: Paint,
}

impl Boots {
    pub fn new(p: &Palette, item: Option<Item>) -> Self {
        // The toe and buckle pick up the same light on the metal-capped
        // treads. The other pairs have coloured leather or lacquer there.
        let rgb = |hide, cuff, trim, metal, toe| Self {
            leather: Paint::from(hide),
            cuff: Paint::from(cuff),
            trim: Paint::from(trim),
            metal: Paint::from(metal),
            toe: Paint::from(toe),
            lace: Paint::from(trim).tone(1.34),
        };
        match item {
            Some(Item::Swiftsteps) => rgb(
                [94, 72, 37],
                [106, 125, 35],
                [163, 158, 58],
                [229, 179, 84],
                [99, 99, 46],
            ),
            Some(Item::Irontreads) => rgb(
                [124, 137, 161],
                [159, 174, 197],
                [77, 85, 112],
                [211, 157, 80],
                [211, 157, 80],
            ),
            Some(Item::Firewalkers) => rgb(
                [137, 31, 22],
                [167, 47, 21],
                [247, 97, 16],
                [254, 176, 34],
                [192, 51, 15],
            ),
            Some(Item::Voidsteps) => rgb(
                [67, 45, 114],
                [45, 31, 84],
                [158, 122, 197],
                [224, 204, 241],
                [106, 63, 165],
            ),
            Some(_) => Self {
                leather: p.leather.tone(1.41),
                cuff: Paint::from([132, 41, 40]),
                trim: Paint::from([168, 64, 46]),
                metal: p.gold,
                toe: p.leather.tone(1.02),
                lace: p.leather.tone(2.1),
            },
            None => Self {
                leather: p.leather,
                cuff: p.leather.tone(1.43),
                trim: p.leather.tone(0.57),
                metal: p.gold,
                toe: p.leather,
                lace: p.leather.tone(2.1),
            },
        }
    }
}
