//! A long call between two phones on this machine, over its real sockets and
//! in real time, and what went wrong in it:
//!
//! ```sh
//! cargo run --release -p baylee-phone --example long -- 60
//! ```
//!
//! talks for sixty minutes with made-up devices whose clocks run apart as
//! those of real ones do. `devices` as a second word takes the machine's own
//! microphone and loudspeaker for both ends instead, and a third and fourth
//! name them. Each minute has a line. It fails when more than a thousandth of
//! what was heard was invented, or when a loudspeaker ran dry.

#![expect(clippy::cast_precision_loss, reason = "shares of a count")]
#![cfg_attr(target_arch = "wasm32", allow(unused))]

// PLATFORM(browser): a browser brings calls of its own.
#[cfg(target_arch = "wasm32")]
fn main() {}

// PLATFORM(browser): as above.
#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    run::main()
}

// PLATFORM(browser): as above.
#[cfg(not(target_arch = "wasm32"))]
mod run {
    use std::process::ExitCode;
    use std::time::{Duration, Instant};

    use baylee_phone::sound::made::Made;
    use baylee_phone::sound::{Wish, device};
    use baylee_phone::{Device, News, Order, Phone, Stage, State, Strength, Treatment};
    use uuid::Uuid;

    struct Side {
        phone: Phone,
        me: Device,
        talks: bool,
        before: State,
        broke: u32,
    }

    fn side(tag: u32, real: Option<&Wish>) -> Side {
        let phone = if real.is_some() {
            Phone::new(tag, &[], device::Machine::default, || {})
        } else {
            let (pitch, off) = if tag == 1 { (180, 60.0) } else { (240, -40.0) };
            Phone::new(tag, &[], move || Made::new(pitch, off), || {})
        };
        let phone = phone.expect("threads");
        if let Some(wish) = real {
            phone.order(Order::Use(wish.clone()));
        }
        phone.order(Order::Treat(Treatment {
            echo: true,
            noise: Strength::Limited(0.0),
            gain: 0.0,
        }));
        Side {
            phone,
            me: Device {
                tag,
                id: format!("device-{tag}"),
            },
            talks: false,
            before: State::default(),
            broke: 0,
        }
    }

    fn carry(sides: &mut [Side; 2], until: Instant) {
        while Instant::now() < until {
            for own in 0..2 {
                while let Some(news) = sides[own].phone.news() {
                    match news {
                        News::Tell { letter, .. } => {
                            let from = sides[own].me.clone();
                            sides[1 - own].phone.order(Order::Letter { from, letter });
                        }
                        News::Ringing { .. } => sides[own].phone.order(Order::Take),
                        News::Stage(stage) => {
                            sides[own].talks = stage == Some(Stage::Talking);
                            sides[own].broke += u32::from(stage == Some(Stage::Mending));
                        }
                        News::Over(end) => println!("{} is over: {end:?}", sides[own].me.tag),
                        _ => {}
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    pub fn main() -> ExitCode {
        let words: Vec<String> = std::env::args().skip(1).collect();
        let minutes: u32 = words
            .first()
            .map_or(1, |word| word.parse().expect("minutes"));
        let named = |at: usize| words.get(at).cloned();
        let real = (named(1).as_deref() == Some("devices")).then(|| Wish {
            heard: named(2),
            played: named(3),
        });
        let mut sides = [side(1, real.as_ref()), side(2, real.as_ref())];
        sides[0].phone.order(Order::Ring {
            id: Uuid::now_v7(),
            devices: vec![sides[1].me.clone()],
            film: false,
        });
        carry(&mut sides, Instant::now() + Duration::from_secs(5));
        if !sides.iter().all(|side| side.talks) {
            println!("the two never met");
            return ExitCode::FAILURE;
        }
        for side in &mut sides {
            side.before = side.phone.look().state.unwrap_or_default();
        }
        let first = [0, 1].map(|own| sides[own].before);
        let dry = [0, 1].map(|own| sides[own].phone.look().level.dry);
        let began = Instant::now();
        for minute in 1..=minutes {
            carry(&mut sides, began + minute * Duration::from_mins(1));
            for side in &mut sides {
                let look = side.phone.look();
                let now = look.state.unwrap_or_default();
                let (voice, last) = (now.voice, side.before.voice);
                println!(
                    "{minute:>3} min, {}: {} gaps, {:.3} % invented, {:+} samples caught up, \
                     {} ms wait, {:?} there and back, {} dry",
                    side.me.tag,
                    voice.gaps - last.gaps,
                    (voice.invented - last.invented) as f64 * 100.0
                        / (voice.given - last.given).max(1) as f64,
                    (voice.hurried - last.hurried).cast_signed()
                        - (voice.slowed - last.slowed).cast_signed(),
                    voice.waiting,
                    now.health.trip.unwrap_or_default(),
                    look.level.dry,
                );
                side.before = now;
            }
        }
        let mut good = true;
        for (own, side) in sides.iter().enumerate() {
            let look = side.phone.look();
            let voice = look.state.unwrap_or_default().voice;
            let given = (voice.given - first[own].voice.given).max(1);
            let share = (voice.invented - first[own].voice.invented) as f64 / given as f64;
            let dry = look.level.dry - dry[own];
            println!(
                "{}: {} gaps, {:.4} % invented, {dry} times dry, broke {} times",
                side.me.tag,
                voice.gaps - first[own].voice.gaps,
                share * 100.0,
                side.broke
            );
            good &= side.talks && side.broke == 0 && dry == 0 && share < 0.001;
        }
        if good {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    }
}
