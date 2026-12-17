//! Animated portraits and cosmetics decoded by the real client executable
//! started as a decoder. The parent bounds the file and reads the frames.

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
