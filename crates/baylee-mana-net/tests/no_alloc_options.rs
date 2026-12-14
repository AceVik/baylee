//! The fast static payability allocates nothing once made
//! (`MANA-CLIENT-TESTPLAN.md` E2). One test in this file, so no other test
//! thread allocates while it counts.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use baylee_mana_net::options::{Class, Convert, Demand, Way};
use baylee_mana_net::options_fast::Fast;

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

/// `mana_bench options`'s generator, seed and all, so the boards are the
/// bench's (its first 500 are the bench's 500).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// `mana_bench`'s board: basics, duals, a pain land with its two ways,
/// sometimes a Signet; and what the hand asks.
fn board(rng: &mut Rng) -> (Vec<Class>, Vec<Demand>) {
    let mut classes = Vec::new();
    for _ in 0..3 + rng.below(5) {
        let first = 1_u8 << rng.below(5);
        let colors = if rng.below(3) == 0 {
            first | 1 << rng.below(5)
        } else {
            first
        };
        classes.push(Class::new(1 + rng.below(3) as u16, colors, 1));
    }
    if rng.below(2) == 0 {
        let mut pain = Class::new(1, 0b10_0011, 1);
        pain.ways = vec![
            Way {
                colors: 0b10_0000,
                amount: 1,
                ..Way::default()
            },
            Way {
                colors: 0b00_0011,
                amount: 1,
                life: -1,
                priced: true,
                ..Way::default()
            },
        ];
        classes.push(pain);
    }
    if rng.below(3) == 0 {
        let mut signet = Class::new(1, 0, 0);
        signet.convert = Some(Convert {
            colors: 1 << rng.below(5),
            amount: 1,
            also: vec![(1 << rng.below(5), 1)],
            consumes: 1,
            consumes_colors: 63,
        });
        classes.push(signet);
    }
    let mut demands = Vec::new();
    for _ in 0..4 + rng.below(8) {
        let mut demand = Demand::generic(rng.below(4) as u32);
        for _ in 0..rng.below(3) {
            demand = demand.pip(1 << rng.below(5), 1);
        }
        demands.push(demand);
    }
    (classes, demands)
}

type Board = (Vec<Class>, Vec<Demand>, Vec<Vec<u16>>);

/// 1,000 prepares, six outcomes and six covers each.
fn pass(fast: &mut Fast, boards: &[Board]) -> (u64, usize) {
    let (mut pay, mut covered) = (0_u64, 0_usize);
    for (classes, demands, used) in boards {
        if fast
            .prepare(classes, demands, 20, false, Some(demands.len() - 1))
            .is_err()
        {
            continue;
        }
        for used in used {
            pay ^= fast.outcome(used, None).pay;
            covered += usize::from(fast.covers(used, None));
        }
    }
    (pay, covered)
}

/// E2: `Fast::new()` once; after a warm-up, 1,000 boards prepared and
/// asked about allocate nothing.
#[test]
fn static_payability_allocates_nothing() {
    const SEED: u64 = 0x6d61_6e61_6265_6e63;
    let mut rng = Rng(SEED);
    let boards: Vec<Board> = (0..1_000)
        .map(|_| {
            let (classes, demands) = board(&mut rng);
            let used = (0..6)
                .map(|_| {
                    classes
                        .iter()
                        .map(|class| rng.below(u64::from(class.left) + 1) as u16)
                        .collect()
                })
                .collect();
            (classes, demands, used)
        })
        .collect();
    let mut fast = Fast::new();
    let warm = pass(&mut fast, &boards);
    let before = ALLOCATIONS.load(Ordering::SeqCst);
    let again = pass(&mut fast, &boards);
    let after = ALLOCATIONS.load(Ordering::SeqCst);
    assert_eq!(warm, again, "seed {SEED:#x}");
    assert!(warm.1 > 0, "seed {SEED:#x}: some boards are paid");
    assert_eq!(
        after - before,
        0,
        "seed {SEED:#x}: allocations while answering warm"
    );
}
