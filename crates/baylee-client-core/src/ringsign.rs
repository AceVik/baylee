//! The moment the Ring tempts somebody (CR 701.54a), read off two views.
//!
//! The engine sends whole views and no events, so a temptation is a seat's
//! count that rose between two of them, as a life total's change is
//! ([`crate::lifeflash`], which says why the clock lives beside the view and
//! not in the plate it is drawn on). The count is the raw one, which goes on
//! past the fourth ability: a fifth temptation chooses a bearer too and is
//! shown like the first.
//!
//! The emblem rises out of the seat's mark, takes the light of its new stage
//! and sinks back ([`Sign::pose`]), while the plate's rim is lit; where the
//! player wants nothing to move the rim alone says it.
//!
//! How the emblem shines at each level is here too ([`stage`]), because the
//! plate, the sheet and the card's rim all say the level with it.

use baylee_core::ids::PlayerId;
use baylee_view::SeatView;

/// How long the emblem is away from its mark, in seconds.
pub const GROWTH: f32 = 0.9;
/// When the number under it changes and the emblem turns back.
pub const CHANGE: f32 = 0.55;
/// How long the rim stands where nothing may move, and how long the whole
/// sign takes until its light is gone, in seconds.
pub const TINTED: f32 = 1.2;
/// See [`TINTED`].
pub const LAST: f32 = 1.5;
/// How long the next seat's sign waits for the one before it, where one view
/// brought several.
pub const APART: f32 = 0.15;
/// How strong the plate's rim is lit.
pub const RIM: f32 = 0.9;
/// The sparks that drift out of the emblem.
pub const SPARKS: usize = 6;

/// One light behind the emblem.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Halo {
    /// Its width, of the ring's.
    pub size: f32,
    /// How strong it is, for a screen that blends in linear light.
    pub alpha: f32,
    /// Its colour, sRGB.
    pub colour: [f32; 3],
}

/// How the emblem looks at a level.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stage {
    /// What the ring's gold is multiplied by.
    pub tint: f32,
    /// How solid the ring is.
    pub alpha: f32,
    /// The lights behind it, the main one first.
    pub halos: [Option<Halo>; 3],
}

/// The emblem's look at `level`: brighter and hotter with every ability. The
/// one not reached, level zero, is a dull ring without a light.
#[must_use]
pub const fn stage(level: u8) -> Stage {
    const fn halo(size: f32, alpha: f32, colour: [f32; 3]) -> Halo {
        Halo {
            size,
            alpha,
            colour,
        }
    }
    const PALE: [f32; 3] = [1.0, 0.91, 0.67];
    let (tint, alpha, halos) = match level {
        0 => (0.45, 0.5, [None; 3]),
        1 => {
            let main = halo(1.80, 0.06, [1.0, 0.69, 0.31]);
            (0.80, 1.0, [Some(main), None, None])
        }
        2 => {
            let main = halo(1.90, 0.19, [1.0, 0.64, 0.24]);
            (0.92, 1.0, [Some(main), None, None])
        }
        3 => {
            let main = halo(2.05, 0.37, [1.0, 0.58, 0.17]);
            let inner = halo(1.72, 0.11, PALE);
            (1.0, 1.0, [Some(main), Some(inner), None])
        }
        _ => {
            let main = halo(2.20, 0.58, [1.0, 0.49, 0.12]);
            let inner = halo(1.72, 0.60, PALE);
            let wide = halo(3.2, 0.06, [1.0, 0.38, 0.08]);
            (1.0, 1.0, [Some(main), Some(inner), Some(wide)])
        }
    };
    Stage { tint, alpha, halos }
}

/// The emblem in the air over its mark.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose {
    /// How far it has risen and grown, 0 in the mark and 1 at the top.
    pub risen: f32,
    /// How much of the light is the new level's.
    pub new: f32,
    /// How far out the sparks and the thin circle are, 0 to 1; they are gone
    /// at the end of it.
    pub out: f32,
}

/// A seat the Ring has just tempted.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sign {
    /// Whose Ring.
    pub seat: PlayerId,
    /// The level before and the one now, equal from the fifth on.
    pub levels: [u8; 2],
    /// Seconds since it began; below zero while it waits its turn.
    age: f32,
}

impl Sign {
    /// Where the emblem is now. `None` before it begins and once it is back
    /// in its mark.
    #[must_use]
    pub fn pose(&self) -> Option<Pose> {
        /// Up, and until when it hangs there.
        const UP: f32 = 0.35;
        let smooth = |t: f32| t * t * 2.0f32.mul_add(-t, 3.0);
        (0.0..GROWTH).contains(&self.age).then(|| {
            let up = (self.age / UP).min(1.0);
            let down = ((self.age - CHANGE) / (GROWTH - CHANGE)).max(0.0);
            Pose {
                risen: (1.0 - (1.0 - up).powi(3)) * (1.0 - smooth(down)),
                new: ((self.age - UP) / (CHANGE - UP)).clamp(0.0, 1.0),
                out: (self.age / CHANGE).min(1.0),
            }
        })
    }

    /// How strong the plate's rim is lit now: at once and until the emblem is
    /// back, then fading. Where nothing may move it stands and goes.
    #[must_use]
    pub fn rim(&self, still: bool) -> f32 {
        if self.age < 0.0 {
            0.0
        } else if still {
            if self.age < TINTED { RIM } else { 0.0 }
        } else {
            let lit = 1.0 - (1.0 - (self.age / 0.12).min(1.0)).powi(2);
            let gone = ((self.age - GROWTH) / (LAST - GROWTH)).clamp(0.0, 1.0);
            RIM * lit * (1.0 - gone * gone)
        }
    }

    /// Whether the mark still says the level before.
    #[must_use]
    pub fn before(&self, still: bool) -> bool {
        !still && self.age < CHANGE
    }
}

/// The count last seen of every seat, and the signs standing.
#[derive(Clone, Default, Debug)]
pub struct Ledger {
    last: Vec<(PlayerId, u8)>,
    signs: Vec<Sign>,
}

impl Ledger {
    /// Takes a new view of the table. A seat seen for the first time is
    /// remembered and shows nothing: a game joined late, a reconnect and a
    /// jump in a replay are no temptation. Says whom the Ring tempted.
    pub fn read(&mut self, seats: &[SeatView]) -> Vec<PlayerId> {
        let mut tempted = Vec::new();
        let mut wait = 0.0;
        for seat in seats {
            let count = seat.ring_temptations;
            let Some((_, last)) = self.last.iter_mut().find(|(who, _)| *who == seat.player) else {
                self.last.push((seat.player, count));
                continue;
            };
            let before = std::mem::replace(last, count);
            if count > before {
                self.signs.retain(|sign| sign.seat != seat.player);
                self.signs.push(Sign {
                    seat: seat.player,
                    levels: [before, count].map(baylee_core::ring::level),
                    age: -wait,
                });
                wait += APART;
                tempted.push(seat.player);
            }
        }
        tempted
    }

    /// Moves every sign `dt` seconds on and drops the ones that are over.
    pub fn tick(&mut self, dt: f32) {
        for sign in &mut self.signs {
            sign.age += dt;
        }
        self.signs.retain(|sign| sign.age < LAST);
    }

    /// Whether nothing is shown.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.signs.is_empty()
    }

    /// `seat`'s sign, if one stands.
    #[must_use]
    pub fn of(&self, seat: PlayerId) -> Option<&Sign> {
        self.signs.iter().find(|sign| sign.seat == seat)
    }

    /// Every sign standing.
    pub fn signs(&self) -> impl Iterator<Item = &Sign> {
        self.signs.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::ViewBuilder;

    fn table(counts: [u8; 3]) -> Vec<SeatView> {
        let mut seats = ViewBuilder::new(3).build().seats;
        for (seat, count) in seats.iter_mut().zip(counts) {
            seat.ring_temptations = count;
        }
        seats
    }

    #[test]
    fn a_risen_count_shows_once_and_the_fifth_like_the_first() {
        let mut ledger = Ledger::default();
        assert!(ledger.read(&table([4, 0, 0])).is_empty());
        assert!(ledger.is_empty(), "the first view is no temptation");
        assert!(ledger.read(&table([4, 0, 0])).is_empty());
        assert!(ledger.is_empty());
        let me = PlayerId::new(0);
        assert_eq!(ledger.read(&table([5, 0, 0])), [me]);
        let sign = |ledger: &Ledger| *ledger.of(me).expect("shown");
        assert_eq!(sign(&ledger).levels, [4, 4]);
        assert_eq!(sign(&ledger).pose().expect("begun").risen, 0.0);
        ledger.tick(0.45);
        let top = sign(&ledger).pose().expect("in the air");
        assert!(top.risen > 0.999 && (0.4..0.6).contains(&top.new));
        assert!((sign(&ledger).rim(false) - RIM).abs() < 1e-4);
        assert!(sign(&ledger).before(false) && !sign(&ledger).before(true));
        ledger.tick(GROWTH - 0.45);
        assert_eq!(sign(&ledger).pose(), None, "back in its mark");
        assert!(!sign(&ledger).before(false));
        ledger.tick(0.35);
        let fading = sign(&ledger);
        assert!(fading.rim(false) > 0.0 && fading.rim(false) < RIM);
        assert_eq!(fading.rim(true), 0.0, "it stood its time");
        ledger.tick(LAST);
        assert!(ledger.is_empty());
    }

    /// Every level is brighter than the one before, and the light goes round
    /// the band: none is as small as the ring.
    #[test]
    fn every_stage_outshines_the_one_before() {
        let light = |level: u8| -> f32 {
            let halos = stage(level).halos;
            let strength = halos.iter().flatten().map(|h| h.alpha * h.size * h.size);
            strength.sum::<f32>() + stage(level).tint
        };
        for level in 1..=4 {
            assert!(light(level) > light(level - 1), "level {level}");
            assert!(stage(level).halos.iter().flatten().all(|h| h.size > 1.5));
        }
        assert_eq!(stage(0).halos, [None; 3]);
        assert_eq!(stage(9), stage(4));
    }

    #[test]
    fn several_seats_go_one_after_the_other() {
        let mut ledger = Ledger::default();
        ledger.read(&table([0; 3]));
        assert_eq!(ledger.read(&table([1, 0, 1])).len(), 2);
        let growing = |ledger: &Ledger, seat| {
            ledger
                .of(PlayerId::new(seat))
                .is_some_and(|sign| sign.pose().is_some())
        };
        assert!(growing(&ledger, 0) && !growing(&ledger, 2) && !growing(&ledger, 1));
        ledger.tick(APART + 0.01);
        assert!(growing(&ledger, 0) && growing(&ledger, 2));
    }
}
