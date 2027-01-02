//! No encoder is open when the process ends.
//!
//! NVIDIA's driver waits for its own threads then, and it does so for good
//! while an encoder is open or just closes. So before the process is given
//! back, every call is told to end, and waited for until its encoders are
//! closed.
#![allow(unsafe_code)]

use std::{
    ffi::c_int,
    sync::{Condvar, Mutex, MutexGuard, PoisonError, Weak},
    time::Duration,
};

use super::Shared;
use crate::{
    Codec, Size,
    encode::Refused,
    live::{Aim, Coder, How, Made},
};

// SAFETY: name, argument and answer are those of the C standard. Calling it is
// safe: it keeps a function that lives as long as the program, and refuses one
// that is too many.
unsafe extern "C" {
    /// Runs a function when the process ends, before all that were named
    /// earlier. The system's C library has it everywhere.
    safe fn atexit(run: extern "C" fn()) -> c_int;
}

/// A card that does not answer does not keep the process longer than this.
const PATIENCE: Duration = Duration::from_secs(5);

struct State {
    /// Encoders that are open, or opening.
    open: usize,
    calls: Vec<Weak<Shared>>,
    /// The process ends with [`leave`].
    told: bool,
    /// It does so now.
    over: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    open: 0,
    calls: Vec::new(),
    told: false,
    over: false,
});
static CLOSED: Condvar = Condvar::new();

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// From now on this call is told when the process ends.
pub(super) fn tell(call: Weak<Shared>) {
    let mut state = state();
    state.calls.retain(|call| call.strong_count() > 0);
    state.calls.push(call);
}

/// What the process does before it ends.
extern "C" fn leave() {
    let calls = {
        let mut state = state();
        state.over = true;
        std::mem::take(&mut state.calls)
    };
    for call in calls.iter().filter_map(Weak::upgrade) {
        call.state().end = true;
        call.wake.notify_one();
    }
    let _ = CLOSED.wait_timeout_while(state(), PATIENCE, |state| state.open > 0);
}

/// Counts an encoder for as long as it lives.
struct Open;

impl Open {
    fn begin() -> Option<Self> {
        let mut state = state();
        if state.over {
            return None;
        }
        state.open += 1;
        Some(Self)
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        state().open -= 1;
        CLOSED.notify_all();
    }
}

/// An encoder that the end of the process waits for. It closes before it is
/// no longer counted: that is the order of the two.
struct Counted {
    coder: Box<dyn Coder>,
    _open: Open,
}

/// Opens the hardware's encoder like [`open`](crate::live::open), and none
/// once the process ends.
pub(super) fn open(codec: Codec, aim: Aim) -> Result<Box<dyn Coder>, Refused> {
    let over = Refused {
        what: "an encoder at the end",
        code: 0,
    };
    let counted = Open::begin().ok_or(over)?;
    let coder = crate::live::open(codec, aim)?;
    // Only now, since what is named later runs earlier, and the drivers name
    // their own when they are loaded.
    if !std::mem::replace(&mut state().told, true) {
        atexit(leave);
    }
    Ok(Box::new(Counted {
        coder,
        _open: counted,
    }))
}

impl Coder for Counted {
    fn code(&mut self, nv12: &[u8], how: How, out: &mut Vec<u8>) -> Result<Made, Refused> {
        self.coder.code(nv12, how, out)
    }

    fn aim(&mut self, aim: Aim) -> Result<(), Refused> {
        self.coder.aim(aim)
    }

    fn keeps(&self) -> u8 {
        self.coder.keeps()
    }

    fn swift(&self, size: Size) -> bool {
        self.coder.swift(size)
    }
}

#[cfg(test)]
mod tests {
    use std::{
        process::Command,
        sync::mpsc::channel,
        thread::sleep,
        time::{Duration, Instant},
    };

    use crate::{
        Codec,
        live::{
            colours::Colours,
            send::{Lines, Seen, Sender, Wish},
        },
    };

    const HOW: &str = "BAYLEE_VIDEO_END";

    /// Leaves a call in the way that is asked for, as somebody does who closes
    /// the game.
    fn call(codec: Codec, how: &str) {
        let (wide, high) = (640, 384);
        let wall = vec![110; (wide * high) as usize];
        let lines = |bytes| Lines {
            bytes,
            stride: wide as usize,
        };
        let (out, packets) = channel();
        let sender = Sender::start(codec, 0, move |packet| {
            let _ = out.send(packet);
        });
        sender.wish(Some(Wish {
            side: wide,
            rate: 30,
            bits: 900_000,
        }));
        let push = |at: u64| {
            sender.push(&Seen {
                size: (wide, high),
                bright: lines(&wall),
                colour: lines(&wall[..wall.len() / 2]),
                colours: Colours::SENT,
                at: at * 33_333,
            })
        };
        for at in 0..5 {
            push(at);
            // Not every machine has an encoder.
            if packets.recv_timeout(Duration::from_secs(20)).is_err() {
                return;
            }
        }
        match how {
            "open" => std::mem::forget(sender),
            "at work" => {
                push(6);
                std::mem::forget(sender);
            }
            _ => drop(sender),
        }
    }

    #[test]
    fn the_process_ends_whatever_a_call_does() {
        if let Ok(how) = std::env::var(HOW) {
            let (codec, how) = how.split_once(' ').unwrap();
            let codec = match codec {
                "av1" => Codec::Av1,
                "h265" => Codec::H265,
                _ => Codec::H264,
            };
            return call(codec, how);
        }
        for codec in ["av1", "h265", "h264"] {
            for how in ["open", "at work", "closing"] {
                let mut process = Command::new(std::env::current_exe().unwrap())
                    .args([
                        "live::send::end::tests::the_process_ends_whatever_a_call_does",
                        "--exact",
                    ])
                    .env_remove("LD_LIBRARY_PATH")
                    .env(HOW, format!("{codec} {how}"))
                    .spawn()
                    .unwrap();
                let begun = Instant::now();
                let ended = loop {
                    if let Some(status) = process.try_wait().unwrap() {
                        break status.success();
                    }
                    if begun.elapsed() > Duration::from_secs(40) {
                        process.kill().unwrap();
                        process.wait().unwrap();
                        break false;
                    }
                    sleep(Duration::from_millis(10));
                };
                println!("{codec} {how}: {:?}", begun.elapsed());
                assert!(ended, "{codec} {how}");
            }
        }
    }
}
