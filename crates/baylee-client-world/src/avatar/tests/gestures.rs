use super::*;

#[test]
fn each_traveller_has_a_distinct_idle_with_planted_boots_and_attached_bracers() {
    let mut signatures = Vec::new();
    for people in People::PLAYABLE {
        let hero = Avatar::player(Appearance {
            people,
            ..default()
        })
        .equipped(&[Item::Boots, Item::Band, Item::Pauldrons]);
        let still = Pose::sample(hero, &default(), 0., true);
        let mut signature = Vec::new();
        let mut rotation = 0_f32;
        for frame in 0..80_u16 {
            let pose = Pose::sample(hero, &default(), f32::from(frame) * 0.1, false);
            signature.push(pose.at(Joint::Head).rotation);
            for i in 0..2 {
                assert_eq!(pose.at(Joint::Shoe(i)), still.at(Joint::Shoe(i)));
                let sleeve = pose.at(Joint::Sleeve(i));
                let wrist = pose.at(Joint::Wrist(i));
                let joint = sleeve.transform_point(vec3(0., -0.246, 0.));
                assert!(joint.distance(wrist.translation) < 1e-5);
                rotation = rotation.max(
                    wrist
                        .rotation
                        .angle_between(still.at(Joint::Wrist(i)).rotation),
                );
            }
        }
        assert!(rotation > 0.24, "no visible hand gesture for {people:?}");
        assert!(!signatures.contains(&signature));
        signatures.push(signature);
    }
}

#[test]
fn alert_ears_pivot_independently_at_the_skull_for_both_coats() {
    for people in [People::Catfolk, People::Foxfolk] {
        let hero = Avatar::player(Appearance {
            people,
            height: Appearance::MAX_HEIGHT,
            ..default()
        });
        assert_eq!(
            hero.parts()
                .iter()
                .filter(|(joint, _)| matches!(joint, Joint::Ear(_)))
                .count(),
            2
        );
        let mut max_difference = 0_f32;
        for frame in 0..70_u16 {
            let pose = Pose::sample(hero, &default(), f32::from(frame) * 0.05, false);
            let head = pose.at(Joint::Head);
            let angles = [0, 1].map(|i| {
                let ear = pose.at(Joint::Ear(i));
                let root = features::ear_root(SIDES[i]) * 0.01;
                let attachment = head.transform_point(root);
                assert!(attachment.distance(ear.transform_point(root)) < 1e-5);
                ear.rotation.angle_between(head.rotation)
            });
            max_difference = max_difference.max((angles[1] - angles[0]).abs());
        }
        assert!(max_difference > 0.12);
    }
}

#[test]
fn an_addressed_warden_greets_the_visitor_and_reduced_motion_holds_the_rest_pose() {
    let mut attention = Attention::default();
    attention.advance(0.44, Vec2::ZERO, true);
    let actor = Avatar::npc(default(), NpcRole::Warden);
    let scan = Pose::sample(actor, &default(), 3.4, false);
    let greeting = Pose::perform(actor, &default(), 3.4, false, attention);
    let gaze = |frame: &Pose| frame.at(Joint::Head).rotation * Vec3::Z;
    assert!(gaze(&scan).x > 0.18);
    assert!(gaze(&greeting).x.abs() < 0.08 && gaze(&greeting).y < 0.);
    let frozen = Pose::perform(actor, &default(), 3.4, true, attention);
    let still = Pose::sample(actor, &default(), 0., true);
    for (joint, _) in actor.parts() {
        assert_eq!(frozen.at(joint), still.at(joint));
    }
}
