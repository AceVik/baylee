//! What of the season is on the screen, and how it follows the clock.

use super::calendar::{Look, Season, TURN};
use crate::lobby::home::{Curve, Tween};

/// The most of a frame that counts for a dissolve. A window that was asleep
/// or covered reports hours at once, and they are no reason to cut.
const FRAME: f32 = 0.1;

/// Seconds the countdown takes to come and to go, and to grow.
const COUNT_IN: f32 = 1.2;
const COUNT_OUT: f32 = 1.6;
const GROW: f32 = 2.4;

/// How much of each look is there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    /// The shares, which add up to one, before they are eased.
    much: [f32; Look::ALL.len()],
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            much: [1.0, 0.0, 0.0],
        }
    }
}

fn eased(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

impl Shown {
    /// What somebody sees who opens the lobby now: the dissolve as far as the
    /// clock has it, or the day's look alone.
    #[must_use]
    pub fn at(season: &Season) -> Self {
        let mut much = [0.0; Look::ALL.len()];
        much[season.before.index()] = 1.0 - season.turned();
        much[season.look.index()] += season.turned();
        Self { much }
    }

    /// Lets this much time pass. A look whose pictures are not `ready` waits
    /// where it is, and what is there stays until they are.
    pub fn follow(&mut self, look: Look, seconds: f32, ready: bool) {
        let to = look.index();
        let missing = 1.0 - self.much[to];
        if missing <= 0.0 || !ready {
            return;
        }
        let step = (seconds.clamp(0.0, FRAME) / TURN).min(missing);
        let kept = 1.0 - step / missing;
        for (i, much) in self.much.iter_mut().enumerate() {
            if i != to {
                *much *= kept;
            }
        }
        self.much[to] = if step < missing {
            self.much[to] + step
        } else {
            1.0
        };
    }

    /// How much of this look is there, 0 to 1, slow at both ends. The shares
    /// add up to one.
    #[must_use]
    pub fn much(&self, look: Look) -> f32 {
        let all: f32 = self.much.iter().map(|m| eased(*m)).sum();
        eased(self.much[look.index()]) / all.max(f32::MIN_POSITIVE)
    }

    /// How much of the snow is there: it stays while one tree turns into the
    /// other.
    #[must_use]
    pub fn snow(&self) -> f32 {
        let snows = Look::ALL.into_iter().filter(|look| look.snows());
        snows.map(|look| self.much(look)).sum::<f32>().min(1.0)
    }

    /// Whether this look is there alone.
    #[must_use]
    pub fn settled(&self, look: Look) -> bool {
        self.much[look.index()] >= 1.0
    }

    /// Whether nothing of any holiday is there.
    #[must_use]
    pub fn plain(&self) -> bool {
        self.much[Look::Plain.index()] >= 1.0
    }
}

/// How much of the countdown is there, and how far it has grown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Counting {
    here: Tween,
    large: Tween,
}

impl Default for Counting {
    /// Nothing of it.
    fn default() -> Self {
        Self {
            here: Tween::at(0.0),
            large: Tween::at(0.0),
        }
    }
}

impl Counting {
    /// The countdown as somebody finds it who opens the lobby now.
    #[must_use]
    pub fn at(season: &Season) -> Self {
        Self {
            here: Tween::at(f32::from(u8::from(season.countdown().is_some()))),
            large: Tween::at(f32::from(u8::from(season.large()))),
        }
    }

    /// Follows the season. `year` is whether the new year stands in it
    /// ([`Show::year`]), large as the last minutes were. Without motion it is
    /// there or not, and large or not.
    ///
    /// [`Show::year`]: super::show::Show::year
    pub fn follow(&mut self, season: &Season, seconds: f32, still: bool, year: bool) {
        let took = |seconds: f32| if still { 0.0 } else { seconds };
        if season.countdown().is_some() || year {
            if (year || season.large()) && self.here.now() <= 0.0 {
                self.large = Tween::at(1.0);
            }
            self.here.send(1.0, took(COUNT_IN), Curve::Out);
            let large = f32::from(u8::from(season.large() || year));
            self.large.send(large, took(GROW), Curve::Out);
        } else {
            self.here.send(0.0, took(COUNT_OUT), Curve::Out);
        }
        let seconds = seconds.clamp(0.0, FRAME);
        self.here.pass(seconds);
        self.large.pass(seconds);
    }

    /// How much of it is there, 0 to 1.
    #[must_use]
    pub fn here(&self) -> f32 {
        self.here.now()
    }

    /// Whether it is large or on its way there.
    #[must_use]
    pub fn grows(&self) -> bool {
        self.large.goal() > 0.5
    }

    /// Whether it is on its way anywhere.
    #[must_use]
    pub fn moves(&self) -> bool {
        !self.here.done() || !self.large.done()
    }

    /// How far it has grown from its small form to its large one, 0 to 1.
    #[must_use]
    pub fn large(&self) -> f32 {
        self.large.now()
    }
}
