//! The exchange between a made-up account and a friend's real phone. The
//! letters between them are handed over unsealed: their sealing has tests of
//! its own in `baylee-client-core`.

use super::post::Errand;
use super::*;

/// The friend.
const BOB: &str = "0012";

/// A machine with neither microphone nor loudspeaker.
pub(super) struct Mute;

impl Sound for Mute {
    fn open(&mut self, _: &Wish) -> sound::Devices {
        sound::Devices::default()
    }

    fn stands(&mut self, _: &Wish) -> bool {
        true
    }

    fn close(&mut self) {}
}

fn exchange() -> Exchange {
    Exchange {
        wake: Some(Arc::new(|| {})),
        // No post is started.
        again: Some(Instant::now() + Duration::from_hours(1)),
        ..Exchange::default()
    }
}

/// One side of a call, and the friend's phone at the other.
struct Scene {
    host: SocialHost,
    calls: Calls,
    exchange: Exchange,
    wants: Wants,
    bob: Phone,
}

impl Scene {
    fn new() -> Self {
        let bob = Phone::new(number(BOB).unwrap(), None, || Mute, || {}).unwrap();
        Self {
            host: super::super::central::tests::host(),
            calls: Calls {
                ready: true,
                ..Calls::default()
            },
            exchange: exchange(),
            wants: Wants::default(),
            bob,
        }
    }

    fn frame(&mut self, presses: Vec<Press>) {
        self.exchange
            .work(&mut self.host, &mut self.calls, &self.wants, presses);
    }

    /// Bob rings at this side's device, and the letter arrives.
    fn bob_rings(&mut self) {
        let machine = self.host.machine.as_ref().unwrap();
        let here = Device {
            tag: number(&machine.me().tag).unwrap(),
            id: machine.device_id().to_owned(),
        };
        self.bob.order(Order::Ring {
            id: Uuid::now_v7(),
            devices: vec![here],
            film: false,
        });
        let letter = wait(|| match self.bob.news() {
            Some(News::Tell { letter, .. }) => Some(letter),
            _ => None,
        });
        self.letter(letter);
    }

    fn letter(&mut self, letter: Vec<u8>) {
        let machine = self.host.machine.as_ref().unwrap();
        let letter = CallLetter {
            tag: BOB.into(),
            device: "bob".into(),
            letter,
        };
        self.exchange.read(machine, &self.wants, letter);
    }

    /// Runs frames until the call stands as told.
    fn until(&mut self, stage: Option<Shown>) {
        wait(|| {
            self.frame(Vec::new());
            let now = self.calls.call.as_ref().map(|call| call.stage);
            (now == stage).then_some(())
        });
    }
}

fn wait<T>(mut look: impl FnMut() -> Option<T>) -> T {
    for _ in 0..2_000 {
        if let Some(found) = look() {
            return found;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("nothing came");
}

#[test]
fn a_friend_who_rings_and_gives_up_was_missed() {
    let mut scene = Scene::new();
    scene.bob_rings();
    scene.until(Some(Shown::Incoming));
    let call = scene.calls.call.as_ref().unwrap();
    assert_eq!((call.tag.as_str(), call.film), (BOB, false));

    scene.bob.order(Order::Leave);
    let letter = wait(|| match scene.bob.news() {
        Some(News::Tell { letter, .. }) => Some(letter),
        _ => None,
    });
    scene.letter(letter);
    scene.until(Some(Shown::Over(End::Missed)));
}

#[test]
fn a_declined_call_is_gone_at_once_and_stays_gone() {
    let mut scene = Scene::new();
    scene.bob_rings();
    scene.until(Some(Shown::Incoming));
    scene.frame(vec![Press::Decline]);
    assert!(scene.calls.call.is_none());
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(5));
        scene.frame(Vec::new());
        assert!(scene.calls.call.is_none());
    }
    // The next one rings again.
    scene.bob.order(Order::Leave);
    wait(|| matches!(scene.bob.news(), Some(News::Stage(None))).then_some(()));
    scene.bob_rings();
    scene.until(Some(Shown::Incoming));
}

#[test]
fn who_wants_no_calls_hears_none() {
    let mut scene = Scene::new();
    scene.wants.nobody = true;
    scene.bob_rings();
    assert!(scene.exchange.phone.is_none(), "not even a phone is there");
}

#[test]
fn a_call_that_is_taken_connects_and_can_be_muted_and_hung_up() {
    let mut scene = Scene::new();
    scene.bob_rings();
    scene.until(Some(Shown::Incoming));
    scene.frame(vec![Press::Take { film: false }]);
    scene.until(Some(Shown::Talking));
    let call = scene.calls.call.as_ref().unwrap();
    assert!(call.since.is_none(), "nobody is heard yet");

    scene.frame(vec![Press::Mute(true)]);
    assert!(scene.calls.call.as_ref().unwrap().own.muted);
    scene.frame(vec![Press::HangUp]);
    scene.until(Some(Shown::Over(End::HungUp)));
}

#[test]
fn nobody_is_rung_who_is_no_friend() {
    let mut scene = Scene::new();
    let ring = Press::Ring {
        tag: BOB.into(),
        film: false,
    };
    scene.frame(vec![ring.clone()]);
    let call = scene.calls.call.take().unwrap();
    assert_eq!(call.stage, Shown::Over(End::Nobody));

    // And nobody at all while Central carries no calls.
    scene.calls.ready = false;
    scene.frame(vec![ring]);
    assert!(scene.calls.call.is_none());
}

#[test]
fn the_post_asks_often_only_while_a_call_waits() {
    let mut scene = Scene::new();
    let (post, asked, _tell) = Post::bare();
    scene.exchange.post = Some(post);
    let waits = || match asked.try_recv() {
        Ok(Errand::Waits(waits)) => Some(waits),
        _ => None,
    };
    scene.frame(Vec::new());
    assert_eq!(waits(), None);
    scene.bob_rings();
    scene.until(Some(Shown::Incoming));
    assert_eq!(waits(), Some(true));
    scene.frame(vec![Press::Decline]);
    assert!(!wait(waits));
}

#[test]
fn a_central_without_calls_offers_none() {
    let mut scene = Scene::new();
    scene.calls.ready = false;
    let (post, _asked, tell) = Post::bare();
    scene.exchange.post = Some(post);
    tell.send(post::News::Ready).unwrap();
    scene.frame(Vec::new());
    assert!(scene.calls.ready);
    drop(tell);
    scene.frame(Vec::new());
    assert!(scene.calls.ready, "a sign-in that was renewed is no reason");
    let (post, _asked, tell) = Post::bare();
    scene.exchange.post = Some(post);
    drop(tell);
    scene.frame(Vec::new());
    assert!(!scene.calls.ready, "but a second time is");
}

#[test]
fn an_account_that_leaves_ends_its_call() {
    let mut scene = Scene::new();
    scene.bob_rings();
    scene.until(Some(Shown::Incoming));
    scene.exchange.end(scene.host.machine.as_mut());
    assert!(scene.exchange.phone.is_none() && scene.exchange.post.is_none());
    assert!(scene.exchange.wake.is_some());
}

#[test]
fn a_line_is_as_good_as_it_sounds() {
    let ms = |ms| Some(Duration::from_millis(ms));
    assert_eq!(line(None, None), Line::Good);
    assert_eq!(line(ms(120), Some(0.02)), Line::Good);
    assert_eq!(line(ms(120), Some(0.08)), Line::Weak);
    assert_eq!(line(ms(400), None), Line::Weak);
    assert_eq!(line(ms(40), Some(0.2)), Line::VeryWeak);
    assert_eq!(line(ms(900), Some(0.0)), Line::VeryWeak);
}

/// The camera goes on when it is asked for, and off with the call.
#[test]
fn a_camera_goes_on_and_off_as_asked() {
    let mut scene = Scene::new();
    scene.bob_rings();
    scene.until(Some(Shown::Incoming));
    scene.frame(vec![Press::Take { film: true }]);
    let camera = |scene: &Scene| scene.calls.call.as_ref().map(|call| call.own.camera);
    let until = |scene: &mut Scene, on: bool| {
        wait(|| {
            scene.frame(Vec::new());
            (camera(scene) == Some(on)).then_some(())
        });
    };
    until(&mut scene, true);
    scene.frame(vec![Press::Camera(false)]);
    until(&mut scene, false);
    scene.frame(vec![Press::Camera(true)]);
    until(&mut scene, true);
    assert_eq!(scene.calls.call.as_ref().unwrap().blind, None);

    // Its picture is there until the call is over.
    let (mut images, mut films) = (Assets::default(), Assets::default());
    let seen = UVec2::new(800, 450);
    let mut draw = |scene: &mut Scene| {
        let glass = &mut Glass {
            images: &mut images,
            films: &mut films,
        };
        let Scene {
            exchange, calls, ..
        } = scene;
        exchange.draw(calls, seen, glass, Instant::now());
        let call = scene.calls.call.as_ref().unwrap();
        (call.own.picture.clone(), call.theirs.picture.is_some())
    };
    let film = wait(|| {
        scene.frame(Vec::new());
        draw(&mut scene).0
    });
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(draw(&mut scene), (Some(film), false), "one film for all");
    scene.frame(vec![Press::HangUp]);
    scene.until(Some(Shown::Over(End::HungUp)));
    assert_eq!(draw(&mut scene), (None, false));
}
