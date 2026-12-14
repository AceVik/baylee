//! Scoring a row allocates nothing once its scratch is warm
//! (`MANA-CLIENT-TESTPLAN.md` E1). One test in this file, so no other test
//! thread allocates while it counts.
mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use baylee_mana_net::fast::kernel::Kernel;
use baylee_mana_net::fast::{PackedNet, Row, Scratch};
use baylee_mana_net::net2::Net;
use baylee_mana_net::shape2::ROW_BYTES;

/// Counts every allocation and reallocation of the process.
struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is handed to `System` unchanged; only a counter is added.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: the caller's contract is `System`'s.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller's contract is `System`'s.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: the caller's contract is `System`'s.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// One pass over every row through every kernel: scores and the pick.
fn pass(packed: &PackedNet, rows: &[Row], scratches: &mut [(Kernel, Scratch)]) -> usize {
    let mut picks = 0;
    for row in rows {
        for (kernel, scratch) in scratches.iter_mut() {
            let scores = packed.scores(*kernel, &row.situation(), scratch);
            picks += Net::pick(scores).unwrap_or(0);
        }
    }
    picks
}

/// E1: after a warm-up over the 1,000 rows, a second pass allocates nothing.
#[test]
fn scoring_a_row_allocates_nothing() {
    let packed = PackedNet::from_bytes(common::NET).expect("the fixture's net");
    let rows: Vec<Row> = common::ROWS
        .as_chunks::<ROW_BYTES>()
        .0
        .iter()
        .map(|row| Row::read(row).expect("a row"))
        .collect();
    let mut scratches: Vec<(Kernel, Scratch)> = Kernel::available()
        .map(|kernel| (kernel, Scratch::new(packed.width())))
        .collect();
    let warm = pass(&packed, &rows, &mut scratches);
    let before = ALLOCATIONS.load(Ordering::SeqCst);
    let again = pass(&packed, &rows, &mut scratches);
    let after = ALLOCATIONS.load(Ordering::SeqCst);
    assert_eq!(warm, again);
    assert_eq!(after - before, 0, "allocations while scoring warm rows");
}
