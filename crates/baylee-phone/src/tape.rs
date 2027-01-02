//! Sound on its way between a device and the call.
//!
//! A device's own thread must never wait, so what passes between it and the
//! call is a ring without a lock: one side writes, the other reads.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

/// A ring of samples with one writer and one reader.
pub struct Tape {
    /// The samples' bits; as many as a power of two.
    cells: Box<[AtomicU32]>,
    /// How many were ever written and read.
    written: AtomicUsize,
    read: AtomicUsize,
}

impl Tape {
    /// Room for at least so many samples.
    #[must_use]
    pub fn new(samples: usize) -> Self {
        Self {
            cells: (0..samples.next_power_of_two())
                .map(|_| AtomicU32::new(0))
                .collect(),
            written: AtomicUsize::new(0),
            read: AtomicUsize::new(0),
        }
    }

    /// How many samples wait.
    #[must_use]
    pub fn len(&self) -> usize {
        let read = self.read.load(Ordering::Acquire);
        self.written.load(Ordering::Acquire).wrapping_sub(read)
    }

    /// Whether none waits.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The reader's side: how many samples it ever took.
    #[must_use]
    pub fn taken(&self) -> usize {
        self.read.load(Ordering::Relaxed)
    }

    /// The writer's side: adds these, leaves out what finds no room, and says
    /// how many it added.
    pub fn push(&self, sound: impl IntoIterator<Item = f32>) -> usize {
        let begin = self.written.load(Ordering::Relaxed);
        let mut at = begin;
        let end = self
            .read
            .load(Ordering::Acquire)
            .wrapping_add(self.cells.len());
        for sample in sound {
            if at == end {
                break;
            }
            self.cells[at & (self.cells.len() - 1)].store(sample.to_bits(), Ordering::Relaxed);
            at = at.wrapping_add(1);
        }
        self.written.store(at, Ordering::Release);
        at.wrapping_sub(begin)
    }

    /// The reader's side: gives the next samples to `take`, `most` of them at
    /// most, and says how many there were.
    pub fn pull(&self, most: usize, mut take: impl FnMut(f32)) -> usize {
        let at = self.read.load(Ordering::Relaxed);
        let there = self.written.load(Ordering::Acquire).wrapping_sub(at);
        let count = there.min(most);
        for step in 0..count {
            let cell = at.wrapping_add(step) & (self.cells.len() - 1);
            take(f32::from_bits(self.cells[cell].load(Ordering::Relaxed)));
        }
        self.read.store(at.wrapping_add(count), Ordering::Release);
        count
    }

    /// The reader's side: leaves out the next samples.
    pub fn skip(&self, most: usize) -> usize {
        self.pull(most, |_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read_once_and_in_order() {
        let tape = Tape::new(100);
        let mut got = Vec::new();
        let mut next = 0u16;
        for round in 0..50usize {
            let some = round * 7 % 40;
            tape.push((0..some).map(|at| f32::from(next + at as u16)));
            next += some as u16;
            tape.pull(23, |sample| got.push(sample));
        }
        while tape.pull(23, |sample| got.push(sample)) > 0 {}
        assert!(tape.is_empty());
        assert_eq!(got.len(), usize::from(next));
        assert!(got.iter().copied().eq((0..next).map(f32::from)));
    }

    #[test]
    fn a_full_tape_keeps_what_it_has() {
        let tape = Tape::new(8);
        tape.push((0..20u8).map(f32::from));
        assert_eq!(tape.len(), 8);
        let mut got = Vec::new();
        tape.pull(99, |sample| got.push(sample));
        assert_eq!(got, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
    }

    #[test]
    fn two_threads_lose_nothing() {
        let tape = Tape::new(256);
        let most = 200_000u32;
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let mut at = 0;
                while at < most {
                    let room = 256 - tape.len() as u32;
                    let some = room.min(most - at).min(61);
                    tape.push((at..at + some).map(f32::from_bits));
                    at += some;
                }
            });
            let mut at = 0;
            while at < most {
                tape.pull(97, |sample| {
                    assert_eq!(sample.to_bits(), at);
                    at += 1;
                });
            }
        });
    }
}
