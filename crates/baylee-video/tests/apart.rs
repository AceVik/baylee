//! Videos read by the process that is locked in, which is this program started
//! again. The files in `files/` are messages of ours with a test pattern.

use std::{
    io::Write,
    time::{Duration, Instant},
};

use baylee_video::{
    Codec, Size,
    apart::{Place::Process, Scene, Show, helper_if_asked, look, made, stills},
    file::Movie,
    live::{Aim, Made, mark::Sent, open},
};

/// The first is as large as a graphics card asks for.
const FILES: [(&str, &[u8]); 4] = [
    ("hardware H.265", include_bytes!("files/wide.mp4")),
    ("AV1", include_bytes!("files/av1.webm")),
    ("H.265", include_bytes!("files/h265.mp4")),
    ("H.264", include_bytes!("files/h264.mp4")),
];

/// From a camera that was held upright.
const CHOSEN: &[u8] = include_bytes!("files/chosen.mp4");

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
        // Linux has H.264 and H.265 only from the system, which may lack them,
        // and Windows has H.264 in every edition with media features.
        // `BAYLEE_VIDEO_DECODERS` says what this machine has. A card alone
        // wants larger pictures than the last three.
        let must = match name {
            "AV1" => true,
            "H.264" => cfg!(target_os = "macos") || demands("media"),
            "hardware H.265" => cfg!(target_os = "macos") || demands("card"),
            _ => cfg!(target_os = "macos"),
        };
        let shown = plays(file);
        assert!(shown.is_some() || !must, "{name} does not play");
        let _ = writeln!(std::io::stdout(), "{name}: {shown:?}");
    }
    talks();
    let made = makes(CHOSEN);
    // `BAYLEE_VIDEO_DECODERS` names a machine's decoders. One with those of
    // Windows has its encoder for H.264 as well.
    let must = cfg!(target_os = "macos") || cfg!(windows) && demands("media");
    assert!(made.is_some() || !must);
    let _ = writeln!(std::io::stdout(), "made: {made:?}");
}

fn demands(maker: &str) -> bool {
    std::env::var("BAYLEE_VIDEO_DECODERS").is_ok_and(|all| all.split(',').any(|one| one == maker))
}

/// A call in every codec this machine makes, and in AV1 on all of them: the
/// size changes on the way, and nothing is left out.
fn talks() {
    let movie = Movie::read(FILES[1].1, 1 << 20).unwrap();
    let scene = Scene::start((640, 360), Process).unwrap();
    let mut at = 0;
    let mut sent = Sent::new(0);
    for picture in &movie.video.pictures {
        let key = movie.video.setup.check(picture.coded).unwrap();
        let how = sent.next();
        let made = Made {
            key,
            ..Made::default()
        };
        let mut coded = picture.coded.to_vec();
        sent.made(how, made).write(Codec::Av1, &mut coded);
        at += 3000;
        comes(&scene, Codec::Av1, at, &coded);
    }
    let _ = writeln!(std::io::stdout(), "call: {} in AV1", at / 3000);
    for codec in [Codec::Av1, Codec::H265, Codec::H264] {
        let mut count = 0;
        for (wide, high) in [(640, 360), (1280, 720)] {
            let size = Size::new(wide, high).unwrap();
            let (rate, bits) = (30, 1_500_000);
            let Ok(mut coder) = open(codec, Aim { size, rate, bits }) else {
                break;
            };
            sent.anew(coder.keeps());
            for light in 0..10 {
                let nv12 = vec![100 + light; size.area() as usize * 3 / 2];
                let how = sent.next();
                let mut coded = Vec::new();
                let made = coder.code(&nv12, how, &mut coded).unwrap();
                if coded.is_empty() {
                    continue;
                }
                sent.made(how, made).write(codec, &mut coded);
                at += 3000;
                comes(&scene, codec, at, &coded);
                count += 1;
            }
        }
        let _ = writeln!(std::io::stdout(), "call: {count} in {codec:?}");
    }
}

fn comes(scene: &Scene, codec: Codec, at: u64, coded: &[u8]) {
    scene.push(codec, at, coded);
    let start = Instant::now();
    // Long enough from now that every picture is due.
    let later = || Instant::now() + Duration::from_secs(5);
    while scene.picture(later(), None).is_none() {
        let waits = start.elapsed().as_secs() < 30 && !scene.broken();
        assert!(waits, "{codec:?} at {at} does not come");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// A file somebody chose is looked at, watched and made into a message, which
/// plays again.
fn makes(file: &[u8]) -> Option<(u32, usize)> {
    // Windows has no such names.
    let quote = if cfg!(windows) { '\'' } else { '"' };
    let name = format!("baylee {quote}a{quote} {}.mp4", std::process::id());
    let path = std::env::temp_dir().join(name);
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
    if facts.is_none_or(|facts| facts.size != (720, 1280)) || made.is_none() {
        return None;
    }
    let (count, heard) = watched.unwrap();
    assert!(
        tiles == 4 && count >= 17 && heard > 28_000,
        "{tiles} {count} {heard}"
    );
    let made = made.unwrap().file;
    Show::received(move || Some(made), (720, 1280), Process).and_then(all)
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
