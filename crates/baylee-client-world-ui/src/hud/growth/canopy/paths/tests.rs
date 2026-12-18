use super::*;
use baylee_world_protocol::{
    People,
    rpg::{MAX_LEVEL, Talent::*, TalentEdit::Learn, Tree},
};

fn learn(talents: &mut Talents, node: Talent) {
    if talents.rank(node) == 0 {
        for parent in node.prerequisite().into_iter().chain(node.second_parent()) {
            learn(talents, parent);
        }
        assert!(talents.edit(Learn(node), MAX_LEVEL, People::Human, 0));
    }
}

#[test]
fn learning_lights_the_next_choices_even_between_point_awards() {
    let mut hero = Talents::default();
    for node in Talent::ALL {
        assert_eq!(
            Branch::new(&hero, node, true).reachable(),
            node.prerequisite().is_none()
        );
    }
    assert!(hero.edit(Learn(Foresight), 2, People::Human, 0));
    assert!(!hero.active(Foresight, 0));
    assert_eq!(Branch::new(&hero, Foresight, false).reach, Reach::Learned);
    for next in [MysticSocket, SecondChance, Preparation] {
        assert!(Branch::new(&hero, next, false).reachable());
    }
    assert_eq!(Branch::new(&hero, Signature, true).reach, Reach::Locked);
    assert!(hero.edit(Learn(SecondChance), 3, People::Human, 0));
    assert!(Branch::new(&hero, Signature, false).reachable());
}

#[test]
fn preview_cannot_light_a_half_bridge_or_a_third_mastery() {
    let mut hero = Talents::default();
    learn(&mut hero, Ambush);
    assert_eq!(Branch::new(&hero, Stargazer, true).reach, Reach::Locked);
    learn(&mut hero, Insight);
    assert!(Branch::new(&hero, Stargazer, false).reachable());
    learn(&mut hero, Archmage);
    learn(&mut hero, Immortal);
    learn(&mut hero, Wildcall);
    learn(&mut hero, Hoard);
    assert!(hero.prerequisites_met(Beastlord));
    assert_eq!(Branch::new(&hero, Beastlord, true).reach, Reach::Locked);
    assert_eq!(Branch::new(&hero, Immortal, false).reach, Reach::Learned);
}

#[test]
fn each_strand_runs_between_the_correct_rims_without_reversing() {
    for node in Talent::ALL {
        assert_eq!(
            origins(node).count(),
            1 + usize::from(node.second_parent().is_some())
        );
        for parent in origins(node) {
            let (a, b) = strand(parent, node);
            let origin = parent.map_or(Vec2::ZERO, point);
            let target = point(node);
            let delta = target - origin;
            assert!((b - a).dot(delta) > 0., "{parent:?} to {node:?}");
            assert!(a.distance(origin) < parent.map_or(HEART, diameter) * 0.5);
            assert!(b.distance(target) < diameter(node) * 0.5);
            assert!((a - origin).perp_dot(delta.normalize()).abs() < 0.001);
            assert!((b - origin).perp_dot(delta.normalize()).abs() < 0.001);
        }
    }
}

#[test]
fn even_a_traced_locked_path_is_quieter_than_the_next_choice() {
    for school in Tree::ALL {
        let stroke = |reach, traced| Branch { reach, traced }.stroke(tint(school));
        let locked = stroke(Reach::Locked, true);
        let next = stroke(Reach::Next, false);
        let learned = stroke(Reach::Learned, false);
        assert!(locked.width < next.width && next.width < learned.width);
        assert!(locked.ink.alpha() < next.ink.alpha());
        assert!(stroke(Reach::Next, true).ink.alpha() < learned.ink.alpha());
    }
}
