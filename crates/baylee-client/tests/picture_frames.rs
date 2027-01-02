//! Portraits, cosmetics and chat pictures read by the real client executable
//! started again as a helper. The parent bounds the file and reads the frames.

use std::process::Command;

use std::time::Duration;

use baylee_client::portraits::helper::{self, FLAG};

/// The client's own deadline is 10 s; a freshly built debug executable of a
/// gigabyte can take longer than that to start the first time macOS sees it,
/// which is not what these tests are about.
const DEADLINE: Duration = Duration::from_secs(120);

/// The fixture the unit tests use: 256 px, six frames of 100, 200, 300,
/// 400, 500 and 100 ms (`libsvtav1` from ffmpeg's `testsrc2`).
const MOVING: &[u8] = include_bytes!("data/picture-moving.avif");

fn decoder() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_baylee-client"));
    command.arg(FLAG);
    command
}

#[test]
fn the_client_decodes_a_moving_picture_in_a_child_of_its_own() {
    let frames = helper::decode(decoder(), MOVING, DEADLINE).expect("the frames");
    assert_eq!(frames.durations, vec![100, 200, 300, 400, 500, 100]);
    assert_eq!(frames.rgba.len(), 6);
    assert!(frames.rgba.iter().all(|frame| frame.len() == 128 * 128 * 4));
    assert_ne!(frames.rgba[0], frames.rgba[3], "the pattern moves");
}

/// Central's own SVT-made sequence: hidden frames, and a last sample that
/// only shows an earlier frame again.
#[test]
fn the_client_decodes_central_s_svt_sequence() {
    const SVT: &[u8] = include_bytes!("data/picture-svt-hidden.avif");
    let frames = helper::decode(decoder(), SVT, DEADLINE).expect("the frames");
    assert_eq!(frames.durations, vec![100, 300, 1500]);
    assert_eq!(frames.rgba.len(), 3);
}

#[test]
fn the_decoder_refuses_a_damaged_sequence_without_harm() {
    // The tables stand, the AV1 data is overwritten: the parent's reading
    // takes it, the child's decoder refuses it (or dies), and the parent
    // answers a refusal either way.
    let mut damaged = MOVING.to_vec();
    let mdat = damaged
        .windows(4)
        .position(|w| w == b"mdat")
        .expect("an mdat box");
    for byte in damaged.iter_mut().skip(mdat + 4) {
        *byte ^= 0x5a;
    }
    let result = helper::decode(decoder(), &damaged, DEADLINE);
    assert!(result.is_err(), "{result:?}");
    // And the next picture decodes as before.
    assert!(helper::decode(decoder(), MOVING, DEADLINE).is_ok());
}

#[test]
fn the_decoder_takes_no_other_arguments() {
    let status = Command::new(env!("CARGO_BIN_EXE_baylee-client"))
        .arg(FLAG)
        .arg("--anything")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .expect("it ran");
    assert!(!status.success());
}

#[test]
fn cosmetic_frames_repeat_on_demand_and_exit_at_eof() {
    use baylee_worker::frame;
    use std::io::Write as _;
    use std::process::Stdio;

    let mut command = Command::new(env!("CARGO_BIN_EXE_baylee-client"));
    command
        .arg("--cosmetic-frames")
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", root);
    }
    let mut child = command.spawn().expect("a decoder");
    {
        let mut input = child.stdin.take().unwrap();
        frame::write(&mut input, MOVING, baylee_avif::Bounds::COSMETIC.max_bytes).unwrap();
        // One full pass of this fixture and the first frame of the next.
        input.write_all(&[1; 7]).unwrap();
    }
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    let mut frames = result.stdout.as_slice();
    // The parent infers all plane sizes from the validated track. The
    // first byte carries only the matrix and range.
    let bytes = 1 + 256 * 256 + 2 * 128 * 128;
    let first = frame::read(&mut frames, bytes).unwrap();
    assert_eq!(first.len(), bytes);
    assert!(first[0] <= 3);
    let mut player =
        baylee_avif::Player::open_static(MOVING, &baylee_avif::Bounds::COSMETIC, 1).unwrap();
    let mut decoded = baylee_avif::Frame::default();
    player.advance(&mut decoded).unwrap();
    assert_eq!(&first[1..], [decoded.y, decoded.u, decoded.v].concat());
    assert_ne!(frame::read(&mut frames, bytes).unwrap(), first);
    for _ in 2..6 {
        assert_eq!(frame::read(&mut frames, bytes).unwrap().len(), bytes);
    }
    assert_eq!(frame::read(&mut frames, bytes).unwrap(), first);
    assert!(frames.is_empty());
}

/// One order and one file for the helper of the chat, and everything it says.
fn chat_helper(order: &serde_json::Value, file: &[u8]) -> (bool, Vec<u8>) {
    use std::io::Write as _;
    use std::process::Stdio;

    let mut command = Command::new(env!("CARGO_BIN_EXE_baylee-client"));
    command
        .arg(baylee_client::social::PICTURE_FLAG)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", root);
    }
    let mut child = command.spawn().expect("a helper");
    {
        let mut input = child.stdin.take().unwrap();
        for part in [order.to_string().as_bytes(), file] {
            let length = u32::try_from(part.len()).unwrap();
            input.write_all(&length.to_be_bytes()).unwrap();
            input.write_all(part).unwrap();
        }
    }
    let result = child.wait_with_output().unwrap();
    (result.status.success(), result.stdout)
}

/// The unit tests run the same reader on a thread. Here the executable has to
/// take its own flag, which its list of arguments once did not know.
#[test]
fn the_client_makes_a_chat_picture_in_a_child_of_its_own() {
    let size = (96, 64);
    let drawn = image::RgbaImage::from_fn(size.0, size.1, |x, y| {
        let [x, y] = [x, y].map(|n| u8::try_from(n * 2).unwrap());
        image::Rgba([x, y, 120, 255])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    drawn.write_to(&mut png, image::ImageFormat::Png).unwrap();

    let order = serde_json::json!({ "Make": {
        "cut": { "x": 0, "y": 0, "w": size.0, "h": size.1, "turns": 0 },
        "limit": 1 << 20,
    }});
    let (ended_well, said) = chat_helper(&order, png.get_ref());
    assert!(ended_well);
    // Hundredths of the work, the mark of a finished picture, its small
    // preview and the file behind its length.
    let done = said
        .iter()
        .position(|byte| *byte == 200)
        .expect("a picture");
    assert!(said[..done].iter().all(|percent| *percent <= 100));
    let file = &said[done + 1 + 36..];
    let (length, file) = file.split_first_chunk::<4>().unwrap();
    assert_eq!(u32::from_be_bytes(*length) as usize, file.len());
    baylee_avif::picture::file::Picture::ours(file, size, 1, 0).expect("a picture of ours");
}

#[test]
fn the_chat_s_helper_refuses_what_is_no_picture() {
    let (ended_well, said) = chat_helper(&serde_json::json!("Open"), b"<svg onload='x'/>");
    assert!(!ended_well);
    assert!(said.is_empty());
}
