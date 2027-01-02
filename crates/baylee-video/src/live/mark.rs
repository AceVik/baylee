//! What each picture of a call needs of earlier ones, and what the other side
//! is known to have.
//!
//! A picture is told apart from an earlier one, so one that is lost breaks
//! all that follow. To begin anew costs several times as much as any other
//! picture, just when the line is worst. So the sender keeps two earlier ones,
//! hears from the other side which ones arrived, and when something is lost
//! makes the next picture from one of those.
//!
//! For that each picture says which one it is and which one it needs, in four
//! bytes of its own. Nobody on the way looks at them, and a decoder never
//! sees them.
#![forbid(unsafe_code)]

use super::{From, How, Made};
use crate::Codec;

/// Pictures until the next one is kept, if nothing was lost.
const KEEP_EVERY: u32 = 15;
/// After so many pictures without a word one that is kept is given up for a
/// later one.
const KEEP_MOST: u32 = 45;
/// Of so many pictures it is known what each was made from.
const TOLD: u32 = 255;
/// So often something is mended from a picture that is said to be there. Then
/// it is not, whatever was said.
const TRIES: u8 = 2;
/// How far back a picture can say that it needs one.
const FAR: u32 = (1 << 13) - 1;
/// Numbers start anew after so many.
const NUMBERS: u32 = 1 << 14;

/// What a picture says about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    /// Which one it is, up to 2^14.
    pub number: u16,
    /// How many pictures back the one is that it needs, or 0 if none.
    pub back: u16,
    /// No later one needs it.
    pub loose: bool,
}

/// What `AV1` calls metadata, of a kind left to everybody.
const ASIDE: [u8; 3] = [5 << 3 | 2, 5, 31];
const LEN: usize = 4;

impl Mark {
    /// Puts it behind a coded picture.
    pub fn write(self, codec: Codec, coded: &mut Vec<u8>) {
        if codec == Codec::Av1 {
            coded.extend(ASIDE);
        }
        let back = self.back << 1 | u16::from(self.loose);
        // No byte looks like the beginning of something else.
        coded.extend(
            [self.number, back]
                .map(|n| [(n >> 7) as u8 | 128, n as u8 | 128])
                .as_flattened(),
        );
    }

    /// Takes it off again. None if there is none.
    pub fn read(codec: Codec, coded: &mut &[u8]) -> Option<Self> {
        let (rest, mark) = coded.split_last_chunk::<LEN>()?;
        let rest = match codec {
            Codec::Av1 => rest.strip_suffix(&ASIDE)?,
            _ => rest,
        };
        if rest.is_empty() || mark.iter().any(|byte| byte & 128 == 0) {
            return None;
        }
        *coded = rest;
        let [a, b, c, d] = mark.map(|byte| u16::from(byte & 127));
        Some(Self {
            number: a << 7 | b,
            back: (c << 7 | d) >> 1,
            loose: d & 1 != 0,
        })
    }
}

/// So many pictures lie between two that stand for themselves, unless the
/// encoder begins anew: each of them weighs several others.
const APART: u32 = 8;

/// One that the encoder keeps.
#[derive(Clone, Copy)]
struct Kept {
    number: u32,
    /// The other side has it.
    arrived: bool,
}

/// What the sender knows of the pictures it sent.
pub struct Sent {
    next: u32,
    /// The last one that others are made from.
    last: Option<u32>,
    /// Which one each of the last ones was made from, if any.
    from: [Option<u32>; TOLD as usize],
    kept: Vec<Option<Kept>>,
    /// The next one is for somebody who lost something.
    mend: bool,
    /// How often it was mended from one it should have, and since which
    /// picture, without a word that one of those arrived.
    tried: (u8, u32),
    /// The last one that stood for itself.
    whole: u32,
    /// Every second one is loose.
    loose: bool,
}

impl Sent {
    /// Nothing was sent. The encoder can keep so many.
    #[must_use]
    pub fn new(keeps: u8) -> Self {
        Self::from(0, keeps)
    }

    /// Goes on where another one of the same call ended: its pictures have
    /// this number and those after it.
    #[must_use]
    pub fn from(first: u32, keeps: u8) -> Self {
        Self {
            next: first,
            last: None,
            from: [None; TOLD as usize],
            kept: vec![None; keeps.into()],
            mend: false,
            tried: (0, 0),
            whole: first,
            loose: false,
        }
    }

    /// The number of the next picture.
    #[must_use]
    pub fn number(&self) -> u32 {
        self.next
    }

    /// Whether every second picture is one that no other needs.
    pub fn loose(&mut self, loose: bool) {
        self.loose = loose;
    }

    /// Another encoder goes on, for instance with another size. It has none
    /// of the pictures, and can keep so many.
    pub fn anew(&mut self, keeps: u8) {
        self.last = None;
        self.kept = vec![None; keeps.into()];
    }

    /// The other side needs one that it can begin with.
    pub fn mend(&mut self) {
        self.mend = true;
    }

    /// The other side says which one it read last, as [`Had::last`] does.
    pub fn arrived(&mut self, said: u16) {
        if said == 0 {
            // It began anew and has nothing.
            for kept in self.kept.iter_mut().flatten() {
                kept.arrived = false;
            }
            return;
        }
        let said = u32::from(said) - 1;
        // The newest one with this name.
        let back = (self.next + NUMBERS - 1 - said % NUMBERS) % NUMBERS + 1;
        let Some(mut number) = self.next.checked_sub(back) else {
            return;
        };
        if number >= self.tried.1 {
            self.tried.0 = 0;
        }
        // It has that one, the one that was made from, and so on, as far back
        // as that is known.
        loop {
            for kept in self.kept.iter_mut().flatten() {
                kept.arrived |= kept.number == number;
            }
            if self.next - number > TOLD {
                return;
            }
            match self.from[(number % TOLD) as usize] {
                Some(from) if from < number => number = from,
                _ => return,
            }
        }
    }

    /// How the next picture should be made.
    #[must_use]
    pub fn next(&self) -> How {
        let number = self.next;
        // The newest one that arrived, if it is not too far back.
        let fails = self.mend && self.tried.0 >= TRIES;
        let known = |kept: &Kept| kept.arrived && !fails && number - kept.number <= FAR;
        let known = (0..)
            .zip(&self.kept)
            .filter_map(|(place, kept)| kept.filter(known).map(|kept| (place, kept.number)))
            .max_by_key(|(_, number)| *number)
            .map(|(place, _)| place);
        let from = match (self.last, known) {
            (Some(_), _) if !self.mend => From::Last,
            (Some(_), Some(place)) => From::Kept(place),
            // Whoever asks all the time would fill the line with them.
            (Some(_), None) if number - self.whole < APART => From::Last,
            _ => From::Nothing,
        };
        let loose = self.loose && from == From::Last && number % 2 == 1;
        let keep = (!loose).then(|| self.keep(number, from)).flatten();
        How {
            from,
            keep,
            loose,
            known,
        }
    }

    /// It was made, and this is what it says. One that the encoder left out is
    /// not told of here.
    pub fn made(&mut self, how: How, made: Made) -> Mark {
        let number = self.next;
        self.next += 1;
        let needs = match how.from {
            _ if made.key => None,
            From::Nothing => None,
            From::Last => self.last,
            From::Kept(place) => self.kept[usize::from(place)].map(|kept| kept.number),
        };
        if needs.is_none() {
            self.kept.fill(None);
            self.whole = number;
            self.tried = (0, 0);
        } else if matches!(how.from, From::Kept(_)) {
            let (tries, since) = self.tried;
            let since = if tries == 0 { number } else { since };
            self.tried = (tries.saturating_add(1), since);
        }
        self.mend &= how.from == From::Last && needs.is_some();
        let place = made
            .kept
            .and_then(|place| self.kept.get_mut(usize::from(place)));
        if let Some(place) = place {
            *place = Some(Kept {
                number,
                arrived: false,
            });
        }
        self.from[(number % TOLD) as usize] = needs;
        if !made.loose {
            self.last = Some(number);
        }
        Mark {
            number: (number % NUMBERS) as u16,
            back: needs.map_or(0, |needs| (number - needs) as u16),
            loose: made.loose,
        }
    }

    /// Where this one is kept, if it is: never where the newest one lies that
    /// arrived.
    fn keep(&self, number: u32, from: From) -> Option<u8> {
        if from == From::Nothing {
            return (!self.kept.is_empty()).then_some(0);
        }
        let newest = self.kept.iter().flatten().map(|kept| kept.number).max();
        let arrived = self.kept.iter().flatten().filter(|kept| kept.arrived);
        let best = arrived.map(|kept| kept.number).max();
        let waits = newest != best;
        let every = if waits { KEEP_MOST } else { KEEP_EVERY };
        // One that mends stands for those that were lost, kept ones included.
        let due = from != From::Last || newest.is_none_or(|newest| number - newest >= every);
        if !due {
            return None;
        }
        (0..)
            .zip(&self.kept)
            .filter(|(_, kept)| kept.is_none_or(|kept| Some(kept.number) != best))
            .min_by_key(|(_, kept)| kept.map_or((0, 0), |kept| (1, kept.number)))
            .map(|(place, _)| place)
    }
}

/// What the other side does with a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Everything it needs is there.
    Good,
    /// Something it needs is missing: it would be shown broken.
    Broken,
    /// It came too late.
    Late,
}

/// What the one who receives them has of the pictures.
pub struct Had {
    /// The decoder can go on from one before the last.
    mends: bool,
    /// The last one that came.
    last: Option<u32>,
    /// The last one that was read and is not loose.
    solid: Option<u32>,
    /// Those that were read and can be needed, in order.
    read: std::collections::VecDeque<u32>,
}

impl Had {
    /// For a decoder that can go on from one before the last, or one that
    /// cannot and has to begin anew.
    #[must_use]
    pub fn new(mends: bool) -> Self {
        Self {
            mends,
            last: None,
            solid: None,
            read: std::collections::VecDeque::new(),
        }
    }

    /// A picture came. Whoever reads it without a fault says so with
    /// [`Self::read`]; until then the next one is not judged.
    pub fn judge(&mut self, mark: Mark) -> (Verdict, u32) {
        let number = u32::from(mark.number);
        let Some(last) = self.last else {
            self.last = Some(number + NUMBERS);
            let verdict = if mark.back == 0 {
                Verdict::Good
            } else {
                Verdict::Broken
            };
            return (verdict, number + NUMBERS);
        };
        // The one with this name that is nearest to the last one.
        let ahead = (number + NUMBERS - last % NUMBERS) % NUMBERS;
        if ahead == 0 || ahead > NUMBERS / 2 {
            return (Verdict::Late, last);
        }
        let number = last + ahead;
        self.last = Some(number);
        let needs = number.checked_sub(mark.back.into());
        let has = |needs: u32| self.read.contains(&needs);
        let next = self.mends || needs == self.solid;
        let good = mark.back == 0 || next && needs.is_some_and(has);
        let verdict = if good { Verdict::Good } else { Verdict::Broken };
        (verdict, number)
    }

    /// The one that [`Self::judge`] gave this number was read.
    pub fn read(&mut self, number: u32, mark: Mark) {
        if mark.back == 0 {
            self.read.clear();
        }
        // The sender keeps the one it needs again far longer than the last.
        if self.read.len() > FAR as usize {
            self.read.pop_front();
        }
        self.read.push_back(number);
        if !mark.loose {
            self.solid = Some(number);
        }
    }

    /// Nothing is left of what was read.
    pub fn forget(&mut self) {
        self.read.clear();
    }

    /// The last one that was read, for the sender; 0 for none, and for one
    /// that cannot be used again.
    #[must_use]
    pub fn last(&self) -> u16 {
        if !self.mends {
            return 0;
        }
        // Numbers count from 2^14 here, which the sender does not know.
        let last = self.read.back().map(|last| last % NUMBERS + 1);
        last.map_or(0, |last| last as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACES: usize = 3;

    /// What a machine has in its memory, by the numbers of the pictures.
    #[derive(Default)]
    struct Memory {
        last: Option<u32>,
        kept: [Option<u32>; PLACES],
    }

    impl Memory {
        fn needs(&self, how: How) -> Option<u32> {
            match how.from {
                From::Nothing => None,
                From::Last => self.last,
                From::Kept(place) => self.kept[usize::from(place)],
            }
        }

        fn add(&mut self, number: u32, made: Made) {
            if made.key {
                self.kept = [None; PLACES];
            }
            if let Some(place) = made.kept {
                self.kept[usize::from(place)] = Some(number);
            }
            if !made.loose {
                self.last = Some(number);
            }
        }
    }

    /// The same numbers every time.
    struct Dice(u32);

    impl Dice {
        fn roll(&mut self, most: u32) -> u32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (self.0 >> 16) % most
        }
    }

    /// Who says which pictures are kept.
    #[derive(Clone, Copy, PartialEq)]
    enum Keeper {
        Sender,
        /// The encoder, which also leaves one out now and then.
        Encoder,
    }

    impl Keeper {
        fn make(self, number: u32, how: How) -> Option<Made> {
            let key = how.from == From::Nothing;
            let loose = how.loose;
            if self == Self::Sender {
                let kept = how.keep;
                return Some(Made { key, kept, loose });
            }
            let place = (number / 10 % PLACES as u32) as u8;
            let keeps = number % 10 == 0 && !loose && how.known != Some(place);
            let kept = keeps.then_some(place);
            (number % 37 != 36).then_some(Made { key, kept, loose })
        }
    }

    struct Outcome {
        shown: u32,
        broken: u32,
        whole: u32,
        mended: u32,
    }

    /// `pictures` go over a line that loses `loss` in a thousand of them and
    /// takes `trip` pictures there and back.
    fn run(pictures: u32, loss: u32, trip: u32, loose: bool, keeper: Keeper) -> Outcome {
        let mut dice = Dice(loss + trip);
        let (mut sent, mut had) = (Sent::new(PLACES as u8), Had::new(true));
        sent.loose(loose);
        let (mut coder, mut reader) = (Memory::default(), Memory::default());
        let mut words = std::collections::VecDeque::new();
        let (mut asked, mut out) = (
            0,
            Outcome {
                shown: 0,
                broken: 0,
                whole: 0,
                mended: 0,
            },
        );
        for number in 0..pictures {
            while words.front().is_some_and(|(at, _, _)| *at <= number) {
                let (_, said, mend) = words.pop_front().unwrap();
                sent.arrived(said);
                if mend {
                    sent.mend();
                }
            }
            let how = sent.next();
            let Some(made) = keeper.make(number, how) else {
                continue;
            };
            let needs = if made.key { None } else { coder.needs(how) };
            let mark = sent.made(how, made);
            assert_eq!(needs.is_none(), mark.back == 0);
            coder.add(number, made);
            out.whole += u32::from(made.key);
            out.mended += u32::from(matches!(how.from, From::Kept(_)));
            let mut mend = false;
            if dice.roll(1000) >= loss {
                let (verdict, name) = had.judge(mark);
                match verdict {
                    Verdict::Good => {
                        // It is what the encoder made it from, not only
                        // something with that name.
                        let has = if made.key { None } else { reader.needs(how) };
                        assert_eq!(has, needs, "{number}");
                        reader.add(number, made);
                        had.read(name, mark);
                        out.shown += 1;
                    }
                    Verdict::Broken => {
                        out.broken += 1;
                        mend = number >= asked;
                    }
                    Verdict::Late => panic!("{number}"),
                }
            }
            if mend {
                asked = number + trip + 1;
            }
            words.push_back((number + trip, had.last(), mend));
        }
        out
    }

    /// The next one, made as it should be.
    fn make(sent: &mut Sent) -> Mark {
        let how = sent.next();
        sent.made(how, Keeper::Sender.make(0, how).unwrap())
    }

    #[test]
    fn a_line_without_loss_begins_once() {
        // More than there are numbers.
        let out = run(20_000, 0, 5, false, Keeper::Sender);
        assert_eq!((out.shown, out.whole, out.mended), (20_000, 1, 0));
    }

    #[test]
    fn what_is_lost_is_mended_from_what_arrived() {
        for trip in [1, 4, 12] {
            for (loose, keeper) in [
                (false, Keeper::Sender),
                (true, Keeper::Sender),
                (false, Keeper::Encoder),
                (true, Keeper::Encoder),
            ] {
                let out = run(6_000, 20, trip, loose, keeper);
                assert!(out.mended > 40, "{} {trip}", out.mended);
                // Only where nothing was known to have arrived yet.
                assert!(out.whole < out.mended / 10, "{} {trip}", out.whole);
                let most = 6_000 / 50 * (trip + 2);
                assert!(out.broken < most, "{} {trip} {loose}", out.broken);
            }
        }
    }

    #[test]
    fn nobody_gets_one_whole_picture_after_another() {
        let mut sent = Sent::new(0);
        let whole: Vec<u32> = (0..40)
            .filter(|_| {
                sent.mend();
                make(&mut sent).back == 0
            })
            .collect();
        assert_eq!(whole, [0, 8, 16, 24, 32]);
        // What was asked for too soon is not forgotten.
        let mut sent = Sent::new(0);
        make(&mut sent);
        sent.mend();
        let whole = (1..20).filter(|_| make(&mut sent).back == 0);
        assert_eq!(whole.collect::<Vec<u32>>(), [8]);
    }

    #[test]
    fn a_decoder_that_cannot_go_back_begins_anew() {
        let (mut sent, mut had) = (Sent::new(2), Had::new(false));
        sent.loose(true);
        for number in 0..40 {
            let mark = make(&mut sent);
            // A loose one is missed by nobody here either.
            if number % 6 == 3 {
                continue;
            }
            let (verdict, name) = had.judge(mark);
            assert_eq!(verdict, Verdict::Good, "{number}");
            had.read(name, mark);
            sent.arrived(had.last());
        }
        // One is lost that others need.
        make(&mut sent);
        let mark = make(&mut sent);
        assert_eq!(had.judge(mark).0, Verdict::Broken);
        sent.mend();
        let mark = make(&mut sent);
        assert_eq!((mark.back, had.judge(mark).0), (0, Verdict::Good));
    }

    #[test]
    fn a_bad_line_comes_back_every_time() {
        for loss in [100, 300, 600] {
            let out = run(5_000, loss, 4, false, Keeper::Sender);
            assert!(out.shown > 1000 - loss, "{loss}: {}", out.shown);
        }
    }

    #[test]
    fn a_loose_one_is_missed_by_nobody() {
        let (mut sent, mut had) = (Sent::new(2), Had::new(true));
        sent.loose(true);
        for number in 0..20 {
            let how = sent.next();
            let mark = make(&mut sent);
            assert_eq!(how.loose, number % 2 == 1);
            if !how.loose {
                let (verdict, name) = had.judge(mark);
                assert_eq!(verdict, Verdict::Good);
                had.read(name, mark);
            }
        }
    }

    #[test]
    fn whoever_begins_anew_gets_one_to_begin_with() {
        let (mut sent, mut had) = (Sent::new(2), Had::new(true));
        for _ in 0..40 {
            let mark = make(&mut sent);
            let (_, name) = had.judge(mark);
            had.read(name, mark);
            sent.arrived(had.last());
        }
        sent.mend();
        assert!(matches!(sent.next().from, From::Kept(_)));
        make(&mut sent);
        had.forget();
        sent.arrived(had.last());
        sent.mend();
        assert_eq!(sent.next().from, From::Nothing);
        let mark = make(&mut sent);
        assert_eq!(mark.back, 0);
        assert_eq!(had.judge(mark).0, Verdict::Good);
        // And another encoder begins with one as well.
        assert_eq!(sent.next().from, From::Last);
        sent.anew(2);
        assert_eq!(sent.next().from, From::Nothing);
    }

    /// Whatever the line swallows, and for however long: one that is made from
    /// what the other side is thought to have can be read there soon after.
    #[test]
    fn a_long_silence_never_lasts() {
        for lost in (1..1200).chain([16_200, 16_383, 16_384, 16_385, 16_500]) {
            let (mut sent, mut had) = (Sent::new(2), Had::new(true));
            let arrives = |sent: &mut Sent, had: &mut Had| {
                let mark = make(sent);
                let (verdict, name) = had.judge(mark);
                if verdict == Verdict::Good {
                    had.read(name, mark);
                }
                verdict
            };
            for _ in 0..40 {
                assert_eq!(arrives(&mut sent, &mut had), Verdict::Good);
                sent.arrived(had.last());
            }
            // The other side goes on to say what it had.
            for _ in 0..lost {
                make(&mut sent);
                sent.arrived(had.last());
            }
            let dark = (0..40).take_while(|_| {
                let dark = arrives(&mut sent, &mut had) != Verdict::Good;
                sent.arrived(had.last());
                if dark {
                    sent.mend();
                }
                dark
            });
            let dark = dark.count();
            // Half of all names count as older ones than the last.
            assert!(dark <= 4 || lost > 8192 - 40, "{lost}: {dark}");
        }
    }

    /// Nor does it when what the other side says is wrong.
    #[test]
    fn a_mend_that_helps_nobody_is_not_tried_for_ever() {
        let mut sent = Sent::new(2);
        for _ in 0..40 {
            let mark = make(&mut sent);
            sent.arrived(mark.number + 1);
        }
        let says = |sent: &Sent| sent.number() as u16;
        let said = says(&sent);
        let mut mends = Vec::new();
        for _ in 0..4 {
            sent.mend();
            sent.arrived(said);
            mends.push(sent.next().from);
            make(&mut sent);
        }
        assert!(
            matches!(mends[..2], [From::Kept(_), From::Kept(_)]),
            "{mends:?}"
        );
        assert_eq!(mends[2], From::Nothing, "{mends:?}");
        // One that did help counts for nothing later.
        for _ in 0..20 {
            make(&mut sent);
            sent.arrived(says(&sent));
        }
        for _ in 0..6 {
            sent.mend();
            assert!(matches!(sent.next().from, From::Kept(_)));
            make(&mut sent);
            sent.arrived(says(&sent));
        }
    }

    #[test]
    fn a_mark_comes_off_as_it_went_on() {
        for codec in [Codec::Av1, Codec::H265, Codec::H264] {
            for (number, back) in [(0, 0), (16_383, 8191), (129, 127), (5000, 1)] {
                for loose in [false, true] {
                    let mark = Mark {
                        number,
                        back,
                        loose,
                    };
                    let mut coded = vec![0, 0, 0, 1, 64];
                    mark.write(codec, &mut coded);
                    assert!(coded.len() <= 12 && coded[5..].iter().all(|b| *b != 0));
                    let mut rest = coded.as_slice();
                    assert_eq!(Mark::read(codec, &mut rest), Some(mark));
                    assert_eq!(rest, [0, 0, 0, 1, 64]);
                }
            }
            for wrong in [&[][..], &[200; 4], &[1, 2, 3, 4, 5, 6, 7, 8, 9]] {
                assert_eq!(Mark::read(codec, &mut &*wrong), None);
            }
        }
    }
}
