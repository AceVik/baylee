use super::*;

impl Bursts {
    /// Drive the sound sink without needing a window or a running game.
    pub(crate) fn result_time_for_test(&mut self, seconds: f32) {
        self.ending = Some(seconds);
    }
}

fn wave() -> Burst {
    Burst {
        origin: Vec2::ZERO,
        size: Vec2::new(1280., 720.),
        age: 0.,
    }
}

#[test]
fn two_eliminations_share_a_clock_and_a_repeated_public_view_never_fires_twice() {
    let ids = [PlayerId::new(0), PlayerId::new(1), PlayerId::new(2)];
    let mut effects = Bursts::default();
    for seat in ids {
        effects.observe(seat, false, || Some(wave()));
    }
    for seat in &ids[1..] {
        effects.observe(*seat, true, || Some(wave()));
    }
    assert!(effects.sound.pending(None));
    effects.advance(0.25, false, true);
    for seat in &ids[1..] {
        effects.observe(*seat, true, || panic!("duplicate"));
    }
    assert!(effects.hit(ids[0]).is_none());
    assert_eq!(effects.hits.len(), 2);
    assert_eq!(effects.reveal(), Some(0.));
    assert!(effects.waiting());
    effects.advance(0.5, false, true);
    assert!(
        effects
            .reveal()
            .is_some_and(|lit| (0.25..0.85).contains(&lit))
    );
    for seat in &ids[1..] {
        let hit = effects.hit(*seat).unwrap();
        assert!((hit.age - 0.75).abs() < f32::EPSILON);
        assert!(hit.arrival(hit.origin).abs() < f32::EPSILON);
        assert!((hit.arrival(hit.size) - 1. / SPEED).abs() < 0.0001);
    }
    effects.advance(0.75, false, true);
    assert_eq!(effects.reveal(), Some(1.));
    assert!(!effects.waiting());
    assert!((effects.hit(ids[1]).unwrap().age - DURATION).abs() < f32::EPSILON);
}

#[test]
fn no_retroactive_hits_on_join_or_after_moving_a_camera() {
    let mut effects = Bursts::default();
    effects.observe(PlayerId::new(1), true, || Some(wave()));
    effects.observe(PlayerId::new(0), false, || Some(wave()));
    effects.observe(PlayerId::new(0), true, || None);
    effects.observe(PlayerId::new(0), true, || Some(wave()));
    effects.observe(PlayerId::new(254), true, || Some(wave()));
    assert!(effects.hits.is_empty());
    assert!(!effects.sound.pending(None));
    effects.advance(0.05, false, true);
    effects.advance(0.22, false, true);
    assert!(
        !effects.waiting(),
        "a draw with no wave must not wait for one"
    );
}

#[test]
fn reduce_motion_during_a_wave_finishes_both_cards_and_result_immediately() {
    let owner = PlayerId::new(1);
    let mut effects = Bursts::for_test(owner, 0.2);
    effects.advance(0., true, true);
    assert!((effects.hit(owner).unwrap().age - DURATION).abs() < f32::EPSILON);
    assert_eq!(effects.reveal(), Some(1.));
    effects.advance(0.016, false, true);
    assert_eq!(effects.reveal(), Some(1.));
}

#[test]
fn the_charge_holds_the_result_until_the_wave_crosses_the_board() {
    let player = PlayerId::new(0);
    let mut effects = Bursts::for_test(player, -CHARGE);
    effects.advance(0., false, true);
    effects.advance(CHARGE, false, true);
    assert!(effects.hit(player).unwrap().age.abs() < f32::EPSILON);
    assert_eq!(effects.reveal(), Some(0.));
    effects.advance(0.52, false, true);
    assert!(effects.waiting());
    effects.advance(0.25, false, true);
    assert!(!effects.waiting());
}

#[test]
fn elimination_shader_validates() {
    crate::cardmat::tests::check_wgsl(
        include_str!("../shaders/elimination.wesl"),
        "struct UiVertexOutput { @location(0) uv: vec2<f32>, @location(1) size: vec2<f32>, @builtin(position) position: vec4<f32> };",
    );
}
