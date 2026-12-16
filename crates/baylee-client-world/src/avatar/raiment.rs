//! Dress the same articulated model that the player wears. Automatic slots
//! keep the occupation's cut and any equipped item. Overrides replace only
//! the relevant piece, so a change of coat never costs a hat or boots.

mod coat;
mod drape;
mod fit;
mod gear;
mod leather;
mod metal;
mod robes;
#[cfg(test)]
mod tests;

use baylee_world_protocol::{Back, Coat, Dye, Item, NpcSpecies, Shoulders, Trim};

use super::{
    Avatar, Joint, Palette, SIDES, Sculpt, finery, finish::Mantle, limbs, motion::Build, outfit,
    palette::Paint, tailoring,
};

/// Dye acts on textiles and the stain on hide. The trim metal colours the
/// fittings and leaves a subtler reflection on steel. Do not recolour skin.
pub(super) fn tint(p: &mut Palette, avatar: Avatar) {
    let swatch = match avatar.costume.dye {
        Dye::Auto => None,
        Dye::Pearl => Some([232, 221, 193]),
        Dye::Amber => Some([221, 137, 48]),
        Dye::Oxblood => Some([139, 32, 51]),
        Dye::Rose => Some([204, 83, 112]),
        Dye::Heather => Some([145, 87, 148]),
        Dye::Indigo => Some([66, 71, 140]),
        Dye::Azure => Some([34, 127, 188]),
        Dye::Lagoon => Some([32, 135, 136]),
        Dye::Moss => Some([89, 131, 76]),
        Dye::Umber => Some([131, 81, 59]),
        Dye::Graphite => Some([55, 61, 73]),
    };
    if let Some(swatch) = swatch {
        p.cloth = Paint::from(swatch);
        p.hem = p.ink.mix(p.cloth, 0.18);
        p.leather = p.leather.mix(p.cloth, 0.18);
    }
    p.gold = Paint::from(match avatar.costume.trim {
        Trim::Auto => return,
        Trim::Brass => [214, 166, 76],
        Trim::Silver => [202, 214, 219],
        Trim::Copper => [200, 115, 72],
        Trim::Obsidian => [58, 56, 77],
        Trim::Jade => [72, 178, 150],
    });
    p.steel = p.steel.mix(p.gold, 0.17);
}

pub(super) fn hat(head: &mut Sculpt, p: &Palette, avatar: Avatar) {
    head.shape_layer(|m| gear::hat(m, p, avatar), |v| fit::headpiece(p, v));
}

pub(super) fn dress(parts: &mut Vec<(Joint, Sculpt)>, p: &Palette, avatar: Avatar) {
    let start = parts.len();
    assemble(parts, p, avatar);
    for (joint, mesh) in &mut parts[start..] {
        fit::garment(mesh, *joint, p.gender);
    }
}

fn assemble(parts: &mut Vec<(Joint, Sculpt)>, p: &Palette, avatar: Avatar) {
    let clothes = avatar.costume;
    let fitted = Build::for_avatar(avatar);
    let inherited = clothes.shoulders == Shoulders::Auto;
    let shoulders = avatar.worn.shoulders.filter(|_| inherited);
    let mantle = shoulders
        .filter(|item| item.model() == Some(Item::Mantle))
        .map(|item| Mantle::new(p, item));
    let (mut body, hem) = if clothes.coat == Coat::Auto {
        (
            outfit::tunic(p, avatar.role, avatar.worn, inherited),
            outfit::hem(p, avatar.role),
        )
    } else {
        (coat::body(p, avatar), drape::hem(p, clothes, fitted))
    };
    if let Some(finish) = mantle {
        finery::mantle(&mut body, p, finish);
    } else if matches!(clothes.shoulders, Shoulders::Scarf | Shoulders::Fur) {
        gear::collar(&mut body, p, avatar);
    }
    body.fit_waist(fitted);
    parts.push((Joint::Body, body));
    parts.push((Joint::Hem, hem));
    let wings = matches!(
        clothes.species,
        NpcSpecies::Angel
            | NpcSpecies::Demon
            | NpcSpecies::Drake
            | NpcSpecies::Raven
            | NpcSpecies::Owl
            | NpcSpecies::Hawk
    );
    let back = match clothes.back {
        Back::Auto if wings => None,
        Back::Auto => Some(outfit::mantle(p, avatar.role, mantle)),
        Back::Bare => None,
        other => Some(drape::back(p, other, fitted)),
    };
    if let Some(back) = back {
        parts.push((Joint::Mantle, back));
    }
    for (index, side) in SIDES.into_iter().enumerate() {
        let mut sleeve = if inherited && clothes.coat == Coat::Auto {
            limbs::sleeve(p, side, avatar.role)
        } else {
            coat::sleeve(p, clothes.coat)
        };
        if inherited {
            if let Some(item) = shoulders.filter(|item| item.model() == Some(Item::Pauldrons)) {
                finery::pauldron(&mut sleeve, p, side, item);
            }
        } else if clothes.shoulders != Shoulders::Bare {
            gear::shoulders(&mut sleeve, p, avatar, side);
        }
        parts.extend([
            (Joint::Sleeve(index), sleeve),
            (Joint::Wrist(index), gear::wrist(p, avatar, side)),
            (Joint::Thigh(index), gear::thigh(p, avatar, side)),
            (Joint::Shin(index), gear::shin(p, avatar, side)),
            (Joint::Shoe(index), gear::shoe(p, avatar, side)),
        ]);
    }
}
