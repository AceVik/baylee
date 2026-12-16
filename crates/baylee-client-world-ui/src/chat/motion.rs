//! Paint only. Caret, glyphs and hit targets never move with the tint.
#[derive(Clone, Copy)]
pub(super) struct Step(f32);

impl Step {
    pub(super) fn new(dt: f32, reduced: bool) -> Self {
        Self(if reduced {
            1.
        } else {
            (dt / 0.14).clamp(0., 1.)
        })
    }

    /// Reverse from the current level if another gesture arrives mid-fade.
    /// Return no paint at rest, including frames with a stopped clock.
    pub(super) fn advance(self, level: &mut f32, on: bool) -> Option<f32> {
        let next = if on {
            (*level + self.0).min(1.)
        } else {
            (*level - self.0).max(0.)
        };
        if level.to_bits() == next.to_bits() {
            return None;
        }
        *level = next;
        Some(next * next * (3. - 2. * next))
    }
}

#[test]
fn brief_switches_reverse_and_reduced_motion_settles_without_a_tick() {
    let step = Step::new(0.035, false);
    let mut level = 0.;
    assert_eq!(step.advance(&mut level, false), None);
    let first = step.advance(&mut level, true).unwrap();
    assert!(first > 0. && first < 0.25);
    assert!(step.advance(&mut level, true).unwrap() > first);
    assert_eq!(step.advance(&mut level, false), Some(first));
    let cut = Step::new(0., true);
    assert_eq!(cut.advance(&mut level, true), Some(1.));
    assert_eq!(cut.advance(&mut level, true), None);
    assert_eq!(cut.advance(&mut level, false), Some(0.));
}
