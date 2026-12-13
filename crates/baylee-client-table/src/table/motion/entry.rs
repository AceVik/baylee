//! The starting pose lives in the arriving card's own axes. All seats
//! therefore see a land slide from their side and a creature lean forward.
//! The existing glide owns the rest, including retargeting a moving row.
use baylee_core::types::{SupertypeSet, TypeSet};
use bevy::prelude::*;

pub(in crate::table) fn arrive(
    stand: Option<Transform>,
    target: &Transform,
    card: Option<&baylee_view::PublicObject>,
) -> Transform {
    // A card already visible in a graveyard or exile must travel from there.
    if let Some(card) = card
        && stand.is_none()
    {
        return pose(target, card.types, card.supertypes);
    }
    super::entrance_from(stand, target)
}

fn pose(target: &Transform, types: TypeSet, supers: SupertypeSet) -> Transform {
    // (lift, uniform scale, tilt about the short edge, turn, local travel).
    // Planeswalkers retain their high, face-forward reveal even if legendary.
    let (lift, scale, tilt, turn, shift) = if types.contains(TypeSet::PLANESWALKER) {
        (1.72, 0.80, 0.66, 0.0, -0.07)
    } else if supers.contains(SupertypeSet::LEGENDARY) {
        (1.86, 1.14, 0.10, -0.36, 0.0)
    } else if types.contains(TypeSet::LAND) {
        (0.18, 0.99, 0.065, 0.04, -0.48)
    } else if types.contains(TypeSet::CREATURE) {
        (1.03, 0.78, -0.36, 0.05, -0.19)
    } else {
        return super::entrance(target);
    };
    Transform {
        translation: target.translation
            + Vec3::Y * lift
            + target.rotation * Vec3::Y * (shift * target.scale.y),
        rotation: target.rotation * Quat::from_rotation_x(tilt) * Quat::from_rotation_z(turn),
        scale: target.scale * scale,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entrances_differ_by_kind_and_follow_rotated_seats() {
        let target = Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
        let none = SupertypeSet::default();
        let land = pose(&target, TypeSet::LAND, none);
        let creature = pose(&target, TypeSet::CREATURE, none);
        let legend = pose(&target, TypeSet::CREATURE, SupertypeSet::LEGENDARY);
        let walker = pose(&target, TypeSet::PLANESWALKER, SupertypeSet::LEGENDARY);
        assert!(
            land.translation.y < creature.translation.y
                && creature.translation.y < walker.translation.y
        );
        assert!(legend.scale.x > 1. && creature.scale.x < 1.);
        assert_ne!(walker.rotation, legend.rotation);
        let other =
            Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI) * target.rotation);
        let across = pose(&other, TypeSet::LAND, none);
        assert!(
            land.translation.z > 0. && (land.translation.z + across.translation.z).abs() < 1e-5
        );
        let pile = Transform::from_xyz(3., 1., 2.);
        assert_eq!(arrive(Some(pile), &target, None), pile);
    }
}
