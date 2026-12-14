use super::*;
use crate::avatar::gait::Gait;
use crate::avatar::motion::Build;

#[test]
fn contact_rolls_from_heel_to_toe_and_the_elbow_counters_the_knee() {
    for speed in [1.4, 3.2, 5.] {
        let avatar = Avatar::player(default());
        let support = Gait::support_fraction(Build::for_avatar(avatar), speed);
        for side in 0..2 {
            let frame = |progress: f32| {
                let offset = if side == 0 { 0.5 } else { 0. };
                let phase = (progress + offset) * TAU;
                Pose::sample(avatar, &ActorMotion { speed, phase }, 1., false)
            };
            let shoe = |progress| frame(progress).at(Joint::Shoe(side));
            let contact = |progress, z| shoe(progress).transform_point(vec3(0., -0.1, z)).y;
            assert!(contact(0., 0.22) > 0.02);
            assert!(contact(support, -0.1) > 0.055);
            let recovery = support + (1. - support) * 0.44;
            assert!(contact(recovery, -0.1) > 0.10);
            assert!(contact(recovery, 0.22) > 0.044);

            let touchdown = frame(0.);
            let launch = frame(support);
            let elbow = |pose: &Pose| pose.at(Joint::Wrist(side)).translation.z;
            assert!(elbow(&launch) > elbow(&touchdown) + 0.09);
        }
    }
}

#[test]
fn weight_shifts_at_rest_without_sliding_either_boot() {
    let avatar = Avatar::player(default());
    let pose = |seconds| Pose::sample(avatar, &ActorMotion::default(), seconds, false);
    let left = pose(1.8);
    let right = pose(5.4);
    let hip = |frame: &Pose| frame.at(Joint::Body).translation.x;
    assert!(hip(&left) > 0.018 && hip(&right) < -0.018);
    for side in 0..2 {
        let joint = Joint::Shoe(side);
        assert_eq!(left.at(joint), right.at(joint));
        assert_ne!(left.at(Joint::Thigh(side)), right.at(Joint::Thigh(side)));
    }
}

#[test]
fn changing_step_does_not_snap_the_boot_at_landing_or_lift() {
    let avatar = Avatar::player(default());
    for speed in [0.8, 1.4, 3., 5.] {
        let support = Gait::support_fraction(Build::for_avatar(avatar), speed);
        let sole = |cycle: f32| {
            let phase = cycle * TAU;
            let pose = Pose::sample(avatar, &ActorMotion { speed, phase }, 0., false);
            pose.at(Joint::Shoe(1))
                .transform_point(vec3(0., -0.1, 0.22))
        };
        for phase in [support, 1.] {
            let step = 0.0001;
            let before = (sole(phase) - sole(phase - step)) / step;
            let after = (sole(phase + step) - sole(phase)) / step;
            assert!(
                before.distance(after) < 0.07,
                "{speed}: {before} to {after}"
            );
        }
    }
}
