//! Videos read by the process that is locked in, which is this program started
//! again. The files in `files/` are messages of ours with a test pattern.

use std::{
    io::Write,
    time::{Duration, Instant},
};

use baylee_video::apart::{Place::Process, Show, helper_if_asked, look, made, stills};

/// The first is as large as a graphics card asks for.
const FILES: [(&str, &[u8]); 4] = [
    ("hardware H.265", include_bytes!("files/wide.mp4")),
    ("AV1", include_bytes!("files/av1.webm")),
    ("H.265", include_bytes!("files/h265.mp4")),
    ("H.264", include_bytes!("files/h264.mp4")),
];

const NAME: &str = "what_a_locked_process_plays";

fn main() {
    if helper_if_asked(|| ()) {
        return;
    }
    // As a harness answers: by name, and never as one that is left out.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ignored = args.iter().any(|arg| arg == "--ignored");
    if args.iter().any(|arg| arg == "--list") {
        if !ignored {
            let _ = writeln!(std::io::stdout(), "{NAME}: test");
        }
        return;
    }
    let wanted = args.iter().find(|arg| !arg.starts_with('-'));
    if ignored || wanted.is_some_and(|name| !NAME.contains(name.as_str())) {
        return;
    }
    for (name, file) in FILES {
        // Linux has H.264 and H.265 only from the system, which may lack them.
        let must = cfg!(target_os = "macos") || name == "AV1";
        let shown = plays(file);
        assert!(shown.is_some() || !must, "{name} does not play");
        let _ = writeln!(std::io::stdout(), "{name}: {shown:?}");
    }
    let made = makes(FILES[0].1);
    assert!(made.is_some() || !cfg!(target_os = "macos"));
    let _ = writeln!(std::io::stdout(), "made: {made:?}");
}

/// A file somebody chose is looked at, watched and made into a message, which
/// plays again.
fn makes(file: &[u8]) -> Option<(u32, usize)> {
    let path = std::env::temp_dir().join(format!("baylee \"a\" {}.mp4", std::process::id()));
    std::fs::write(&path, file).unwrap();
    let (mut facts, mut tiles) = (None, 0);
    look(
        path.clone(),
        (4, 72),
        || false,
        Process,
        |about| facts = Some(about),
        |_| tiles += 1,
    )?;
    let watched = Show::chosen(path.clone(), (200, 600), (640, 360), Process).and_then(all);
    let made = made(path.clone(), (200, 600), 1 << 20, || false, Process, |_| ());
    std::fs::remove_file(path).unwrap();
    if facts.is_none_or(|facts| facts.size != (1280, 720)) || made.is_none() {
        return None;
    }
    let (count, heard) = watched.unwrap();
    assert!(
        tiles == 4 && count >= 17 && heard > 28_000,
        "{tiles} {count} {heard}"
    );
    let made = made.unwrap().file;
    Show::received(move || Some(made), (1280, 720), Process).and_then(all)
}

/// How many pictures of it come, and how much sound.
fn plays(file: &'static [u8]) -> Option<(u32, usize)> {
    let found = stills(move || Some(file), (3, 64), || false, Process);
    let tile = found.first()?;
    assert!(found.len() == 3 && tile.rgba.iter().any(|value| *value > 100));
    Show::received(move || Some(file), (1280, 720), Process).and_then(all)
}

#[allow(clippy::needless_pass_by_value)]
fn all(show: Show) -> Option<(u32, usize)> {
    let start = Instant::now();
    let (mut count, mut at) = (0, 0);
    while !show.ended() {
        assert!(start.elapsed().as_secs() < 30);
        if show.broken() {
            return None;
        }
        if show.picture(at, None).is_some() {
            count += 1;
        } else if show.ready() {
            at += 1;
        } else {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    let heard = show.heard().map_or(0, |heard| heard.samples.len());
    Some((count, heard))
}
