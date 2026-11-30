//! The private helper owns all local rules and AI work. Its input reader keeps
//! observing owner death even while a rules operation does not return.
use baylee_cards_pool as _;
use baylee_core::{preset::LoopPolicy, wire};
use baylee_engine::engine::{DetectLoops, LoopDetection, NoLoopDetection};
use baylee_engine_local::session::LocalGame;
use baylee_local_link::wire::{
    Bootstrap, Contract, FRAME_LIMIT, INITIAL_LIMIT, Initial, Input, Output, RECORD_CHUNK, Reply,
};
use std::io::Write as _;
use std::{io, sync::mpsc};

fn main() -> std::process::ExitCode {
    if std::env::args_os().len() == 1 && run().is_ok() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}

fn run() -> Result<(), String> {
    // Refuse a mismatched executable before the owner sends a preset or kept game.
    let hello = baylee_worker::frame::read(
        &mut io::stdin().lock(),
        baylee_local_link::wire::HELLO_LIMIT,
    )
    .map_err(|_| "the local hello is missing")?;
    let expected: Contract = wire::decode(&hello).map_err(|_| "the local hello is invalid")?;
    let ours = expected.matching().ok_or("incompatible local engine")?;
    baylee_worker::frame::write(
        &mut io::stdout().lock(),
        &wire::encode(&Output::Hello(ours)),
        baylee_local_link::wire::HELLO_LIMIT,
    )
    .map_err(|_| "the local hello failed")?;
    io::stdout().flush().map_err(|_| "the local hello failed")?;
    let (initial_tx, initial_rx) = mpsc::sync_channel(1);
    let (input_tx, input_rx) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("baylee-local-owner".into())
        .spawn(move || {
            let mut stdin = io::stdin().lock();
            let Ok(bytes) = baylee_worker::frame::read(&mut stdin, INITIAL_LIMIT) else {
                std::process::exit(1);
            };
            let Ok(initial) = wire::decode::<Bootstrap>(&bytes) else {
                std::process::exit(1);
            };
            drop(bytes);
            if initial_tx.send(initial).is_err() {
                std::process::exit(1);
            }
            loop {
                let input = baylee_worker::frame::read(&mut stdin, FRAME_LIMIT)
                    .ok()
                    .and_then(|bytes| wire::decode::<Input>(&bytes).ok());
                // Only one operation can be in flight. Refuse flooding instead
                // of blocking this liveness reader behind an unresponsive engine.
                if input.is_none_or(|input| input_tx.try_send(input).is_err()) {
                    std::process::exit(1);
                }
            }
        })
        .map_err(|_| "the local input worker could not start")?;
    let initial = initial_rx
        .recv()
        .map_err(|_| "the local owner disappeared")?;
    let preset = initial.preset()?;
    if !expected.accepts(preset.house_rules.loop_policy)
        || usize::from(initial.seat.get()) >= preset.seats.len()
        || initial.names.len() != preset.seats.len()
    {
        return Err("the local engine contract differs from its owner".into());
    }
    let mut stdout = io::stdout().lock();
    if let Initial::Replay {
        record,
        header,
        verify_note,
    } = initial.initial
    {
        let header =
            serde_json::from_slice(&header).map_err(|_| "the local replay header is invalid")?;
        baylee_engine_local::replay::stream(
            &record,
            initial.names,
            header,
            verify_note,
            |lines, percent, done| {
                write(
                    &mut stdout,
                    &Output::Projection {
                        lines,
                        percent,
                        done,
                    },
                )
            },
        )?;
        // Keep the ownership pipe alive until the parent consumes the final
        // frame and reaps us. Early process exit must not overtake its result.
        let _ = input_rx.recv();
        return Ok(());
    }
    match preset.house_rules.loop_policy {
        LoopPolicy::Off => play::<NoLoopDetection>(initial, &preset, &input_rx, &mut stdout),
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => {
            play::<DetectLoops>(initial, &preset, &input_rx, &mut stdout)
        }
    }
}

fn play<D: LoopDetection>(
    initial: Bootstrap,
    preset: &baylee_core::preset::GamePreset,
    input: &mpsc::Receiver<Input>,
    writer: &mut impl io::Write,
) -> Result<(), String> {
    let mut host = match initial.initial {
        Initial::New { name, .. } => {
            let names: Vec<_> = initial.names.iter().map(String::as_str).collect();
            LocalGame::<D>::with_detection(preset, initial.seat, &names, name)
                .ok_or("the local game setup is not playable")?
        }
        Initial::Resume { record, name, hash } => {
            let host =
                LocalGame::<D>::resume_with_detection(record, &name, initial.seat, &initial.names)?;
            if host.hash() != hash {
                return Err("the rebuilt game differs from the restart".into());
            }
            host
        }
        Initial::Replay { .. } => return Err("a replay cannot start a local game".into()),
    };
    host.enable_search();
    let mut recorded = 0;
    loop {
        let messages = host.poll();
        let done = !host.busy();
        let record = host.record();
        // A large resumed tape is streamed in bounded pieces, never one giant
        // response allocation. Every byte is forwarded exactly once.
        for chunk in record[recorded..].chunks(RECORD_CHUNK) {
            write(
                writer,
                &Output::Progress(Reply {
                    messages: Vec::new(),
                    record: chunk.to_vec(),
                    resume: None,
                    done: false,
                }),
            )?;
        }
        recorded = record.len();
        write(
            writer,
            &Output::Progress(Reply {
                messages,
                record: Vec::new(),
                resume: done.then(|| host.resume_point()),
                done,
            }),
        )?;
        if done {
            match input.recv().map_err(|_| "the local owner disappeared")? {
                Input::Action(action) => host.submit(action),
                Input::SeatSetting(setting) => host.seat_setting(setting),
            }
        }
    }
}

fn write(writer: &mut impl io::Write, value: &Output) -> Result<(), String> {
    baylee_worker::frame::write(writer, &wire::encode(value), FRAME_LIMIT)
        .map_err(|_| "the local engine output pipe failed".into())
}
