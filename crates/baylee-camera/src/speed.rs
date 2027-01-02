//! How long a picture takes to become NV12. Run by hand, on a quiet machine:
//!
//! ```text
//! cargo test --release -p baylee-camera -- --ignored --nocapture speed
//! ```
//!
//! For JPEGs it takes those in `baylee-camera-speed` in the system's folder
//! for passing files, as `ffmpeg` makes them:
//!
//! ```text
//! ffmpeg -f lavfi -i "testsrc2=s=1920x1080,noise=alls=12:allf=t" -frames:v 1 \
//! -pix_fmt yuvj422p -q:v 5 1080-422.jpg
//! ```

use std::time::{Duration, Instant};

use crate::{
    jpeg::Jpeg,
    pixels::{
        self,
        tests::{noise, tight},
    },
};

/// The middle one of many.
fn middle(mut work: impl FnMut()) -> Duration {
    let mut times: Vec<_> = (0..101)
        .map(|_| {
            let begun = Instant::now();
            work();
            begun.elapsed()
        })
        .collect();
    times.sort();
    times[50]
}

#[test]
#[ignore = "says how fast this machine is"]
fn speed() {
    for size in [(1280, 720), (1920, 1080), (3840, 2160)] {
        let noise = noise(size.0 * size.1 * 2 + 128);
        let mut out = vec![0; pixels::bytes(size)];
        for (name, layout) in ["NV12", "YU12", "YUYV", "UYVY"]
            .into_iter()
            .zip(tight(&noise, size))
        {
            let took = middle(|| pixels::nv12(layout, size, &mut out).unwrap());
            println!("{name} {size:?}: {took:?}");
        }
    }
    let Ok(files) = std::fs::read_dir(std::env::temp_dir().join("baylee-camera-speed")) else {
        return;
    };
    for file in files {
        let path = file.unwrap().path();
        let jpeg = std::fs::read(&path).unwrap();
        let (wide, high) = image::image_dimensions(&path).unwrap();
        let size = (wide as usize, high as usize);
        let mut out = vec![0; pixels::bytes(size)];
        let mut decoder = Jpeg::default();
        let took = middle(|| decoder.nv12(&jpeg, size, &mut out).unwrap());
        println!("{} of {} bytes: {took:?}", path.display(), jpeg.len());
    }
}
