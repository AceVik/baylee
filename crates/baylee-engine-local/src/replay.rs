//! Synchronous projection shared by the owned worker and explicit in-process callers.
use baylee_client_core::replay::{
    Builder, Header, Perspective, StopLine, StopReason, Tape, TapeMoment, Verify,
};
use baylee_core::preset::LoopPolicy;
use baylee_engine::engine::{DetectLoops, LoopDetection, NoLoopDetection};
use baylee_gamehost::RegistryLookup;
use baylee_gamehost::replay::{self as projection, Told};
use std::{
    ops::ControlFlow,
    sync::atomic::{AtomicBool, AtomicU8, Ordering},
};

/// Projects a record synchronously. The desktop UI sends a pipe request;
/// this seam remains for deterministic tests and experimental mobile hosts.
///
/// # Errors
/// A malformed record, unsupported policy or invalid projected payload.
pub fn project(
    record: &[u8],
    names: Vec<String>,
    mut header: Header,
    perspective: Perspective,
    verify: Verify,
    progress: &AtomicU8,
    cancel: &AtomicBool,
) -> Result<Tape, String> {
    let inputs = begun(record, &mut header)?;
    let mut tape = Builder::new(header).map_err(|e| e.to_string())?;
    let mut walk = walk(record, names, perspective, verify)?;
    loop {
        match step(&mut *walk, &mut tape, inputs, progress, cancel)? {
            ControlFlow::Continue(()) => {}
            ControlFlow::Break(stop) => return tape.stopped(stop).map_err(|e| e.to_string()),
        }
    }
}

/// [`project`] on a thread that has other work: it asks `pause` after every
/// moment, which waits when the others are due.
///
/// # Errors
/// As [`project`].
#[allow(clippy::too_many_arguments)] // `project`'s, and the pause
pub async fn project_beside(
    record: &[u8],
    names: Vec<String>,
    mut header: Header,
    perspective: Perspective,
    verify: Verify,
    progress: &AtomicU8,
    cancel: &AtomicBool,
    mut pause: impl AsyncFnMut(),
) -> Result<Tape, String> {
    let inputs = begun(record, &mut header)?;
    let mut tape = Builder::new(header).map_err(|e| e.to_string())?;
    let mut walk = walk(record, names, perspective, verify)?;
    loop {
        pause().await;
        match step(&mut *walk, &mut tape, inputs, progress, cancel)? {
            ControlFlow::Continue(()) => {}
            ControlFlow::Break(stop) => return tape.stopped(stop).map_err(|e| e.to_string()),
        }
    }
}

/// Writes the recording build into `header`; how many inputs there are.
fn begun(record: &[u8], header: &mut Header) -> Result<u64, String> {
    let summary = projection::summary(record).map_err(|e| format!("{e:?}"))?;
    header.recorded_by = summary.build;
    Ok(summary.inputs.max(1))
}

/// One moment onto the tape, or how the projection ended.
fn step(
    walk: &mut dyn Walk,
    tape: &mut Builder,
    inputs: u64,
    progress: &AtomicU8,
    cancel: &AtomicBool,
) -> Result<ControlFlow<StopLine>, String> {
    let moment = match walk.go_on()? {
        Told::Moment(moment) => moment,
        Told::Done(made) => return Ok(ControlFlow::Break(stopped(&made))),
    };
    if let Some(n) = moment.input {
        progress.store(percent(n, inputs), Ordering::Relaxed);
    }
    tape.moment(&on_tape(moment)).map_err(|e| e.to_string())?;
    Ok(if cancel.load(Ordering::Relaxed) {
        ControlFlow::Break(stopped(&walk.cancelled()))
    } else {
        ControlFlow::Continue(())
    })
}

/// Emits complete tape lines in the child. No kept files are read or written.
///
/// # Errors
/// Returns a projection, encoding, or output-pipe error.
pub fn stream(
    record: &[u8],
    names: Vec<String>,
    mut header: Header,
    verify_note: bool,
    mut emit: impl FnMut(Vec<u8>, u8, bool) -> Result<(), String>,
) -> Result<(), String> {
    use baylee_protocol::tape::{self, Line};
    let summary = projection::summary(record).map_err(|e| format!("{e:?}"))?;
    header.recorded_by = summary.build;
    let perspective = baylee_client_core::replay::perspective_of(&header);
    let mut line = Vec::new();
    tape::write_line(&mut line, &Line::Header(header));
    let mut total = line.len();
    emit(line, 0, false)?;
    let mut failure = None;
    let mut progress = 0;
    let stop = execute(
        record,
        names,
        perspective,
        if verify_note {
            Verify::Note
        } else {
            Verify::Stop
        },
        |moment| {
            if let Some(n) = moment.input {
                progress = percent(n, summary.inputs.max(1));
            }
            let result = baylee_client_core::replay::tape::encode_moment(&moment)
                .map_err(|e| e.to_string())
                .and_then(|lines| {
                    total = total.saturating_add(lines.len());
                    if total > baylee_client_core::bugreport::MAX_INFLATED_BYTES {
                        return Err("the local replay exceeds its size limit".into());
                    }
                    emit(lines, progress, false)
                });
            match result {
                Ok(()) => ControlFlow::Continue(()),
                Err(why) => {
                    failure = Some(why);
                    ControlFlow::Break(())
                }
            }
        },
    )?;
    if let Some(why) = failure {
        return Err(why);
    }
    let mut line = Vec::new();
    tape::write_line(&mut line, &Line::Stop(stop));
    emit(line, 100, true)
}

fn percent(n: u64, inputs: u64) -> u8 {
    (n.saturating_add(1).saturating_mul(100) / inputs).min(100) as u8
}

fn execute(
    record: &[u8],
    names: Vec<String>,
    perspective: Perspective,
    verify: Verify,
    mut emit: impl FnMut(TapeMoment) -> ControlFlow<()>,
) -> Result<StopLine, String> {
    let mut walk = walk(record, names, perspective, verify)?;
    loop {
        match walk.go_on()? {
            Told::Done(made) => return Ok(stopped(&made)),
            Told::Moment(moment) => {
                if emit(on_tape(moment)).is_break() {
                    return Ok(stopped(&walk.cancelled()));
                }
            }
        }
    }
}

/// A projection under way, whichever loop capability the record needs.
trait Walk {
    fn go_on(&mut self) -> Result<Told, String>;
    fn cancelled(&self) -> projection::Projection;
}

impl<D: LoopDetection> Walk for projection::Steps<'_, D, RegistryLookup> {
    fn go_on(&mut self) -> Result<Told, String> {
        Self::go_on(self).map_err(|e| format!("{e:?}"))
    }

    fn cancelled(&self) -> projection::Projection {
        Self::cancelled(self)
    }
}

fn walk(
    record: &[u8],
    names: Vec<String>,
    perspective: Perspective,
    verify: Verify,
) -> Result<Box<dyn Walk + '_>, String> {
    fn begin<D: LoopDetection + 'static>(
        record: &[u8],
        names: Vec<String>,
        perspective: projection::Perspective,
        verify: projection::Verify,
    ) -> Result<Box<dyn Walk + '_>, String> {
        let steps = projection::steps::<D, RegistryLookup>(record, names, perspective, verify)
            .map_err(|e| format!("{e:?}"))?;
        Ok(Box::new(steps))
    }
    let perspective = match perspective {
        Perspective::Seat(seat) => projection::Perspective::Seat(seat),
        Perspective::Public => projection::Perspective::Public,
        Perspective::AllHands(seat) => projection::Perspective::AllHands(seat),
    };
    let verify = match verify {
        Verify::Stop => projection::Verify::Stop,
        Verify::Note => projection::Verify::Note,
    };
    let policy = baylee_local_link::wire::recorded_preset(record)?
        .house_rules
        .loop_policy;
    match policy {
        LoopPolicy::Off => begin::<NoLoopDetection>(record, names, perspective, verify),
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => {
            begin::<DetectLoops>(record, names, perspective, verify)
        }
    }
}

fn on_tape(moment: projection::Moment) -> TapeMoment {
    TapeMoment {
        input: moment.input,
        at: moment.at,
        check: moment.check,
        frames: moment.frames,
    }
}

fn stopped(made: &projection::Projection) -> StopLine {
    StopLine {
        stop: match made.stop {
            projection::Stop::End => StopReason::End,
            projection::Stop::Cut => StopReason::Cut,
            projection::Stop::Diverged { .. } => StopReason::Diverged,
            projection::Stop::Refused { .. } => StopReason::Refused,
            projection::Stop::Cancelled => StopReason::Cancelled,
        },
        inputs: made.inputs,
        exact_to: made.exact_to,
        seen_to: made.seen_to,
        diverged: made.diverged,
    }
}
