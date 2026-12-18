use super::*;

// The existing synthetic portrait fixture, six frames with unequal timing.
const MOVING: &[u8] = include_bytes!("../../tests/data/picture-moving.avif");

#[test]
fn odd_plane_edges_alpha_and_colour_tags_survive_the_pipe_exactly() {
    use baylee_avif::{Frame as Pixels, Matrix};
    let mut received = Pixels::default();
    for alpha in [true, false] {
        let layout = Layout::new(3, 5, alpha).unwrap();
        for matrix in [Matrix::Bt601, Matrix::Bt709] {
            for full_range in [false, true] {
                let expected = Pixels {
                    width: 3,
                    height: 5,
                    matrix,
                    full_range,
                    y: (0..15).collect(),
                    u: (100..106).collect(),
                    v: (151..157).collect(),
                    alpha: alpha.then(|| (230..245).collect()),
                };
                let mut wire = Vec::new();
                layout.write(&mut wire, &expected).unwrap();
                assert_eq!(wire.len(), 5 + 15 + 2 * 6 + usize::from(alpha) * 15);
                for cut in 0..wire.len() {
                    assert!(layout.read(&mut &wire[..cut], &mut received).is_err());
                }
                let other = Layout::new(3, 5, !alpha).unwrap();
                assert!(other.write(&mut Vec::new(), &expected).is_err());
                assert!(other.read(&mut wire.as_slice(), &mut received).is_err());
                let mut reader = wire.as_slice();
                layout.read(&mut reader, &mut received).unwrap();
                assert!(reader.is_empty());
                assert_eq!(received, expected);
                let packed = Frame::for_gpu(&expected);
                let info = packed.packed.unwrap();
                assert!(info.matches(3, 5, packed.data.len()));
                assert!(!info.matches(5, 3, packed.data.len()));
                assert_eq!(info.matrix, matrix);
                assert_eq!(info.full_range, full_range);
                assert_eq!(info.alpha(), alpha);
                assert_eq!(packed.data.as_slice(), &wire[5..]);
            }
        }
    }
}

#[test]
fn a_finished_upload_returns_at_most_one_buffer_and_never_waits() {
    let (recycle, spare) = mpsc::sync_channel(1);
    let frame = || Frame {
        data: vec![7; 256],
        packed: None,
        duration: MIN_HOLD,
        recycle: recycle.clone(),
    };
    let first = frame();
    let pixels = first.data.as_ptr();
    drop(first);
    drop(frame());
    let reused = spare.try_recv().unwrap();
    assert_eq!(reused.as_ptr(), pixels);
    assert!(matches!(spare.try_recv(), Err(mpsc::TryRecvError::Empty)));
    drop(spare);
    drop(frame());
}

#[test]
fn parent_accepts_only_the_posters_geometry_and_owns_the_clock() {
    fn resource_safe<T: Send + Sync>() {}
    resource_safe::<Stream>();
    let plan = inspect(MOVING, 256, 256).unwrap();
    assert_eq!(plan.layout, Layout::new(256, 256, false).unwrap());
    assert_eq!(
        plan.durations,
        [100, 200, 300, 400, 500, 100].map(Duration::from_millis)
    );
    assert!(inspect(MOVING, 128, 512).is_none());
    assert!(inspect(MOVING, 257, 256).is_none());
    assert!(inspect(b"broken", 256, 256).is_none());
    assert!(Layout::new(2000, 1000, true).is_some());
    assert!(Layout::new(2001, 1000, false).is_none());
    assert!(Layout::new(2049, 1, false).is_none());
    assert!(Layout::new(1, 0, false).is_none());
    assert!(Layout::new(u32::MAX, u32::MAX, false).is_none());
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
    assert_eq!(cursor.advance(&timing, Duration::ZERO, Duration::ZERO), 1);
    assert_eq!(cursor.index, 1);
    assert_eq!(
        cursor.advance(&timing, Duration::from_millis(330), Duration::ZERO),
        2
    );
    assert_eq!(cursor.index, 0);
    assert_eq!(cursor.due, Duration::from_millis(600));
    let after_stall = Duration::from_secs(30);
    assert_eq!(
        cursor.advance(&timing, after_stall, Duration::ZERO),
        MAX_ADVANCE
    );
    assert_eq!(cursor.advance(&timing, after_stall, Duration::ZERO), 1);
}

#[test]
fn a_saturated_decoder_does_not_accumulate_extra_work() {
    let timing = [MIN_HOLD; 6];
    let mut cursor = Cursor::default();
    let mut now = Duration::ZERO;
    for i in 1..=12 {
        now += 3 * MIN_HOLD;
        assert_eq!(cursor.advance(&timing, now, 3 * MIN_HOLD), NEXT);
        assert_eq!(cursor.index, i % timing.len());
        assert_eq!(cursor.due, now);
    }
    // When only the consumer is late, catch-up is useful again.
    assert_eq!(cursor.advance(&timing, now + 2 * MIN_HOLD, MIN_HOLD / 2), 3);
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
        let layout = Layout::new(256, 256, false).unwrap();
        let mut pixels = baylee_avif::Frame::default();
        let mut last = Vec::new();
        for _ in commands {
            layout.read(&mut reader, &mut pixels).unwrap();
        }
        pixels.to_rgba(&mut last);
        assert!(reader.is_empty());
        last
    }
    let direct = decode(&[NEXT; 8]);
    let skipped = decode(&[3, 5]);
    assert_eq!(direct.len(), 256 * 256 * 4);
    assert_eq!(direct.len(), skipped.len());
    let pairs = direct
        .as_chunks::<4>()
        .0
        .iter()
        .zip(skipped.as_chunks::<4>().0);
    for (i, (a, b)) in pairs.enumerate() {
        assert_eq!(a, b, "pixel {i}");
    }
}

#[test]
fn the_parent_refuses_short_long_and_truncated_frames() {
    let plan = Plan {
        layout: Layout::new(1, 1, false).unwrap(),
        durations: vec![Duration::from_millis(100)],
    };
    for data in [
        &[0, 0, 0, 3, 0, 0, 0][..],
        &[0, 0, 0, 5, 0, 0, 0, 0, 0],
        &[0, 0, 0, 4, 0],
        &[0, 0, 0, 4, 4, 1, 2, 3],
        &[255, 255, 255, 255, 0],
    ] {
        for enabled in [false, true] {
            let (send, received) = mpsc::sync_channel(1);
            let (signal, _events) = mpsc::channel();
            let mut output = data;
            assert!(
                pump(
                    &mut Vec::new(),
                    &mut output,
                    &plan,
                    &send,
                    &Cancel(signal),
                    &AtomicBool::new(enabled)
                )
                .is_err()
            );
            assert!(received.try_recv().is_err());
        }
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
    let enabled = Arc::new(AtomicBool::new(true));
    let gpu = enabled.clone();
    let mut stream = Stream {
        frames: Mutex::new(frames),
        _cancel: Cancel(signal.clone()),
    };
    let worker = thread::spawn(move || {
        let plan = Plan {
            layout: Layout::new(1, 1, false).unwrap(),
            durations: vec![Duration::from_millis(50)],
        };
        let mut commands = Vec::new();
        let mut output = Vec::new();
        for id in 1..=3 {
            // Full-range neutral chroma gives exactly this grey.
            frame::write(&mut output, &[2, id, 128, 128], 4).unwrap();
        }
        pump(
            &mut commands,
            &mut output.as_slice(),
            &plan,
            &send,
            &Cancel(signal),
            &gpu,
        )
        .unwrap();
        commands
    });
    assert!(matches!(events.recv_timeout(DEADLINE), Ok(Phase::Waiting)));
    // Simulate renderer loss after the first frame was read. The next read
    // must switch representations without reopening or rewinding the child.
    enabled.store(false, Ordering::Relaxed);
    let start = std::time::Instant::now();
    let first = loop {
        match stream.try_recv() {
            Ok(frame) => break frame,
            Err(mpsc::TryRecvError::Empty) if start.elapsed() < DEADLINE => thread::yield_now(),
            Err(error) => panic!("missing first frame: {error}"),
        }
    };
    assert_eq!(first.data, [1, 128, 128]);
    assert!(first.packed.is_some());
    assert_eq!(first.duration, Duration::from_millis(50));
    assert!(matches!(events.recv_timeout(DEADLINE), Ok(Phase::Reading)));
    assert!(matches!(events.recv_timeout(DEADLINE), Ok(Phase::Waiting)));
    let second = stream
        .frames
        .get_mut()
        .unwrap()
        .recv_timeout(DEADLINE)
        .unwrap();
    assert_eq!(second.data, [2, 2, 2, 255]);
    assert!(second.packed.is_none());
    assert!(matches!(events.recv_timeout(DEADLINE), Ok(Phase::Reading)));
    assert!(matches!(events.recv_timeout(DEADLINE), Ok(Phase::Waiting)));
    drop(stream);
    assert!(matches!(events.recv_timeout(DEADLINE), Ok(Phase::Stop)));
    let commands = worker.join().unwrap();
    assert_eq!(commands.len(), 3);
    assert_eq!(&commands[..2], &[NEXT, NEXT]);
}
