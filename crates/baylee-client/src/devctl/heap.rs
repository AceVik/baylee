//! `/allocs {"live":true}`: what this program's heap holds now, by the size of
//! its pieces, and who asked for the large ones.
//!
//! What a graphics driver or the system takes for itself is not in here, so
//! the sum is less than what the system says of the process.

use std::backtrace::Backtrace;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// From this size on a piece's call stack is kept for as long as it lives. A
/// stack costs time, so only large pieces have one until [`from`] is asked.
static LARGE: AtomicUsize = AtomicUsize::new(256 * 1024);

/// The bytes held in pieces of up to 2^n.
static HELD: [AtomicU64; 48] = [const { AtomicU64::new(0) }; 48];

/// The large pieces, by where they lie.
static BOOK: Mutex<BTreeMap<usize, (usize, Backtrace)>> = Mutex::new(BTreeMap::new());

/// Keeps the stacks of what is asked for from now on, from `bytes` up.
pub(super) fn from(bytes: usize) {
    LARGE.store(bytes.max(1024), Ordering::Relaxed);
}

fn class(bytes: usize) -> usize {
    (bytes.max(1).next_power_of_two().trailing_zeros() as usize).min(HELD.len() - 1)
}

/// A piece was handed out.
pub(super) fn came(at: *mut u8, bytes: usize) {
    if at.is_null() {
        return;
    }
    HELD[class(bytes)].fetch_add(bytes as u64, Ordering::Relaxed);
    if bytes >= LARGE.load(Ordering::Relaxed) {
        super::perf::beside_the_count(|| {
            let stack = Backtrace::force_capture();
            if let Ok(mut book) = BOOK.lock() {
                book.insert(at.addr(), (bytes, stack));
            }
        });
    }
}

/// A piece is given back.
pub(super) fn went(at: *mut u8, bytes: usize) {
    HELD[class(bytes)].fetch_sub(bytes as u64, Ordering::Relaxed);
    if bytes >= LARGE.load(Ordering::Relaxed) {
        super::perf::beside_the_count(|| {
            let stack = BOOK
                .lock()
                .ok()
                .and_then(|mut book| book.remove(&at.addr()));
            drop(stack);
        });
    }
}

/// The answer, as plain text.
pub(super) fn answer() -> String {
    let mut out = String::new();
    let sizes: Vec<u64> = (HELD.iter())
        .map(|held| held.load(Ordering::Relaxed))
        .collect();
    let _ = writeln!(out, "held {} kB", sizes.iter().sum::<u64>() / 1024);
    for (n, held) in sizes.iter().enumerate().filter(|(_, held)| **held > 0) {
        let _ = writeln!(
            out,
            "{:>9} kB in pieces of up to {} B",
            held / 1024,
            1_u64 << n
        );
    }
    let mut sites = BTreeMap::<(String, String), (usize, usize)>::new();
    super::perf::beside_the_count(|| {
        let Ok(book) = BOOK.lock() else { return };
        for (bytes, stack) in book.values() {
            let site = sites.entry(super::perf::sites_of(&format!("{stack:#}")));
            let sum = site.or_default();
            sum.0 += bytes;
            sum.1 += 1;
        }
    });
    let mut ranked: Vec<_> = sites.into_iter().collect();
    ranked.sort_by_key(|(_, (bytes, _))| std::cmp::Reverse(*bytes));
    for ((ours, first), (bytes, count)) in ranked.iter().take(80) {
        let _ = writeln!(
            out,
            "{:>9} kB {count:>4} x  {ours}  <=  {first}",
            bytes / 1024
        );
    }
    out
}

#[test]
fn a_piece_is_held_until_it_is_given_back() {
    // A size of its own class, which no other test asks for.
    const BYTES: usize = 3 << 30;
    let held = || HELD[class(BYTES)].load(Ordering::Relaxed);
    let at = std::ptr::without_provenance_mut(64);
    came(at, BYTES);
    assert_eq!(held(), BYTES as u64);
    assert!(BOOK.lock().unwrap().contains_key(&64));
    assert!(answer().contains("3145728 kB    1 x"));
    went(at, BYTES);
    assert_eq!(held(), 0);
    assert!(!BOOK.lock().unwrap().contains_key(&64));
}
