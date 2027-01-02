//! Lists the cameras, and with the name of one looks through it for a while.
//!
//! ```text
//! cargo run --release -p baylee-camera --example look
//! cargo run --release -p baylee-camera --example look -- ID [SIDE] [PACE] [SECONDS] [OTHER SIDE]
//! ```
//!
//! Says once a second what came: size, pace, how late a picture is when it is
//! taken, what was skipped, and how bright it is. With another side it asks
//! for that one half way, and says how long no picture came. Opens a real
//! camera and its light: only for somebody who sits in front of it.

use std::time::{Duration, Instant};

use baylee_camera::{Facing, Picture, Wish};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    println!("permission: {:?}", baylee_camera::permission());
    let Some((id, numbers)) = words.split_first() else {
        list();
        return Ok(());
    };
    let number = |at: usize, usual: u32| numbers.get(at).map_or(Ok(usual), |word| word.parse());
    let usual = Wish::default();
    let wish = Wish {
        side: number(0, usual.side)?,
        pace: number(1, usual.pace)?,
    };
    let seconds = number(2, 10)?;
    let other = number(3, wish.side)?;

    let begun = Instant::now();
    let stream = baylee_camera::open(id, wish)?;
    println!("open after {:?}: {:?}", begun.elapsed(), stream.mode());
    let mut watch = baylee_camera::Watch::new();
    let mut last: Option<Instant> = None;
    for second in 0..seconds {
        if second == seconds / 2 && other != wish.side {
            println!("now {other} lines");
            stream.wish(Wish {
                side: other,
                ..wish
            });
        }
        let until = Instant::now() + Duration::from_secs(1);
        let (mut came, mut late, mut gap) = (0, Duration::ZERO, Duration::ZERO);
        let mut newest = None;
        while let left = until.saturating_duration_since(Instant::now())
            && !left.is_zero()
            && stream.ended().is_none()
        {
            let Some(picture) = stream.next(left) else {
                continue;
            };
            came += 1;
            late = late.max(picture.at.elapsed());
            gap = gap.max(last.map_or(Duration::ZERO, |last| picture.at - last));
            last = Some(picture.at);
            newest = Some(picture);
        }
        let count = stream.count();
        let (size, light) = newest
            .as_ref()
            .map_or(((0, 0), 0.), |one| ((one.wide, one.high), brightness(one)));
        println!(
            "{second:3}: {came} of {size:?}, longest wait {gap:?}, at most {late:?} late, \
             skipped {}, spoilt {}, brightness {light:.1}{}",
            count.skipped,
            count.spoilt,
            if watch.changed() {
                ", cameras changed"
            } else {
                ""
            }
        );
        if let Some(why) = stream.ended() {
            return Err(why.into());
        }
        if second == 0 {
            println!("     {newest:?}");
        }
    }
    let begun = Instant::now();
    drop(stream);
    let off = baylee_camera::closed(Duration::from_secs(5));
    println!("off: {off}, after {:?}", begun.elapsed());
    Ok(())
}

fn list() {
    let cameras = baylee_camera::list();
    println!("{} cameras", cameras.len());
    for camera in cameras {
        let facing = match camera.facing {
            Facing::Front => ", in front",
            Facing::Back => ", at the back",
            Facing::Unknown => "",
        };
        println!("\n{}{facing}\n  {}", camera.name, camera.id);
        for mode in camera.modes {
            let packed = if mode.packed { " packed" } else { "" };
            println!(
                "    {} x {} at {:.2}{packed}",
                mode.wide, mode.high, mode.pace
            );
        }
    }
}

/// The middle brightness, as the numbers say it.
fn brightness(picture: &Picture) -> f64 {
    let plane = picture.bright();
    let sum: u32 = plane
        .bytes
        .chunks(plane.stride)
        .take(picture.high as usize)
        .flat_map(|line| &line[..picture.wide as usize])
        .map(|&light| u32::from(light))
        .sum();
    f64::from(sum) / (f64::from(picture.wide) * f64::from(picture.high))
}
