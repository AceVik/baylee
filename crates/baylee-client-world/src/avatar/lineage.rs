//! Additional actor anatomy is cosmetic. Every cut of clothing sits on the
//! same rig, while beaks, horns and ears turn with the head, independently
//! of the eyelids. A player with no NPC costume still uses the original rig.

mod beasts;
mod birds;
mod flight;
mod groves;
mod kin;
mod tails;

#[cfg(test)]
mod tests;

use baylee_world_protocol::{Headdress, NpcSpecies as Species, People};
use bevy::prelude::*;

use super::gait::Gait;
use super::motion::{Build, Joint};
use super::palette::{Paint, Palette};
use super::{Avatar, SIDES, Sculpt, face, hair, outfit};

pub(super) fn plate_height(avatar: Avatar) -> f32 {
    let crest = match avatar.costume.species {
        Species::Base => {
            return if avatar.appearance.people == People::Dwarf {
                1.94
            } else {
                2.22
            };
        }
        Species::Stag | Species::Angel | Species::Demon | Species::Hare | Species::Dryad => 0.62,
        Species::Drake | Species::Minotaur | Species::Troll => 0.59,
        _ => 0.52,
    };
    let build = Build::for_avatar(avatar);
    0.085 + 2. * build.bone + 0.637 * build.torso.y + crest
}

/// A separate set of pigments for each lineage. The six skin indices vary
/// from the species' own colour through a paler, warm, and darker range.
pub(super) fn palette(p: &mut Palette, avatar: Avatar) {
    let pigment = match avatar.costume.species {
        Species::Base | Species::Angel | Species::Satyr => return,
        Species::Orc => [102, 139, 94],
        Species::Goblin => [141, 171, 75],
        Species::Troll => [70, 145, 159],
        Species::Ogre => [186, 128, 99],
        Species::Demon => [169, 54, 59],
        Species::Raven => [46, 52, 81],
        Species::Owl => [164, 120, 87],
        Species::Hawk => [159, 78, 42],
        Species::Lizard => [62, 163, 135],
        Species::Drake => [105, 88, 161],
        Species::Wolf => [133, 147, 161],
        Species::Fox => [216, 99, 32],
        Species::Minotaur => [131, 76, 49],
        Species::Stag => [191, 131, 73],
        Species::Hare => [175, 140, 113],
        Species::Boar => [104, 73, 65],
        Species::Dryad => [131, 153, 85],
    };
    let base = Paint::from(pigment);
    p.skin = match avatar.appearance.skin {
        1 => base.mix(Paint::from([241, 233, 206]), 0.45),
        2 => base.tone(1.34).mix(Paint::from([238, 148, 57]), 0.09),
        3 => base.mix(Paint::from([124, 68, 51]), 0.26).tone(0.82),
        4 => base.mix(Paint::from([51, 72, 117]), 0.41).tone(0.65),
        5 => base.tone(0.27).mix(p.ink, 0.24),
        _ => base,
    };
}

pub(super) fn head(p: &Palette, avatar: Avatar) -> (Sculpt, Sculpt) {
    let bare = match avatar.costume.head {
        Headdress::Auto => avatar.worn.head.is_none(),
        Headdress::Bare | Headdress::Circlet => true,
        _ => false,
    };
    match avatar.costume.species {
        Species::Orc | Species::Goblin | Species::Troll | Species::Ogre => {
            kin::head(p, avatar, bare)
        }
        Species::Raven | Species::Owl | Species::Hawk => birds::head(p, avatar, bare),
        Species::Angel | Species::Demon | Species::Dryad => groves::head(p, avatar, bare),
        Species::Base => (face::head(p), face::eyes(p)),
        _ => beasts::head(p, avatar),
    }
}

pub(super) fn append(parts: &mut Vec<(Joint, Sculpt)>, p: &Palette, avatar: Avatar) {
    let species = avatar.costume.species;
    if let Some(tail) = tails::make(p, species) {
        parts.push((Joint::Tail, tail));
    }
    if let Some(shape) = flight::Wing::new(species) {
        shape.append(parts, p);
    }
}

pub(super) fn wings(species: Species, body: Transform, gait: &Gait, t: f32) -> [Transform; 4] {
    flight::Wing::new(species).map_or([Transform::IDENTITY; 4], |wing| wing.pose(body, gait, t))
}
