//! NPC tailoring at the moving joints. All fittings are authored in the
//! same local centimetres as the original limbs. A change of trim or dye
//! affects vertex paint, never the fit or the number of draw calls.

mod boots;
mod gloves;
mod hats;
mod legs;
mod shoulders;
#[cfg(test)]
mod tests;

use super::super::{Avatar, Palette, SIDES, Sculpt, limbs};
use baylee_world_protocol::{Cuffs, Footwear, Headdress, Legwear, NpcSpecies, Shoulders};
use bevy::prelude::*;

pub(super) fn hat(m: &mut Sculpt, p: &Palette, avatar: Avatar) {
    let open = p.feline || avatar.costume.species != NpcSpecies::Base;
    match avatar.costume.head {
        Headdress::Auto | Headdress::Bare => {}
        Headdress::Cowl => hats::cowl(m, p),
        Headdress::Turban => hats::turban(m, p),
        Headdress::Circlet => hats::circlet(m, p),
        Headdress::RangerCap => hats::ranger(m, p),
        Headdress::Sallet => hats::sallet(m, p),
        Headdress::GreatHelm => hats::great_helm(m, p, open),
    }
}

pub(super) fn collar(m: &mut Sculpt, p: &Palette, avatar: Avatar) {
    match avatar.costume.shoulders {
        Shoulders::Scarf => shoulders::scarf(m, p),
        Shoulders::Fur => shoulders::ruff(m, p),
        _ => {}
    }
}

pub(super) fn shoulders(m: &mut Sculpt, p: &Palette, avatar: Avatar, side: f32) {
    match avatar.costume.shoulders {
        Shoulders::Auto | Shoulders::Bare | Shoulders::Scarf => {}
        Shoulders::Fur => shoulders::tufts(m, p, side),
        Shoulders::Leather => shoulders::leather(m, p, side),
        Shoulders::Lamellar => shoulders::lamellar(m, p, side),
        Shoulders::Spaulders => shoulders::plates(m, p, side),
        Shoulders::Sunburst => shoulders::sunburst(m, p, side),
    }
}

pub(super) fn wrist(p: &Palette, avatar: Avatar, side: f32) -> Sculpt {
    let mut m = Sculpt::default();
    let kind = avatar.costume.arms;
    match kind {
        Cuffs::Auto => return limbs::wrist(p, side, avatar.worn),
        Cuffs::Wraps => gloves::wraps(&mut m, p, side),
        Cuffs::Leather | Cuffs::Studded => gloves::hide(&mut m, p, side, kind == Cuffs::Studded),
        Cuffs::Gauntlets | Cuffs::Gilded => gloves::plate(&mut m, p, side, kind == Cuffs::Gilded),
    }
    super::super::hands::add(&mut m, p, side, kind, avatar.worn.band);
    m
}

pub(super) fn thigh(p: &Palette, avatar: Avatar, side: f32) -> Sculpt {
    let mut m = Sculpt::default();
    match avatar.costume.legs {
        Legwear::Auto => return limbs::trousers(p),
        Legwear::Breeches => legs::breeches(&mut m, p, side),
        Legwear::Chaps => legs::chaps(&mut m, p, side),
        Legwear::Quilted => legs::quilt(&mut m, p),
        Legwear::Greaves | Legwear::Tassets => {
            m = limbs::trousers(p);
            if avatar.costume.legs == Legwear::Tassets {
                legs::tassets(&mut m, p, side);
            } else {
                legs::knee(&mut m, p, side);
            }
        }
    }
    m
}

pub(super) fn shin(p: &Palette, avatar: Avatar, side: f32) -> Sculpt {
    // Greaves cover the calf over any shoes. Otherwise the footwear
    // determines the visible stocking, wrap, boot shaft or ankle plates.
    let mut m = Sculpt::default();
    if avatar.costume.legs == Legwear::Greaves {
        legs::greave(&mut m, p, side);
    } else {
        match avatar.costume.feet {
            Footwear::Auto => return limbs::gaiter(p, side, avatar.worn),
            Footwear::Sandals => boots::puttees(&mut m, p, side),
            Footwear::Turnshoes => boots::stocking(&mut m, p),
            Footwear::Highboots => boots::shaft(&mut m, p, side),
            Footwear::Sabatons => boots::ankle(&mut m, p, side),
        }
    }
    m
}

pub(super) fn shoe(p: &Palette, avatar: Avatar, side: f32) -> Sculpt {
    if avatar.costume.feet == Footwear::Auto {
        limbs::shoe(p, avatar.worn)
    } else {
        boots::shoe(p, avatar.costume.feet, side)
    }
}

// Broad reflected sky bands and a narrow bright edge on polished ridges.
// The web preview and the in-game cloth material both read this paint.
fn glint(angle: f32) -> f32 {
    let bright = (angle * 3. + 0.64).cos();
    0.72 + 0.33 * bright + 1.48 * bright.max(0.).powi(8) + 0.16 * (angle * 6.).sin()
}

fn jewel(m: &mut Sculpt, p: &Palette, at: Vec3, size: f32) {
    let scale = vec3(size, size * 1.27, size * 0.52);
    m.bead(p.ink, at, scale);
    m.bead(p.gold, at + Vec3::Z * size * 0.19, scale * 0.95);
    m.bead(p.jewel, at + Vec3::Z * size * 0.51, scale * 0.68);
    m.bead(p.ivory, at + vec3(-0.2, 0.29, 0.82) * size, scale * 0.17);
}
