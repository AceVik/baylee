//! Several devices of two or three people, and the letters between them.

use super::*;

/// One device with the account on it, and what it was told to do.
struct One {
    device: Device,
    calls: Calls,
    did: Vec<Order>,
}

struct World {
    now: Instant,
    ones: Vec<One>,
    /// Letters on their way: from, to, bytes.
    post: VecDeque<(usize, Device, Vec<u8>)>,
}

impl World {
    /// One device for each tag; the same tag twice is a second device.
    fn of(tags: &[u32]) -> Self {
        let ones = tags.iter().enumerate().map(|(place, tag)| One {
            device: Device {
                tag: *tag,
                id: format!("device-{place}"),
            },
            calls: Calls::new(*tag),
            did: Vec::new(),
        });
        Self {
            now: Instant::now(),
            ones: ones.collect(),
            post: VecDeque::new(),
        }
    }

    fn devices(&self, tag: u32) -> Vec<Device> {
        let all = self.ones.iter().map(|one| one.device.clone());
        all.filter(|device| device.tag == tag).collect()
    }

    fn ring(&mut self, one: usize, tag: u32) -> Uuid {
        let (id, devices) = (Uuid::now_v7(), self.devices(tag));
        let offer = format!("offer of {one}");
        assert!(
            self.ones[one]
                .calls
                .ring(self.now, id, devices, true, offer)
        );
        id
    }

    /// Takes the orders out, and puts letters on their way.
    fn collect(&mut self) {
        for (place, one) in self.ones.iter_mut().enumerate() {
            while let Some(order) = one.calls.order() {
                if let Order::Tell { to, letter } = &order {
                    assert!(letter.len() <= MOST);
                    for device in to {
                        self.post.push_back((place, device.clone(), letter.clone()));
                    }
                } else {
                    one.did.push(order);
                }
            }
        }
    }

    fn deliver(&mut self) {
        self.collect();
        while let Some((from, to, letter)) = self.post.pop_front() {
            let from = self.ones[from].device.clone();
            let one = self.ones.iter_mut().find(|one| one.device == to).unwrap();
            one.calls.hear(self.now, &from, &letter);
            self.collect();
        }
    }

    fn pass(&mut self, time: Duration) {
        self.now += time;
        for one in &mut self.ones {
            one.calls.tick(self.now);
        }
        self.deliver();
    }

    fn did(&mut self, one: usize) -> Vec<Order> {
        std::mem::take(&mut self.ones[one].did)
    }

    fn stages(&self) -> Vec<Option<Stage>> {
        self.ones.iter().map(|one| one.calls.stage()).collect()
    }

    fn take(&mut self, one: usize) {
        let now = self.now;
        assert!(self.ones[one].calls.take(now, format!("answer of {one}")));
        self.deliver();
    }
}

const RINGING: Order = Order::Ringing { tag: 1, film: true };

#[test]
fn a_call_is_taken_and_ended() {
    let mut world = World::of(&[1, 2]);
    world.ring(0, 2);
    world.deliver();
    assert_eq!(world.did(0), [Order::Reached]);
    assert_eq!(world.did(1), [RINGING]);
    assert_eq!(world.ones[1].calls.offer(), Some("offer of 0"));
    world.take(1);
    assert_eq!(world.did(0), [Order::Settle("answer of 1".into())]);
    world.ones.iter_mut().for_each(|one| one.calls.up());
    assert_eq!(world.stages(), [Some(Stage::Talking); 2]);
    // It goes on for as long as they like.
    world.pass(Duration::from_secs(7_200));
    assert_eq!(world.stages(), [Some(Stage::Talking); 2]);
    let now = world.now;
    world.ones[1].calls.leave(now);
    world.deliver();
    assert_eq!(world.did(0), [Order::Over(End::HungUp)]);
    assert_eq!(world.did(1), [Order::Over(End::HungUp)]);
}

#[test]
fn nobody_takes_it() {
    let mut world = World::of(&[1, 2]);
    world.ring(0, 2);
    world.deliver();
    world.pass(RINGS);
    let missed = Order::Missed { tag: 2, film: true };
    assert_eq!(world.did(0)[1..], [missed, Order::Over(End::Nobody)]);
    assert!(matches!(world.did(1)[1..], [Order::Over(_)]));
    assert_eq!(world.stages(), [None, None]);
}

#[test]
fn nobody_is_there_at_all() {
    let mut world = World::of(&[1, 2]);
    world.ring(0, 2);
    world.collect();
    world.post.clear();
    let now = world.now + RINGS;
    world.ones[0].calls.tick(now);
    world.collect();
    assert!(world.did(0).contains(&Order::Missed { tag: 2, film: true }));
}

#[test]
fn the_ring_is_taken_back() {
    let mut world = World::of(&[1, 2]);
    world.ring(0, 2);
    world.deliver();
    let now = world.now;
    world.ones[0].calls.leave(now);
    world.deliver();
    assert!(world.did(0).contains(&Order::Missed { tag: 2, film: true }));
    assert_eq!(world.did(1)[1..], [Order::Over(End::HungUp)]);
}

#[test]
fn a_person_says_no() {
    let mut world = World::of(&[1, 2, 2]);
    world.ring(0, 2);
    world.deliver();
    let now = world.now;
    world.ones[1].calls.leave(now);
    world.deliver();
    assert_eq!(world.did(0).last(), Some(&Order::Over(End::Declined)));
    assert_eq!(world.stages(), [None; 3]);
}

#[test]
fn the_first_device_that_takes_it_has_it() {
    let mut world = World::of(&[1, 2, 2]);
    world.ring(0, 2);
    world.deliver();
    world.take(2);
    assert_eq!(world.did(1).last(), Some(&Order::Over(End::Elsewhere)));
    assert_eq!(
        world.stages(),
        [Some(Stage::Joining), None, Some(Stage::Joining)]
    );
}

#[test]
fn whoever_is_in_a_call_is_busy() {
    let mut world = World::of(&[1, 2, 3]);
    world.ring(0, 2);
    world.deliver();
    world.take(1);
    world.did(1);
    world.ring(2, 2);
    world.deliver();
    assert!(world.did(1).is_empty(), "the call is not disturbed");
    let missed = Order::Missed { tag: 2, film: true };
    assert_eq!(world.did(2), [missed, Order::Over(End::Busy)]);
}

#[test]
fn two_who_call_each_other_are_in_one_call() {
    let mut world = World::of(&[1, 2]);
    world.ring(0, 2);
    world.ring(1, 1);
    world.deliver();
    assert_eq!(world.did(1), [Order::Meet("offer of 0".into())]);
    assert!(world.did(0).is_empty());
    world.take(1);
    assert_eq!(world.did(0), [Order::Settle("answer of 1".into())]);
    assert_eq!(world.stages(), [Some(Stage::Joining); 2]);
}

#[test]
fn a_line_that_never_comes_up_ends_the_call() {
    let mut world = World::of(&[1, 2]);
    world.ring(0, 2);
    world.deliver();
    world.take(1);
    world.pass(JOINS);
    assert_eq!(world.did(0).last(), Some(&Order::Over(End::Lost)));
    assert_eq!(world.stages(), [None, None]);
}

#[test]
fn a_line_that_breaks_is_mended_and_an_old_offer_is_not_taken() {
    let mut world = World::of(&[1, 2]);
    world.ring(0, 2);
    world.deliver();
    world.take(1);
    world.ones.iter_mut().for_each(|one| one.calls.up());
    world.did(0);
    world.did(1);
    let now = world.now;
    world.ones[0].calls.down(now);
    world.collect();
    assert_eq!(world.did(0), [Order::Again]);
    world.ones[0].calls.mend("first".into());
    world.ones[0].calls.mend("second".into());
    world.collect();
    let (first, second) = (world.post[0].clone(), world.post[1].clone());
    world.post = VecDeque::from([second, first]);
    world.deliver();
    assert_eq!(world.did(1), [Order::Mend("second".into())]);
    world.ones[1].calls.mended("answer".into());
    world.deliver();
    assert_eq!(world.did(0), [Order::Mended("answer".into())]);
    world.ones.iter_mut().for_each(|one| one.calls.up());
    assert_eq!(world.stages(), [Some(Stage::Talking); 2]);
}

#[test]
fn no_address_leaves_before_the_call_is_taken() {
    let mut world = World::of(&[1, 2]);
    world.ring(0, 2);
    world.deliver();
    world.ones[1].calls.here(&["at home".into()]);
    world.collect();
    assert!(world.post.is_empty());
    // Nor does whoever only rings show where they are.
    world.ones[0].calls.here(&["caller".into()]);
    world.collect();
    assert!(world.post.is_empty());
    world.did(1);
    world.take(1);
    assert_eq!(world.did(1), [Order::Places(vec!["caller".into()])]);
}

#[test]
fn who_is_away_gives_no_sign_until_they_take_it() {
    let mut world = World::of(&[1, 2, 3]);
    world.ones[1].calls.hide(true);
    world.ring(0, 2);
    world.deliver();
    assert!(world.did(0).is_empty());
    assert_eq!(world.did(1), [RINGING]);
    let now = world.now;
    world.ones[1].calls.leave(now);
    world.deliver();
    assert_eq!(world.ones[0].calls.stage(), Some(Stage::Calling));
    world.ones[0].calls.leave(now);
    world.deliver();
    world.did(0);
    world.ring(0, 2);
    world.deliver();
    world.take(1);
    assert_eq!(world.ones[0].calls.stage(), Some(Stage::Joining));
    world.ring(2, 2);
    world.deliver();
    assert!(world.did(2).is_empty());
    assert_eq!(world.ones[2].calls.stage(), Some(Stage::Calling));
}

#[test]
fn nobody_asks_all_the_time_that_the_line_is_mended() {
    let mut world = World::of(&[1, 2]);
    let id = world.ring(0, 2);
    world.deliver();
    world.take(1);
    world.ones.iter_mut().for_each(|one| one.calls.up());
    world.did(0);
    world.did(1);
    let from = world.ones[0].device.clone();
    let mut asked = 0;
    for turn in 1..=90 {
        let letter = postcard::to_allocvec(&Letter {
            version: VERSION,
            call: id,
            say: Say::Mend {
                turn,
                offer: "again".into(),
            },
        });
        let now = world.now + Duration::from_millis(400) * u32::from(turn);
        world.ones[1].calls.hear(now, &from, &letter.unwrap());
        world.collect();
        asked += world.did(1).len();
    }
    assert_eq!(asked, 2 * MOST_MENDS);
}

#[test]
fn what_comes_late_or_from_elsewhere_begins_nothing() {
    let mut world = World::of(&[1, 2, 3]);
    world.ring(0, 2);
    world.collect();
    let ring = world.post[0].clone();
    world.deliver();
    let now = world.now;
    world.ones[1].calls.leave(now);
    world.deliver();
    world.did(1);
    // The same ring again.
    world.post.push_back(ring);
    world.deliver();
    assert!(world.did(1).is_empty());
    // Somebody else ends a call they have no part in.
    let id = world.ring(0, 2);
    world.deliver();
    let letter = postcard::to_allocvec(&Letter {
        version: VERSION,
        call: id,
        say: Say::Stop { taken: false },
    });
    let to = world.ones[1].device.clone();
    world.post.push_back((2, to, letter.unwrap()));
    world.deliver();
    assert_eq!(world.ones[1].calls.stage(), Some(Stage::Ringing));
}

#[test]
fn a_ring_that_was_overtaken_by_its_end_does_not_ring() {
    let mut world = World::of(&[1, 2]);
    world.ring(0, 2);
    let now = world.now;
    world.ones[0].calls.leave(now);
    world.collect();
    world.post.make_contiguous().reverse();
    world.deliver();
    assert!(world.did(1).is_empty());
}

#[test]
fn nobody_rings_all_the_time() {
    let mut world = World::of(&[1, 2]);
    let mut heard = 0;
    for _ in 0..20 {
        world.ring(0, 2);
        world.deliver();
        let now = world.now;
        world.ones[0].calls.leave(now);
        world.pass(Duration::from_secs(1));
        heard += world.did(1).iter().filter(|did| **did == RINGING).count();
    }
    assert_eq!(heard, MOST_RINGS);
    world.pass(Duration::from_secs(61));
    world.ring(0, 2);
    world.deliver();
    assert_eq!(world.did(1), [RINGING]);
}

#[test]
fn damaged_letters_change_nothing() {
    let mut world = World::of(&[1, 2]);
    world.ring(0, 2);
    world.collect();
    let (_, _, ring) = world.post[0].clone();
    world.post.clear();
    let from = world.ones[0].device.clone();
    let now = world.now;
    let calls = &mut world.ones[1].calls;
    for cut in 0..ring.len() {
        calls.hear(now, &from, &ring[..cut]);
    }
    let mut longer = ring.clone();
    longer.push(0);
    calls.hear(now, &from, &longer);
    calls.hear(now, &from, &vec![1; MOST + 1]);
    let mut other = ring.clone();
    other[0] = VERSION + 1;
    calls.hear(now, &from, &other);
    assert!(calls.order().is_none());
    assert_eq!(calls.stage(), None);
    calls.hear(now, &from, &ring);
    assert_eq!(calls.stage(), Some(Stage::Ringing));
}

#[test]
fn whoever_hears_nothing_says_so_until_the_caller_offers_anew() {
    let mut world = World::of(&[1, 2]);
    world.ring(0, 2);
    world.deliver();
    world.take(1);
    world.ones.iter_mut().for_each(|one| one.calls.up());
    world.did(0);
    let now = world.now;
    world.ones[1].calls.down(now);
    world.collect();
    // The first word is lost.
    world.post.clear();
    assert_eq!(world.ones[0].calls.stage(), Some(Stage::Talking));
    world.pass(TRY);
    assert_eq!(world.did(0), [Order::Again]);
    assert_eq!(world.stages(), [Some(Stage::Mending); 2]);
    world.pass(TRY);
    assert_eq!(world.did(0), [Order::Again], "and once more");
    world.pass(MENDS);
    assert_eq!(world.did(0).last(), Some(&Order::Over(End::Lost)));
}
