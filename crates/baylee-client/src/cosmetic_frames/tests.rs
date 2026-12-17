use super::*;

// The existing synthetic portrait fixture, six frames with unequal timing.
const MOVING: &[u8] = include_bytes!("../../tests/data/picture-moving.avif");

#[test]
fn parent_accepts_only_the_posters_geometry_and_owns_the_clock() {
    fn resource_safe<T: Send + Sync>() {}
    resource_safe::<Stream>();
    let plan = inspect(MOVING, 256, 256).unwrap();
    assert_eq!(plan.bytes, 256 * 256 * 4);
    assert_eq!(
        plan.durations,
        [100, 200, 300, 400, 500, 100].map(Duration::from_millis)
    );
    assert!(inspect(MOVING, 128, 512).is_none());
    assert!(inspect(MOVING, 257, 256).is_none());
    assert!(inspect(b"broken", 256, 256).is_none());
    assert_eq!(rgba_len(2000, 1000), Some(8_000_000));
    assert!(rgba_len(2001, 1000).is_none());
    assert!(rgba_len(2049, 1).is_none());
    assert!(rgba_len(1, 0).is_none());
    assert!(rgba_len(u32::MAX, u32::MAX).is_none());
}

#[test]
fn child_outputs_nothing_without_demand_and_rejects_bad_commands_or_input() {
    let mut input = Vec::new();
    frame::write(&mut input, MOVING, Bounds::COSMETIC.max_bytes).unwrap();
    let mut output = Vec::new();
    serve(&mut input.as_slice(), &mut output).unwrap();
    assert!(output.is_empty());
    input.push(MAX_ADVANCE + 1);
    assert!(serve(&mut input.as_slice(), &mut output).is_err());
    assert!(serve(&mut [0xff; 4].as_slice(), &mut output).is_err());
    assert!(serve(&mut &input[..64], &mut output).is_err());
    assert!(output.is_empty());
}

#[test]
fn variable_duration_playback_skips_late_frames_without_unbounded_catchup() {
    let timing = [100, 200, 300].map(Duration::from_millis);
    let mut cursor = Cursor::default();
    assert_eq!(cursor.advance(&timing, Duration::ZERO), 1);
    assert_eq!(cursor.index, 1);
    assert_eq!(cursor.advance(&timing, Duration::from_millis(330)), 2);
    assert_eq!(cursor.index, 0);
    assert_eq!(cursor.due, Duration::from_millis(600));
    let after_stall = Duration::from_secs(30);
    assert_eq!(cursor.advance(&timing, after_stall), MAX_ADVANCE);
    assert_eq!(cursor.advance(&timing, after_stall), 1);
}

#[test]
fn skipping_reference_frames_keeps_the_same_decoded_pixels() {
    fn decode(commands: &[u8]) -> Vec<u8> {
        let mut input = Vec::new();
        frame::write(&mut input, MOVING, Bounds::COSMETIC.max_bytes).unwrap();
        input.extend_from_slice(commands);
        let mut output = Vec::new();
        serve(&mut input.as_slice(), &mut output).unwrap();
        let mut reader = output.as_slice();
        let mut last = Vec::new();
        for _ in commands {
            last = frame::read(&mut reader, 256 * 256 * 4).unwrap();
        }
        assert!(reader.is_empty());
        last
    }
    let direct = decode(&[NEXT; 8]);
    assert!(direct == decode(&[3, 5]));
}

#[test]
fn the_parent_refuses_short_long_and_truncated_frames() {
    let plan = Plan {
        bytes: 4,
        durations: vec![Duration::from_millis(100)],
    };
    for data in [&[0, 0, 0, 3, 0, 0, 0][..], &[0, 0, 0, 5], &[0, 0, 0, 4, 0]] {
        let (send, received) = mpsc::sync_channel(1);
        let (signal, _events) = mpsc::channel();
        let mut output = data;
        assert!(pump(&mut Vec::new(), &mut output, &plan, &send, &Cancel(signal)).is_err());
        assert!(received.try_recv().is_err());
    }
}

#[test]
fn watchdog_allows_a_paused_stream_but_ends_a_hung_read_or_a_cancelled_stream() {
    for next in [Phase::Reading, Phase::Stop] {
        let (signal, events) = mpsc::channel();
        let (end, ended) = mpsc::channel();
        signal.send(Phase::Waiting).unwrap();
        let worker = thread::spawn(move || {
            watch(events, Duration::from_millis(20));
            end.send(()).unwrap();
        });
        assert_eq!(
            ended.recv_timeout(Duration::from_millis(80)),
            Err(mpsc::RecvTimeoutError::Timeout)
        );
        signal.send(next).unwrap();
        ended.recv_timeout(DEADLINE).expect("watchdog stopped");
        worker.join().unwrap();
    }
}

#[test]
fn a_waiting_frame_stops_decoding_until_it_is_consumed_or_dropped() {
    let (send, frames) = mpsc::sync_channel(0);
    let (signal, events) = mpsc::channel();
    let mut stream = Stream {
        frames: Mutex::new(frames),
        _cancel: Cancel(signal.clone()),
    };
    let worker = thread::spawn(move || {
        let plan = Plan {
            bytes: 4,
            durations: vec![Duration::from_millis(50)],
        };
        let mut commands = Vec::new();
        let mut output = Vec::new();
        for id in 1..=3 {
            frame::write(&mut output, &[id; 4], 4).unwrap();
        }
        pump(
            &mut commands,
            &mut output.as_slice(),
            &plan,
            &send,
            &Cancel(signal),
        )
        .unwrap();
        commands
    });
    assert!(matches!(events.recv_timeout(DEADLINE), Ok(Phase::Waiting)));
    let start = std::time::Instant::now();
    let first = loop {
        match stream.try_recv() {
            Ok(frame) => break frame,
            Err(mpsc::TryRecvError::Empty) if start.elapsed() < DEADLINE => thread::yield_now(),
            Err(error) => panic!("missing first frame: {error}"),
        }
    };
    assert_eq!(first.rgba, [1; 4]);
    assert_eq!(first.duration, Duration::from_millis(50));
    assert!(matches!(events.recv_timeout(DEADLINE), Ok(Phase::Reading)));
    assert!(matches!(events.recv_timeout(DEADLINE), Ok(Phase::Waiting)));
    drop(stream);
    assert!(matches!(events.recv_timeout(DEADLINE), Ok(Phase::Stop)));
    assert_eq!(worker.join().unwrap(), [NEXT, NEXT]);
}
