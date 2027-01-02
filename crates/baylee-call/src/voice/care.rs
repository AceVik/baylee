//! How a voice goes out, by what the line carries and loses.
//!
//! Measured with real voices over simulated lines (PESQ, 4.64 at most): with
//! every tenth packet lost a voice of 32 kbit/s keeps 2.7 without any help,
//! 3.7 when each packet roughly says the one before it again, and 4.3 when
//! each takes the two before it along whole. Where losses come in bursts a
//! third one halves what is still heard of them. That makes four voices of
//! one, which next to a picture is nothing and on a narrow line too much.
//! Sketches of the last second save most of what the copies leave, where
//! several packets in a row go missing and where the copies come too late, and
//! cost the voice a little of its sound. So they go along once the words break
//! off on the other side in spite of the copies.
//!
//! Where there is room the copies always go along, also while nothing is lost.
//! Waiting for the first loss means to hear it, and a good wireless line loses
//! a packet every few seconds and then none for half a minute.

use super::Plan;

/// What the headers of fifty packets a second take, in bits.
const HEADERS: u64 = 25_000;
/// How often the voice is said where the copies go along.
const TOLD: u64 = 4;
/// A line that carries this much has the copies in any case: a little more
/// than they take. What a line could carry beyond what is sent nobody knows.
const AMPLE: u64 = 190_000;
/// And this much more when a picture goes along, which needs it first.
const PICTURE: u64 = 500_000;
/// From here on a narrower line counts as one that loses something.
const SOME: f32 = 0.01;
/// The share of a past loss that still counts a second later.
const KEEP: f32 = 0.93;

impl Plan {
    /// What a voice takes this way in bits a second, headers and all.
    #[must_use]
    pub const fn takes(&self) -> u64 {
        let told = if self.copies { TOLD } else { 1 };
        self.bits as u64 * told + HEADERS
    }
}

/// How long the sketches go along after the words broke off, in seconds. While
/// they do nothing breaks off any more, so only trying tells when they can go.
const SKETCHED: u16 = 240;

/// What the line lost in the last second.
#[derive(Clone, Copy, Debug, Default)]
pub struct Losses {
    /// The share of the packets that went missing.
    pub share: f32,
    /// How many of them in a row, on average.
    pub run: f32,
    /// The other side hears the words break off again and again.
    pub breaks: bool,
}

/// Chooses the [`Plan`], once a second.
#[derive(Clone, Copy, Debug, Default)]
pub struct Care {
    loss: f32,
    run: f32,
    losing: bool,
    bursts: bool,
    /// For so many seconds the sketches still go along.
    sketched: u16,
}

impl Care {
    /// `room` is what the voice may take in bits a second, headers and all,
    /// `film` whether pictures go along.
    pub fn look(&mut self, room: u64, film: bool, losses: Losses) -> Plan {
        let Losses { share, run, breaks } = losses;
        let loss = if share.is_finite() {
            share.clamp(0., 1.)
        } else {
            0.
        };
        let run = if run.is_finite() {
            run.clamp(0., 50.)
        } else {
            0.
        };
        // A bad second counts at once, and a good one little by little.
        self.loss = loss.max(self.loss * KEEP);
        self.run = run.max(self.run * KEEP);
        self.losing = self.loss >= if self.losing { SOME / 2. } else { SOME };
        self.bursts = self.run >= if self.bursts { 1.5 } else { 3. };
        if self.losing && (breaks || self.bursts && self.loss >= 0.08) {
            self.sketched = SKETCHED;
        }
        self.sketched = self.sketched.saturating_sub(1);
        let ample = room >= AMPLE + if film { PICTURE } else { 0 };
        let room = room.saturating_sub(HEADERS);
        let bits = |room: u64, least: u32, most: u32| {
            u32::try_from(room).unwrap_or(most).clamp(least, most)
        };
        let plain = Plan {
            bits: bits(room, 12_000, 40_000),
            loss: 0.,
            near: false,
            copies: false,
            sketch: 0,
        };
        if !self.losing {
            return Plan {
                copies: ample,
                ..plain
            };
        }
        // Below a tenth the encoder does not bother to say anything again.
        let loss = self.loss.max(0.1);
        if room < TOLD * 20_000 {
            return Plan {
                bits: bits(room, 16_000, 32_000),
                loss,
                near: true,
                ..plain
            };
        }
        Plan {
            bits: bits(room / TOLD, 20_000, 40_000),
            loss,
            copies: true,
            sketch: if self.sketched > 0 { 20 } else { 0 },
            ..plain
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: u64 = 1_000_000;
    const FAIR: u64 = 170_000;

    fn lost(share: f32, run: f32) -> Losses {
        Losses {
            share,
            run,
            breaks: false,
        }
    }

    #[test]
    fn a_good_line_carries_the_voice_well_and_twice_over_where_there_is_room() {
        for (room, film, copies) in [
            (FAIR, false, false),
            (AMPLE, false, true),
            (AMPLE, true, false),
            (WIDE, true, true),
        ] {
            let plan = Care::default().look(room, film, lost(0., 0.));
            assert_eq!(
                (plan.bits, plan.near, plan.copies, plan.sketch),
                (40_000, false, copies, 0)
            );
            // The encoder is not told of losses that there are none of.
            assert!(plan.loss < f32::EPSILON);
        }
    }

    #[test]
    fn a_line_that_loses_gets_copies_at_once_and_keeps_them_a_while() {
        let mut care = Care::default();
        care.look(FAIR, false, lost(0., 0.));
        assert!(care.look(FAIR, false, lost(0.05, 1.)).copies);
        let calm = (0..10_000)
            .take_while(|_| care.look(FAIR, false, lost(0., 0.)).copies)
            .count();
        assert!((15..60).contains(&calm), "{calm}");
    }

    #[test]
    fn a_narrow_line_is_never_given_more_than_it_carries() {
        for room in (0..300_000).step_by(1_000) {
            for loss in [0., 0.02, 0.1, 0.4] {
                let plan = Care::default().look(room, false, lost(loss, 5.));
                let least = if loss > 0. { 41_000 } else { 37_000 };
                assert!(plan.takes() <= room.max(least), "{room} {loss} {plan:?}");
            }
        }
    }

    #[test]
    fn only_what_the_copies_leave_is_sketched() {
        let sketch = |share, run| Care::default().look(WIDE, false, lost(share, run)).sketch;
        assert_eq!([sketch(0.2, 1.2), sketch(0.02, 6.)], [0, 0]);
        // Whole words go missing.
        assert_eq!(sketch(0.2, 6.), 20);
        let broken = |share| Losses {
            share,
            run: 1.,
            breaks: true,
        };
        // Nothing was lost, so a sketch would help nobody.
        let mut care = Care::default();
        assert_eq!(care.look(WIDE, false, broken(0.)).sketch, 0);
        assert_eq!(care.look(WIDE, false, broken(0.03)).sketch, 20);
        // And then for some minutes, as long as the line still loses some.
        let more = (0..1_000).take_while(|_| care.look(WIDE, false, lost(0.03, 1.)).sketch > 0);
        assert_eq!(more.count(), usize::from(SKETCHED) - 2);
    }

    #[test]
    fn nonsense_from_the_other_side_is_nothing() {
        let plan = Care::default().look(FAIR, false, lost(f32::NAN, f32::INFINITY));
        assert!(!plan.copies && plan.sketch == 0);
    }
}
