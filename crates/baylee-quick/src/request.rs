use crate::Outcome;
// PLATFORM(android): only the native prompt workers need a channel.
#[cfg(any(target_os = "android", target_os = "macos", windows, test))]
use std::sync::mpsc;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{Receiver, TryRecvError},
};

/// A single-use reply. Cancellation never waits for the OS dialog to close.
#[must_use]
pub struct Request {
    reply: Option<Receiver<Outcome>>,
    stop: Arc<AtomicBool>,
    ready: Option<Outcome>,
}

impl Request {
    pub(crate) fn ready(outcome: Outcome) -> Self {
        Self {
            reply: None,
            stop: Arc::default(),
            ready: Some(outcome),
        }
    }

    // PLATFORM(android): native prompts may block while the system owns the screen.
    #[cfg(any(target_os = "android", target_os = "macos", windows, test))]
    pub(crate) fn start(work: impl FnOnce(&AtomicBool) -> Outcome + Send + 'static) -> Self {
        let (send, reply) = mpsc::channel();
        let stop = Arc::<AtomicBool>::default();
        let flag = stop.clone();
        let spawn = std::thread::Builder::new()
            .name("device-unlock".into())
            .spawn(move || {
                if !flag.load(Ordering::Acquire) {
                    let _ = send.send(work(&flag));
                }
            });
        if spawn.is_err() {
            return Self::ready(Outcome::Failed);
        }
        Self {
            reply: Some(reply),
            stop,
            ready: None,
        }
    }

    /// Take the terminal result once. Returns immediately, including while pending.
    pub fn poll(&mut self) -> Option<Outcome> {
        if let Some(reply) = &self.reply {
            let outcome = match reply.try_recv() {
                Ok(value) => value,
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => Outcome::Failed,
            };
            self.reply = None;
            return Some(outcome);
        }
        self.ready.take()
    }

    /// Drop any unclaimed result, signal the worker and return Cancelled on the next poll.
    pub fn cancel(&mut self) {
        self.stop.store(true, Ordering::Release);
        if self.reply.take().is_some() || self.ready.is_some() {
            self.ready = Some(Outcome::Cancelled);
        }
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        self.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_cannot_wait_for_the_worker_or_publish_a_late_result() {
        let (send, receive) = mpsc::channel();
        let (start, started) = mpsc::channel();
        let (ack, cancelled) = mpsc::channel();
        let mut request = Request::start(move |flag| {
            start.send(()).unwrap();
            let _ = receive.recv();
            ack.send(flag.load(Ordering::Acquire)).unwrap();
            Outcome::Failed
        });
        started.recv().unwrap();
        assert!(request.poll().is_none());
        request.cancel();
        send.send(()).unwrap();
        assert!(cancelled.recv().unwrap());
        assert!(matches!(request.poll(), Some(Outcome::Cancelled)));
        assert!(request.poll().is_none());
    }
}
