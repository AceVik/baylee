//! An editor snapshot of the actual rig. No display, GPU, assets or
//! simulation required. Keep mesh generation in the same path as play.

use baylee_world_protocol::{Appearance, Item, NpcCostume, NpcRole};
use bevy::mesh::VertexAttributeValues::{Float32x3, Float32x4};
use bevy::prelude::*;

use super::{ActorMotion, Avatar, Pose};

/// Bake the NPC in its resting pose. The two little-endian u32 counts are
/// followed by vertices (position, normal, linear RGB as nine f32) and u32
/// triangle indices. Invalid appearances and conflicting gear return None.
pub fn npc_mesh(
    role: NpcRole,
    appearance: Appearance,
    equipped: &[Item],
    costume: NpcCostume,
) -> Option<Vec<u8>> {
    if !appearance.valid() || !baylee_world_protocol::valid_equipment(equipped) {
        return None;
    }
    let avatar = Avatar::npc(appearance, role)
        .costumed(costume)
        .equipped(equipped);
    let pose = Pose::sample(avatar, &ActorMotion::default(), 0., true);
    let mut buffer = vec![0; 8];
    let mut base = 0u32;
    let mut indices = Vec::new();
    for (joint, surface) in avatar.parts() {
        let mesh = surface.mesh();
        let Float32x3(points) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)? else {
            return None;
        };
        let Float32x3(normals) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)? else {
            return None;
        };
        let Float32x4(colors) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)? else {
            return None;
        };
        let transform = pose.at(joint);
        let count = u32::try_from(points.len()).ok()?;
        if normals.len() != points.len() || colors.len() != points.len() {
            return None;
        }
        buffer.reserve(points.len() * 36);
        for ((&pos, &normal), &[r, g, b, _]) in points.iter().zip(normals).zip(colors) {
            let at = transform.transform_point(Vec3::from_array(pos));
            // Inverse transpose for independent skull and limb scaling.
            let n = (transform.rotation * (Vec3::from_array(normal) / transform.scale))
                .normalize_or_zero();
            for component in [at.x, at.y, at.z, n.x, n.y, n.z, r, g, b] {
                buffer.extend_from_slice(&component.to_le_bytes());
            }
        }
        for index in mesh.indices()?.iter() {
            let local = u32::try_from(index).ok()?;
            if local >= count {
                return None;
            }
            indices.push(base.checked_add(local)?);
        }
        base = base.checked_add(count)?;
    }
    buffer[..4].copy_from_slice(&base.to_le_bytes());
    buffer[4..8].copy_from_slice(&u32::try_from(indices.len()).ok()?.to_le_bytes());
    buffer.reserve(indices.len() * 4);
    for index in indices {
        buffer.extend_from_slice(&index.to_le_bytes());
    }
    Some(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Coat, NpcSpecies};
    use std::collections::BTreeSet;

    #[test]
    fn editor_geometry_is_finite_and_bounded_for_every_anatomy_and_coat() {
        for (species, coat) in NpcSpecies::ALL
            .into_iter()
            .map(|s| (s, Coat::Auto))
            .chain(Coat::ALL.into_iter().map(|c| (NpcSpecies::Base, c)))
        {
            let costume = NpcCostume {
                species,
                coat,
                ..default()
            };
            let mesh = npc_mesh(NpcRole::Warden, Appearance::default(), &[], costume).unwrap();
            let word =
                |offset: usize| u32::from_le_bytes(mesh[offset..offset + 4].try_into().unwrap());
            let vertices = word(0);
            let indices = word(4);
            assert!(vertices > 100 && vertices < 100_000 && indices > 100 && indices < 300_000);
            assert_eq!(indices % 3, 0);
            let end = 8 + 36 * vertices as usize;
            assert_eq!(mesh.len(), end + 4 * indices as usize);
            for offset in (8..end).step_by(4) {
                let v = f32::from_bits(word(offset));
                assert!(
                    v.is_finite() && v.abs() < 4.,
                    "{costume:?} invalid vertex component {v}"
                );
            }
            assert!(
                (end..mesh.len())
                    .step_by(4)
                    .all(|offset| word(offset) < vertices)
            );
        }
    }

    #[test]
    fn changing_the_species_changes_the_silhouette_even_with_a_shared_outfit() {
        let mut silhouettes = BTreeSet::new();
        for species in NpcSpecies::ALL {
            let avatar = Avatar::npc(Appearance::default(), NpcRole::Guide).costumed(NpcCostume {
                species,
                coat: Coat::Ranger,
                ..default()
            });
            let pose = Pose::sample(avatar, &ActorMotion::default(), 0., true);
            let mut contour = [[0_i32; 4]; 120];
            for (joint, surface) in avatar.parts() {
                let mesh = surface.mesh();
                let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                    panic!()
                };
                for &p in points {
                    let pos = pose.at(joint).transform_point(Vec3::from_array(p));
                    let row = &mut contour[((pos.y * 40.) as usize).min(119)];
                    for (dst, extent) in row.iter_mut().zip([pos.x, -pos.x, pos.z, -pos.z]) {
                        *dst = (*dst).max((extent * 1000.) as i32);
                    }
                }
            }
            assert!(
                silhouettes.insert(contour),
                "{species:?} matches an existing figure"
            );
        }
    }
}
