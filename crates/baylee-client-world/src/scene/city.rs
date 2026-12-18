//! Sternhafen. The harbour and upper city share a stone grid, an observatory
//! crest and copper roofs. Heights, rigging and flourishes are local. Only the
//! footprints in the world pack decide where a person can stand.

mod arcade;
mod basin;
mod fleet;
mod market;
mod roof;
mod signs;
mod streets;
#[cfg(test)]
mod tests;

use super::{
    BRONZE, Cover, Drift, GOLD, INK, IVORY, Landmark, Painter, Patch, Scatter, TEAL, dungeon, fire,
    lod, matte, radial, shore,
};
use baylee_world_protocol::{Footprint, Zone};
use bevy::prelude::*;

const IRON: u32 = 0x22_26_30;
const COPPER: u32 = 0xc3_76_3f;
const TIMBER: u32 = 0x52_32_29;
const MOSS: u32 = 0x42_7c_67;
const SAND: u32 = 0xc6_a7_79;
const AQUA: u32 = 0x48_b6_ad;
const RUBY: u32 = 0x99_34_49;
const CLAY: u32 = 0xb7_53_37;

#[derive(Clone, Copy, PartialEq, Eq)]
enum District {
    Heights,
    Docks,
}

#[derive(Clone, Copy)]
struct Lot {
    at: Vec3,
    size: Vec2,
}

impl Lot {
    fn from_box(min: Vec3, max: Vec3) -> Self {
        Self {
            at: min.midpoint(max),
            size: (max - min).xz(),
        }
    }

    fn street(self, district: District) -> usize {
        let line = |x| [-12., 0., 12.].partition_point(|p| *p < x);
        let row = if district == District::Heights {
            line(self.at.z)
        } else {
            line(self.at.z).min(1)
        };
        row * 4 + line(self.at.x)
    }

    /// The square projects past the corners of a round occluder. Use the
    /// same slab intersection as vault walls, including the overhang.
    fn mount(self, draw: &mut Painter, art: Patch, height: f32) -> Entity {
        let mesh = draw.meshes.add(art.mesh());
        let id = draw.building(
            mesh,
            Transform::from_translation(self.at),
            self.size.x * 0.5,
            height,
        );
        draw.commands
            .entity(id)
            .insert(dungeon::Wall(self.size * 0.5));
        id
    }
}

/// One private finish per street frontage so crossing the camera ray only
/// fades the affected house. Both detail meshes share this finish.
fn facade(draw: &mut Painter, lot: Lot, house: &arcade::House) {
    let pose = Transform::from_translation(lot.at);
    let [fine, coarse] = [true, false].map(|detail| {
        let art = house.build(lot.size, detail);
        draw.meshes.add(art.dressed(pose))
    });
    let mut surface = draw
        .inlay
        .as_ref()
        .and_then(|id| draw.materials.get(id))
        .cloned()
        .unwrap_or_else(matte);
    surface.perceptual_roughness = 0.75;
    surface.metallic = 0.07;
    let finish = draw.materials.add(surface);
    let id = draw.prop(fine.clone(), finish, pose);
    draw.commands.entity(id).insert((
        Cover {
            radius: lot.size.x * 0.5,
            height: house.height(),
            transparent: false,
        },
        dungeon::Wall(lot.size * 0.5 + Vec2::splat(0.18)),
        lod::Detail::new(
            fine,
            coarse,
            Some(Rect::from_center_size(lot.at.xz(), lot.size)),
        ),
    ));
    house.sign(draw, lot, id);
}

pub(super) fn paint(draw: &mut Painter, zone: Zone, obstacles: &[Footprint]) {
    let district = match zone {
        Zone::Capital => District::Heights,
        Zone::Harbor => District::Docks,
        _ => return,
    };
    for &obstacle in obstacles {
        if !obstacle.valid() {
            continue;
        }
        let Footprint::Rect { min, max } = obstacle else {
            continue;
        };
        if district == District::Docks && min.z >= 40 {
            continue; // Below the quay these mark the sea between piers.
        }
        let lot = Lot::from_box(crate::ground(min), crate::ground(max));
        if lot.size.min_element() >= 4.0 {
            facade(
                draw,
                lot,
                &arcade::House::for_lot(district, lot.street(district)),
            );
        } else {
            market::stall(draw, lot);
        }
    }
    streets::paving(draw, district);
    streets::skyline(draw, district);
    if district == District::Docks {
        basin::quay(draw);
        fleet::moor(draw);
    }
}
