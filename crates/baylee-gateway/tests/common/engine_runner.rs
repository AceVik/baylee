use super::*;

/// One engine, for one game, over the real engine link.
///
/// No decision clock: a test that wants a seat to run out of time can say so
/// itself, and a clock running under every other test would only add a way for
/// them to fail on a slow machine. `seed`, where given, replaces the one in
/// the game's preset before the engine reads it.
pub(super) async fn run_engine(
    start: v1::StartEngine,
    presets: tokio::sync::mpsc::UnboundedSender<baylee_core::preset::GamePreset>,
    probe: ProbeEnd,
    seed: Option<u64>,
) {
    use baylee_engine::engine::{DetectLoops, NoLoopDetection};
    use baylee_protocol::execution::{Identity, Variant};
    let selected = Identity::from_metadata(&start.execution).expect("valid reservation");
    assert_eq!(
        selected,
        execution(selected.variant),
        "only installed artifacts"
    );
    match selected.variant {
        Variant::Standard => {
            Box::pin(run_typed::<NoLoopDetection>(start, presets, probe, seed)).await;
        }
        Variant::StandardLoops => {
            Box::pin(run_typed::<DetectLoops>(start, presets, probe, seed)).await;
        }
        Variant::Tower => panic!("the fixture has no Tower pack installed"),
    }
}

#[allow(clippy::too_many_lines)] // the engine's loop: one arm a thing that wakes it
async fn run_typed<D: baylee_engine::engine::LoopDetection>(
    start: v1::StartEngine,
    presets: tokio::sync::mpsc::UnboundedSender<baylee_core::preset::GamePreset>,
    probe: ProbeEnd,
    seed: Option<u64>,
) {
    let Some(mut ws) = dial(&start.gateway_url).await else {
        return;
    };
    send(
        &mut ws,
        &Envelope {
            msg: Some(v1::envelope::Msg::EngineHello(v1::EngineHello {
                execution: start.execution.clone(),
                game_id: start.game_id.clone(),
                token: start.engine_token.clone(),
                protocol_version: baylee_protocol::PROTOCOL_VERSION,
                pid: 0,
                build: baylee_build::short().to_owned(),
                link: probe.link,
            })),
        },
    )
    .await;
    let mut runner = EngineRunner::<D>::default();
    let mut public = baylee_engine_server::Progress::default();
    let mut armed = baylee_engine_server::Armed::default();
    let measured_from = tokio::time::Instant::now();
    loop {
        let delay = runner
            .entrance_deadline()
            .map(|at| std::time::Duration::from_millis(at.saturating_sub(wall_ms())));
        let now = tokio::time::Instant::now();
        if probe.clocked {
            armed.sync(&runner.clocks(), |clock| {
                now + std::time::Duration::from_secs(u64::from(clock.secs))
            });
        }
        let next = armed.next();
        // The record's own bound, as `baylee-engine-server` keeps it, for an
        // agent that asks for it (`attach_agent_recording`).
        let record_due = probe
            .recording
            .then(|| runner.record_deadline())
            .flatten()
            .map(|at| std::time::Duration::from_millis(at.saturating_sub(wall_ms())));
        let out = tokio::select! {
            () = async {
                if let Some(at) = public.due() { tokio::time::sleep_until(at).await; }
                else { std::future::pending::<()>().await; }
            } => {
                if let Some(frame) = public.update(&runner) {
                    send(&mut ws, &frame).await;
                }
                continue;
            }
            () = async {
                match record_due {
                    Some(due) => tokio::time::sleep(due).await,
                    None => std::future::pending::<()>().await,
                }
            } => {
                runner.measure_until(u64::try_from(measured_from.elapsed().as_millis()).unwrap());
                runner.tell_time(wall_ms());
                runner.flush_record_due()
            }
            () = async {
                match next {
                    Some((_, at)) => tokio::time::sleep_until(at).await,
                    None => std::future::pending::<()>().await,
                }
            } => {
                let Some((clock, _)) = next else { continue };
                armed.fired(clock);
                runner.measure_until(u64::try_from(measured_from.elapsed().as_millis()).unwrap());
                runner.tell_time(wall_ms());
                runner.timeout(clock)
            }
            () = async {
                if let Some(delay) = delay { tokio::time::sleep(delay).await; }
                else { std::future::pending::<()>().await; }
            } => {
                runner.measure_until(u64::try_from(measured_from.elapsed().as_millis()).unwrap());
                runner.tell_time(wall_ms());
                runner.finish_entrance()
            }
            msg = next_msg(&mut ws) => {
                runner.measure_until(u64::try_from(measured_from.elapsed().as_millis()).unwrap());
                let Some(mut msg) = msg else { break };
                if matches!(&msg, v1::envelope::Msg::SeatFrame(_)) {
                    probe.seat_frames.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                }
                // A replay job, as `baylee-engine-server` runs one: the
                // tape's pieces, then the socket closes.
                if let v1::envelope::Msg::ProjectRecord(order) = msg {
                    project::<D>(&mut ws, order, &probe).await;
                    break;
                }
                if let v1::envelope::Msg::FlushRecord(_) = &msg {
                    probe.flushes.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    if probe.mute.load(std::sync::atomic::Ordering::SeqCst) {
                        continue;
                    }
                }
                if let (Some(seed), v1::envelope::Msg::GameSetup(setup)) = (seed, &mut msg) {
                    let mut preset: baylee_core::preset::GamePreset =
                        serde_json::from_slice(&setup.preset_json).expect("the gateway's preset");
                    preset.seed = seed;
                    setup.preset_json = serde_json::to_vec(&preset).expect("a preset");
                }
                if let v1::envelope::Msg::GameSetup(setup) = &msg
                    && let Ok(preset) = serde_json::from_slice(&setup.preset_json) {
                    let _ = presets.send(preset);
                }
                runner.tell_time(wall_ms());
                runner.handle(Envelope { msg: Some(msg) }, &[])
            }
        };
        // The way out of `baylee-engine-server`'s own loop; before link 3 it had
        // nothing for an administrator.
        let _ = if probe.link >= 3 {
            baylee_engine_server::deliver(&mut ws, &mut runner, &mut public, &out).await
        } else {
            baylee_engine_server::send_batch(&mut ws, &out).await
        };
        runner.wait_from(u64::try_from(measured_from.elapsed().as_millis()).unwrap());
        // After the frames went out: a test that reads the hash and then
        // asks the gateway something is asking about a game whose every
        // answer is already on the wire.
        probe.hash.send_replace(
            runner
                .session()
                .map(baylee_gamehost::Session::snapshot_hash),
        );
        if runner.finished() {
            break;
        }
    }
}

fn wall_ms() -> u64 {
    u64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap()
}

/// A replay job, as `baylee-engine-server` runs one: the tape's pieces on
/// the engine link. A muted probe's engine never answers (the `504` test).
async fn project<D: baylee_engine::engine::LoopDetection>(
    ws: &mut Socket,
    order: v1::ProjectRecord,
    probe: &ProbeEnd,
) {
    if probe.mute.load(std::sync::atomic::Ordering::SeqCst) {
        std::future::pending::<()>().await;
    }
    let pieces = tokio::task::spawn_blocking(move || {
        let mut pieces = Vec::new();
        baylee_engine_server::projection::with_detection::<D>(
            &order,
            baylee_build::short(),
            &mut |piece| {
                pieces.push(piece);
            },
        );
        pieces
    })
    .await
    .expect("the projection runs");
    for piece in pieces {
        send(
            ws,
            &Envelope {
                msg: Some(v1::envelope::Msg::TapeChunk(piece)),
            },
        )
        .await;
    }
}
