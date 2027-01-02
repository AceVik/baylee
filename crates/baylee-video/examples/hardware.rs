//! Whether this machine's chips do with video what they should, and how long
//! they take:
//! `cargo run --release -p baylee-video --features measure --example hardware`.
//!
//! On Linux build it and start `target/release/examples/hardware` itself: with
//! the folders that Cargo names for libraries the system's are not loaded.
//!
//! It asks nothing, opens no window, camera or sound, and ends by itself after
//! a few minutes at most. Lines that begin with `-` are about what the machine
//! does not have, and `WRONG` is what has to be repaired.

use baylee_video::{
    apart::{Place, helper_if_asked},
    measure,
};

fn main() {
    if helper_if_asked(|| ()) {
        return;
    }
    let sizes = [(1920, 1080), (3840, 2160)];
    let well = measure::run(&sizes, Place::Process, &mut |line| println!("{line}"));
    // A driver that hangs would keep an end in good order waiting.
    std::process::exit(i32::from(!well));
}
