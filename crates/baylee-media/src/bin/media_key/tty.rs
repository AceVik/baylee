//! Short-lived, hidden local terminal prompts. Never use buffered stdin for a seed.
#![allow(unsafe_code)]

use std::io::{self, IsTerminal, Write};
use std::mem::MaybeUninit;
use std::os::fd::{AsRawFd, RawFd};
use std::time::{Duration, Instant};
use zeroize::{Zeroize, Zeroizing};

type Answer = (Zeroizing<[u8; 64]>, usize);
const TERMINAL: &str = "Ein lokales Terminal mit verdeckter Eingabe ist erforderlich.";
const TIMEOUT: &str = "Zeit abgelaufen. Vorgang abgebrochen.";
const CANCEL: &str = "Vorgang abgebrochen.";

fn settings(fd: RawFd) -> Result<libc::termios, &'static str> {
    let mut value = MaybeUninit::uninit();
    // SAFETY: the aligned output is writable for one termios. Only success
    // initializes it. An invalid or non-terminal descriptor returns an error.
    unsafe {
        if libc::tcgetattr(fd, value.as_mut_ptr()) != 0 {
            return Err(TERMINAL);
        }
        Ok(value.assume_init())
    }
}

fn set(fd: RawFd, value: &libc::termios) -> Result<(), &'static str> {
    loop {
        // SAFETY: value stays live for this synchronous call. Flush all
        // queued input before the next prompt or re-enabling terminal echo.
        if unsafe { libc::tcsetattr(fd, libc::TCSAFLUSH, value) } == 0 {
            return Ok(());
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return Err(TERMINAL);
        }
    }
}

struct Hidden {
    fd: RawFd,
    saved: libc::termios,
    active: bool,
}

impl Hidden {
    fn enter(fd: RawFd) -> Result<Self, &'static str> {
        let saved = settings(fd)?;
        let mut hidden = saved;
        // Read Ctrl+C as data, so cancellation runs both cleanup guards.
        let disabled = libc::ECHO | libc::ECHONL | libc::ISIG | libc::ICANON | libc::IEXTEN;
        hidden.c_lflag &= !disabled;
        hidden.c_iflag &= !(libc::IXON | libc::IXOFF);
        hidden.c_cc[libc::VMIN] = 0;
        hidden.c_cc[libc::VTIME] = 0;
        let guard = Self {
            fd,
            saved,
            active: true,
        };
        set(fd, &hidden)?;
        if settings(fd)?.c_lflag & disabled != 0 {
            return Err(TERMINAL);
        }
        Ok(guard)
    }

    fn restore(&mut self) -> Result<(), &'static str> {
        if self.active {
            set(self.fd, &self.saved)?;
            self.active = false;
        }
        Ok(())
    }
}

impl Drop for Hidden {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

fn line(fd: RawFd, timeout: Duration) -> Result<Answer, &'static str> {
    let start = Instant::now();
    let mut input = Zeroizing::new([0; 64]);
    let mut len = 0;
    let mut byte = Zeroizing::new([0_u8]);
    let mut valid = true;
    let mut poll = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    loop {
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Err(TIMEOUT);
        }
        let millis = i32::try_from(remaining.as_millis())
            .unwrap_or(i32::MAX)
            .max(1);
        // SAFETY: one writable pollfd remains live until poll returns.
        let ready = unsafe { libc::poll(&raw mut poll, 1, millis) };
        if ready == 0 || start.elapsed() >= timeout {
            return Err(TIMEOUT);
        }
        if ready < 0 || poll.revents != libc::POLLIN {
            return Err(TERMINAL);
        }
        // SAFETY: byte owns exactly one writable byte, never retained by read.
        if unsafe { libc::read(fd, byte.as_mut_ptr().cast(), 1) } != 1 {
            return Err(TERMINAL);
        }
        match byte[0] {
            3 | 4 => return Err(CANCEL),
            b'\r' | b'\n' if valid => return Ok((input, len)),
            b'\r' | b'\n' => return Err("Ungültige oder zu lange Eingabe."),
            8 | 127 => {
                len = len.saturating_sub(1);
                input[len].zeroize();
            }
            21 => {
                len = 0;
                input.zeroize();
                valid = true;
            }
            32..=126 if len < input.len() => {
                input[len] = byte[0];
                len += 1;
            }
            // Keep echo suppressed through the rest of an invalid paste.
            _ => valid = false,
        }
    }
}

pub(super) fn read(prompt: &str, seconds: u32) -> Result<Answer, &'static str> {
    let input = io::stdin().lock();
    let mut output = io::stderr().lock();
    if !input.is_terminal() || !output.is_terminal() {
        return Err(TERMINAL);
    }
    let mut guard = Hidden::enter(input.as_raw_fd())?;
    writeln!(output, "{prompt}").map_err(|_| TERMINAL)?;
    output.flush().map_err(|_| TERMINAL)?;
    let result = line(input.as_raw_fd(), Duration::from_secs(u64::from(seconds)));
    guard.restore()?;
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::fd::{FromRawFd, OwnedFd};
    use std::os::unix::net::UnixStream;

    fn synthetic(data: &[u8]) -> Result<Answer, &'static str> {
        let (reader, mut writer) = UnixStream::pair().unwrap();
        writer.write_all(data).unwrap();
        line(reader.as_raw_fd(), Duration::from_secs(2))
    }

    #[test]
    fn edited_and_full_lines_are_bounded_and_invalid_pastes_fail() {
        let (text, len) = synthetic(b"xx\x15aZ\x7fb\r").unwrap();
        assert_eq!(&text[..len], b"ab");
        assert_eq!(synthetic(b"\n").unwrap().1, 0);
        let mut line = [b'1'; 66];
        line[65] = b'\n';
        assert!(synthetic(&line).is_err());
        assert_eq!(synthetic(&line[1..]).unwrap().1, 64);
        assert!(synthetic(b"bad\0\n").is_err());
    }

    #[test]
    fn cancel_eof_and_timeout_never_return_partial_input() {
        for key in [3, 4] {
            assert_eq!(synthetic(&[b'a', key]).err(), Some(CANCEL));
        }
        let (reader, writer) = UnixStream::pair().unwrap();
        assert!(Hidden::enter(reader.as_raw_fd()).is_err());
        assert_eq!(
            line(reader.as_raw_fd(), Duration::from_millis(5)).err(),
            Some(TIMEOUT)
        );
        drop(writer);
        assert!(line(reader.as_raw_fd(), Duration::from_secs(1)).is_err());
    }

    fn terminal_pair() -> (OwnedFd, OwnedFd) {
        use std::ptr::null_mut;
        let (mut master, mut slave) = (-1, -1);
        // SAFETY: two distinct writable descriptors, no terminal name or
        // settings requested. This allocates an isolated test-only pair.
        let status = unsafe {
            libc::openpty(
                &raw mut master,
                &raw mut slave,
                null_mut(),
                null_mut(),
                null_mut(),
            )
        };
        assert_eq!(status, 0, "{}", io::Error::last_os_error());
        // SAFETY: success transferred two distinct descriptors to us. Only
        // these owned wrappers will close them, also on a failed assertion.
        unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) }
    }

    #[test]
    fn private_pseudoterminal_never_echoes_and_restores_modes_after_cancel() {
        let (master, slave) = terminal_pair();
        let fd = slave.as_raw_fd();
        let mut original = settings(fd).unwrap();
        original.c_lflag |= libc::ECHO | libc::ECHONL | libc::ICANON | libc::ISIG;
        set(fd, &original).unwrap();
        let mut stream = std::fs::File::from(master);
        for (input, outcome) in [(&b"test\n"[..], None), (&b"test\x03"[..], Some(CANCEL))] {
            {
                let _guard = Hidden::enter(fd).unwrap();
                stream.write_all(input).unwrap();
                assert_eq!(line(fd, Duration::from_secs(1)).err(), outcome);
                assert_eq!(
                    line(stream.as_raw_fd(), Duration::from_millis(10)).err(),
                    Some(TIMEOUT)
                );
            }
            let after = settings(fd).unwrap();
            assert_eq!(after.c_lflag, original.c_lflag);
            assert_eq!(after.c_iflag, original.c_iflag);
            assert_eq!(after.c_cc, original.c_cc);
        }
    }
}
