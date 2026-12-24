//! Offline cutter for the picture of the Ring. Never linked into the game.
//! Needs FFmpeg and cwebp on the path.
//!
//!   rustc --edition 2024 -O prepare.rs -o /tmp/prepare-ring && /tmp/prepare-ring
//!
//! Run in this directory; reads `source/`, writes `out/`.
use std::process::Command;

fn ffmpeg(args: &[&str]) {
    let done = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y"])
        .args(args)
        .status()
        .expect("ffmpeg runs");
    assert!(done.success(), "ffmpeg {args:?}");
}

fn webp(args: &[&str]) {
    let done = Command::new("cwebp")
        .arg("-quiet")
        .args(args)
        .status()
        .expect("cwebp runs");
    assert!(done.success(), "cwebp {args:?}");
}

fn main() {
    std::fs::create_dir_all("out").expect("out");
    let work = std::env::temp_dir().join("prepare-ring");
    std::fs::create_dir_all(&work).expect("work");
    let work = work.to_str().expect("utf-8");

    // The Ring: brightness becomes alpha, so the black ground and the hole
    // are clear; beside it a soft round glow and a halo that is brightest
    // on the band (drawn at twice the ring's size), both white, to be tinted.
    ffmpeg(&[
        "-i",
        "source/ring-b.webp",
        "-i",
        "source/ring-b.webp",
        "-filter_complex",
        "[0]crop=1800:1800:124:124,scale=256:256:flags=area,format=rgb24[c];\
         [1]crop=1800:1800:124:124,scale=256:256:flags=area,format=gray,\
         lut=y='clip(val*7-70,0,255)'[a];[c][a]alphamerge,format=rgba[ring];\
         color=white:s=256x256,format=rgb24[w];\
         color=black:s=256x256,format=gray,geq=lum='255*pow(clip(1-hypot(X-127.5,Y-127.5)/128,0,1),1.7)'[g];\
         [w][g]alphamerge,format=rgba[glow];\
         color=white:s=256x256,format=rgb24[w2];\
         color=black:s=256x256,format=gray,geq=lum='255*pow(clip((128-hypot(X-127.5,Y-127.5))/34,0,1)*exp(-pow((hypot(X-127.5,Y-127.5)-50)/if(lt(hypot(X-127.5,Y-127.5),50),15,36),2)),1.85)'[h];\
         [w2][h]alphamerge,format=rgba[halo];[ring][glow][halo]hstack=inputs=3",
        "-frames:v",
        "1",
        &format!("{work}/ring.png"),
    ]);
    webp(&[
        "-q",
        "90",
        "-alpha_q",
        "100",
        "-m",
        "6",
        "-exact",
        &format!("{work}/ring.png"),
        "-o",
        "out/ring.webp",
    ]);
}
