use super::*;
use baylee_world_protocol::{Back, Coat, Cuffs, Footwear, Shoulders};
use bevy::mesh::VertexAttributeValues::Float32x4;

fn finishes_joint(model: Item, joint: Joint) -> bool {
    matches!(
        (model, joint),
        (Item::Crown | Item::Hood, Joint::Head)
            | (Item::Mantle, Joint::Body | Joint::Mantle)
            | (Item::Pauldrons, Joint::Sleeve(_))
            | (Item::Band, Joint::Wrist(1))
            | (Item::Charm, Joint::Body)
            | (Item::Boots, Joint::Shin(_) | Joint::Shoe(_))
    )
}

fn colors(mesh: &Mesh) -> &[[f32; 4]] {
    let Some(Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
        panic!("missing vertex paint");
    };
    colors
}

#[test]
fn upgrades_keep_the_fit_and_change_only_the_fitted_pieces() {
    let actor = Avatar::player(Appearance {
        style: 2,
        ..default()
    });
    for model in Item::ALL
        .into_iter()
        .filter(|item| item.model() == Some(*item))
    {
        let standard = actor.equipped(&[model]);
        let pieces = standard
            .parts()
            .into_iter()
            .map(|(joint, part)| (joint, part.mesh()))
            .collect::<Vec<_>>();
        let mut finishes = Vec::new();
        for item in Item::ALL
            .into_iter()
            .filter(|item| item.model() == Some(model))
        {
            let upgraded = actor.equipped(&[item]);
            assert_eq!(standard == upgraded, model == item, "{item:?} wardrobe key");
            let parts = upgraded.parts();
            assert_eq!(pieces.len(), parts.len());
            let mut paint = Vec::new();
            for ((joint, original), (_, part)) in pieces.iter().zip(parts) {
                let mesh = part.mesh();
                for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
                    assert_eq!(
                        mesh.attribute(attribute),
                        original.attribute(attribute),
                        "{item:?} fit"
                    );
                }
                let before = colors(original);
                let after = colors(&mesh);
                if item != model && finishes_joint(model, *joint) {
                    let changed = before
                        .iter()
                        .zip(after)
                        .filter(|(left, right)| left.map(f32::to_bits) != right.map(f32::to_bits))
                        .count();
                    assert!(changed > 60, "{item:?} only changed {changed} vertices");
                    if matches!(
                        joint,
                        Joint::Head | Joint::Body | Joint::Wrist(_) | Joint::Sleeve(_)
                    ) {
                        assert_eq!(&before[..100], &after[..100], "{item:?} base layer");
                    }
                } else {
                    assert_eq!(before, after, "{item:?} changed unrelated paint");
                }
                if finishes_joint(model, *joint) {
                    paint.extend_from_slice(after);
                }
            }
            assert!(
                !paint.is_empty() && !finishes.contains(&paint),
                "{item:?} has no distinct finish"
            );
            finishes.push(paint);
        }
    }
}

#[test]
fn explicit_costumes_hide_upgrades_but_leave_the_ring_and_necklace_visible() {
    let actor = Avatar::npc(default(), NpcRole::Warden).costumed(NpcCostume {
        species: NpcSpecies::Satyr,
        head: Headdress::Circlet,
        shoulders: Shoulders::Sunburst,
        arms: Cuffs::Gilded,
        coat: Coat::Astral,
        back: Back::Cape,
        feet: Footwear::Sabatons,
        ..default()
    });
    let before = actor.equipped(&[Item::Band, Item::Charm]);
    let after = actor.equipped(&[
        Item::Eclipse,
        Item::OracleEye,
        Item::ThornDiadem,
        Item::Nightveil,
        Item::Voidsteps,
    ]);
    for ((joint, left), (_, right)) in before.parts().into_iter().zip(after.parts()) {
        let first = left.mesh();
        let second = right.mesh();
        assert_eq!(
            first.attribute(Mesh::ATTRIBUTE_POSITION),
            second.attribute(Mesh::ATTRIBUTE_POSITION)
        );
        assert_eq!(
            colors(&first) != colors(&second),
            matches!(joint, Joint::Wrist(1) | Joint::Body)
        );
    }
}
