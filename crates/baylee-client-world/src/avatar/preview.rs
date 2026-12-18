//! An editor snapshot of the actual rig. No display, GPU, assets or
//! simulation required. Keep mesh generation in the same path as play.

use baylee_world_protocol::{Appearance, Item, NpcCostume, NpcRole};
use bevy::mesh::VertexAttributeValues::{Float32x3, Float32x4};
use bevy::prelude::*;

use super::{ActorMotion, Avatar, Joint, Pose};

const HEADER: usize = 12;
const STRIDE: usize = 24;
const MAX_JOINTS: usize = 48;
const IDLE_FRAMES: u16 = 78;
const CYCLE_MS: u32 = 6500;

// Keep the full vertex positions for framing and ground contact. WebGL
// normalizes both integer attributes on upload. Reserve headroom for
// highlights above 1.0 in the linear palette.
fn vertex(out: &mut Vec<u8>, point: Vec3, normal: Vec3, rgb: [f32; 3]) -> Option<()> {
    if !point.is_finite() || !normal.is_finite() || !rgb.iter().all(|v| v.is_finite()) {
        return None;
    }
    for v in point.to_array() {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for v in normal.to_array() {
        let packed = (v * f32::from(i16::MAX)).round() as i16;
        out.extend_from_slice(&packed.to_le_bytes());
    }
    for v in rgb {
        let packed = (v * (f32::from(u16::MAX) / 4.)).round() as u16;
        out.extend_from_slice(&packed.to_le_bytes());
    }
    Some(())
}

fn triangles(out: &mut Vec<u8>, count: u32, indices: &[u32]) {
    // WebGL reserves the largest index for primitive restart.
    if u16::try_from(count).is_ok() {
        out.reserve(indices.len() * 2);
        for &index in indices {
            out.extend_from_slice(&(index as u16).to_le_bytes());
        }
    } else {
        out.reserve(indices.len() * 4);
        for &index in indices {
            out.extend_from_slice(&index.to_le_bytes());
        }
    }
}

struct Piece {
    joint: Joint,
    end: u32,
    inverse_bind: Mat4,
}

// Only the face uses this texture. Keep the 24-byte base stride, including
// for fur, clothes and hair. Gaps within the span retain the zero sentinel.
#[derive(Default)]
struct Skin {
    first: u32,
    coords: Vec<[u16; 2]>,
}

impl Skin {
    fn add(&mut self, vertex: u32, uv: [f32; 2]) -> Option<()> {
        if uv.iter().all(|&c| c == 0.) {
            return Some(());
        }
        if !uv.iter().all(|v| (0.0..=1.0).contains(v)) {
            return None;
        }
        if self.coords.is_empty() {
            self.first = vertex;
        }
        self.coords.resize((vertex - self.first) as usize, [0; 2]);
        self.coords
            .push(uv.map(|v| (v * f32::from(u16::MAX)).round() as u16));
        Some(())
    }

    fn write(self, out: &mut Vec<u8>) -> Option<()> {
        out.resize(out.len().next_multiple_of(4), 0);
        out.extend_from_slice(&self.first.to_le_bytes());
        out.extend_from_slice(&u32::try_from(self.coords.len()).ok()?.to_le_bytes());
        for value in self.coords.into_iter().flatten() {
            out.extend_from_slice(&value.to_le_bytes());
        }
        Some(())
    }
}

// Blend the last second of an earlier idle into the first second of the
// next. Blend the joint poses before their bind conversion so a rotating
// shoulder preserves both its reach and the orientation of its sleeve.
fn loop_pose(avatar: Avatar, pieces: &[Piece], out: &mut Vec<u8>) -> Option<()> {
    if pieces.is_empty() || pieces.len() > MAX_JOINTS {
        return None;
    }
    out.extend_from_slice(&u16::try_from(pieces.len()).ok()?.to_le_bytes());
    out.extend_from_slice(&IDLE_FRAMES.to_le_bytes());
    out.extend_from_slice(&CYCLE_MS.to_le_bytes());
    for piece in pieces {
        out.extend_from_slice(&piece.end.to_le_bytes());
    }
    let period = CYCLE_MS as f32 * 0.001;
    let sample = |t| Pose::sample(avatar, &ActorMotion::default(), t, false);
    out.reserve(usize::from(IDLE_FRAMES) * pieces.len() * 64);
    for frame in 0..IDLE_FRAMES {
        let t = period * f32::from(frame) / f32::from(IDLE_FRAMES);
        let pose = sample(t);
        let tail = (t < 1.).then(|| sample(t + period));
        for piece in pieces {
            let mut part = pose.at(piece.joint);
            if let Some(previous) = &tail {
                let prev = previous.at(piece.joint);
                let k = t * t * (3. - 2. * t);
                part.translation = prev.translation.lerp(part.translation, k);
                part.rotation = prev.rotation.slerp(part.rotation, k);
                part.scale = prev.scale.lerp(part.scale, k);
            }
            let delta = part.to_matrix() * piece.inverse_bind;
            if !delta.is_finite() {
                return None;
            }
            for value in delta.to_cols_array() {
                out.extend_from_slice(&value.to_le_bytes());
            }
        }
    }
    Some(())
}

/// Bake one resting mesh and a reusable skeletal idle for the local editor.
/// BFM3 retains BFM1's little-endian geometry after its magic: two u32
/// counts, interleaved vertices (3 × f32 position, 3 × snorm16 normal,
/// 3 × unorm16 linear RGB / 4) and indices (u16 up to 65535 vertices,
/// u32 thereafter). After four-byte alignment, the first vertex and count
/// (both u32) precede that many unorm16 UV pairs in head space. A zero
/// pair means no skin. The unchanged BFM2 motion trailer contains two u16
/// counts (joints and samples), a u32 period in ms, one exclusive u32 vertex
/// end per joint and a column-major f32 matrix per sample and joint.
/// See web/world-editor/src/preview.ts.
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
    let mut buffer = vec![0; HEADER];
    let mut base = 0u32;
    let mut indices = Vec::new();
    let mut pieces = Vec::new();
    let mut skin = Skin::default();
    for (joint, surface) in avatar.parts() {
        let mut next = base;
        for uv in surface.complexion() {
            skin.add(next, uv)?;
            next = next.checked_add(1)?;
        }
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
        if next - base != count || normals.len() != points.len() || colors.len() != points.len() {
            return None;
        }
        buffer.reserve(points.len() * STRIDE);
        for ((&pos, &normal), &[r, g, b, _]) in points.iter().zip(normals).zip(colors) {
            let at = transform.transform_point(Vec3::from_array(pos));
            // Inverse transpose for independent skull and limb scaling.
            let n = (transform.rotation * (Vec3::from_array(normal) / transform.scale))
                .normalize_or_zero();
            vertex(&mut buffer, at, n, [r, g, b])?;
        }
        for index in mesh.indices()?.iter() {
            let local = u32::try_from(index).ok()?;
            if local >= count {
                return None;
            }
            indices.push(base.checked_add(local)?);
        }
        base = next;
        if count > 0 {
            pieces.push(Piece {
                joint,
                end: base,
                inverse_bind: transform.to_matrix().inverse(),
            });
        }
    }
    buffer[..4].copy_from_slice(b"BFM3");
    buffer[4..8].copy_from_slice(&base.to_le_bytes());
    buffer[8..HEADER].copy_from_slice(&u32::try_from(indices.len()).ok()?.to_le_bytes());
    triangles(&mut buffer, base, &indices);
    skin.write(&mut buffer)?;
    loop_pose(avatar, &pieces, &mut buffer)?;
    Some(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Coat, NpcSpecies, People};
    use std::collections::BTreeSet;

    #[test]
    fn packed_attributes_retain_sign_and_bright_materials() {
        let mut bytes = vec![];
        vertex(&mut bytes, Vec3::X, Vec3::NEG_Y, [0., 1., 2.]).unwrap();
        assert_eq!(bytes.len(), STRIDE);
        assert_eq!(&bytes[..4], &1_f32.to_le_bytes());
        assert_eq!(&bytes[14..16], &(-i16::MAX).to_le_bytes());
        assert_eq!(&bytes[18..], &[0, 0, 0, 64, 0, 128]);
        assert!(vertex(&mut bytes, Vec3::NAN, Vec3::X, [1.; 3]).is_none());
    }

    #[test]
    fn skin_coordinates_exclude_plain_vertices_and_keep_internal_gaps() {
        let mut skin = Skin::default();
        skin.add(0, [0.; 2]).unwrap();
        skin.add(1, [0.25, 0.5]).unwrap();
        skin.add(2, [0.; 2]).unwrap();
        skin.add(3, [0.75, 1.]).unwrap();
        skin.add(4, [0.; 2]).unwrap();
        assert_eq!(skin.first, 1);
        assert_eq!(skin.coords, [[16384, 32768], [0, 0], [49151, 65535]]);
        assert!(skin.add(5, [f32::NAN, 0.5]).is_none());
    }

    #[test]
    fn the_skin_span_is_empty_for_fur_and_covers_only_part_of_the_human_mesh() {
        for people in [People::Human, People::Catfolk, People::Foxfolk] {
            let appearance = Appearance {
                people,
                ..default()
            };
            let mesh = npc_mesh(NpcRole::Guide, appearance, &[], NpcCostume::default()).unwrap();
            let word = |at| u32::from_le_bytes(mesh[at..at + 4].try_into().unwrap()) as usize;
            let vertices = word(4);
            let width = if u16::try_from(vertices).is_ok() {
                2
            } else {
                4
            };
            let skin = (HEADER + STRIDE * vertices + word(8) * width).next_multiple_of(4);
            let count = word(skin + 4);
            assert!(word(skin) + count <= vertices);
            assert!(count < vertices);
            assert_eq!(count > 0, people == People::Human);
        }
    }

    #[test]
    fn compact_indices_never_emit_a_primitive_restart() {
        let mut bytes = vec![];
        triangles(&mut bytes, 65_535, &[65_534]);
        assert_eq!(bytes, [254, 255]);
        bytes.clear();
        triangles(&mut bytes, 65_536, &[65_535]);
        assert_eq!(bytes, [255, 255, 0, 0]);
    }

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
            assert_eq!(&mesh[..4], b"BFM3");
            let vertices = word(4);
            let indices = word(8);
            assert!(vertices > 100 && vertices < 100_000 && indices > 100 && indices < 300_000);
            assert_eq!(indices % 3, 0);
            let end = HEADER + STRIDE * vertices as usize;
            let width = if u16::try_from(vertices).is_ok() {
                2
            } else {
                4
            };
            let last_index = end + width * indices as usize;
            let skin = last_index.next_multiple_of(4);
            let samples = word(skin + 4);
            assert!(word(skin) + samples <= vertices);
            let rig = skin + 8 + samples as usize * 4;
            let joints = (word(rig) & 0xffff) as usize;
            assert!((1..=MAX_JOINTS).contains(&joints));
            assert_eq!(word(rig) >> 16, u32::from(IDLE_FRAMES));
            assert_eq!(word(rig + 4), CYCLE_MS);
            let matrices = rig + 8 + 4 * joints;
            assert_eq!(word(matrices - 4), vertices);
            let sample_size = joints * 64;
            assert_eq!(
                mesh.len(),
                matrices + sample_size * usize::from(IDLE_FRAMES)
            );
            assert_ne!(
                &mesh[matrices..matrices + sample_size],
                &mesh[matrices + sample_size..matrices + sample_size * 2]
            );
            for offset in (HEADER..end).step_by(STRIDE) {
                for axis in [0, 4, 8] {
                    let v = f32::from_bits(word(offset + axis));
                    assert!(
                        v.is_finite() && v.abs() < 4.,
                        "{costume:?} invalid vertex component {v}"
                    );
                }
            }
            for bytes in mesh[end..last_index].chunks_exact(width) {
                let index = if width == 2 {
                    u32::from(u16::from_le_bytes(bytes.try_into().unwrap()))
                } else {
                    u32::from_le_bytes(bytes.try_into().unwrap())
                };
                assert!(index < vertices);
            }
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
