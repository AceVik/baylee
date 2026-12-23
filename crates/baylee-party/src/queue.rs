//! What waits to be written to one peer, bounded in bytes.
//!
//! The party never waits for a peer: it puts a message here and goes on. A peer
//! that does not keep up is cut off, and costs at most the limit until then.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tokio::sync::Notify;

#[derive(Debug, Default)]
struct Waiting {
    messages: VecDeque<Message>,
    bytes: usize,
    ended: bool,
}

#[derive(Debug)]
struct Message {
    bytes: Vec<u8>,
    /// A later one of these makes this one worthless.
    newest: bool,
}

#[derive(Debug)]
struct Inner {
    waiting: Mutex<Waiting>,
    changed: Notify,
    /// Told once, when it ends.
    over: Notify,
    limit: usize,
}

/// Both ends of it. One task reads.
#[derive(Clone, Debug)]
pub(crate) struct Queue(Arc<Inner>);

impl Queue {
    pub fn new(limit: usize) -> Self {
        Self(Arc::new(Inner {
            waiting: Mutex::default(),
            changed: Notify::new(),
            over: Notify::new(),
            limit,
        }))
    }

    /// Adds a message. `false`: it did not fit, or the queue had ended; now it
    /// has, and nothing of it is written any more.
    pub fn put(&self, bytes: Vec<u8>) -> bool {
        self.add(bytes, false)
    }

    /// Adds a message that says everything an earlier one of its kind said.
    pub fn put_newest(&self, bytes: Vec<u8>) -> bool {
        self.add(bytes, true)
    }

    fn add(&self, bytes: Vec<u8>, newest: bool) -> bool {
        let mut waiting = self.waiting();
        if waiting.ended {
            return false;
        }
        if newest && let Some(at) = waiting.messages.iter().position(|one| one.newest) {
            let old = waiting.messages.remove(at);
            waiting.bytes -= old.map_or(0, |old| old.bytes.len());
        }
        let fits = waiting.bytes + bytes.len() <= self.0.limit;
        if fits {
            waiting.bytes += bytes.len();
            waiting.messages.push_back(Message { bytes, newest });
        } else {
            *waiting = Waiting {
                ended: true,
                ..Waiting::default()
            };
        }
        drop(waiting);
        self.0.changed.notify_one();
        if !fits {
            self.0.over.notify_one();
        }
        fits
    }

    /// Nothing more comes; what waits is still written.
    pub fn finish(&self) {
        self.waiting().ended = true;
        self.0.changed.notify_one();
        self.0.over.notify_one();
    }

    /// Waits until nothing more comes, which whoever is stuck writing does not
    /// notice. One task waits.
    pub async fn ended(&self) {
        while !self.waiting().ended {
            self.0.over.notified().await;
        }
    }

    /// The next message; `None` when the queue has ended. Safe to cancel.
    pub async fn next(&self) -> Option<Vec<u8>> {
        loop {
            {
                let mut waiting = self.waiting();
                if let Some(message) = waiting.messages.pop_front() {
                    waiting.bytes -= message.bytes.len();
                    return Some(message.bytes);
                }
                if waiting.ended {
                    return None;
                }
            }
            self.0.changed.notified().await;
        }
    }

    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        self.0
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_the_newest_of_its_kind_waits_and_the_rest_keeps_its_order() {
        let queue = Queue::new(100);
        assert!(queue.put_newest(vec![1; 60]));
        assert!(queue.put(vec![2]));
        assert!(queue.put_newest(vec![3; 60]));
        queue.finish();
        assert_eq!(queue.next().await, Some(vec![2]));
        assert_eq!(queue.next().await, Some(vec![3; 60]));
        assert_eq!(queue.next().await, None);
        assert!(!queue.put(vec![4]));
    }

    #[tokio::test]
    async fn a_peer_too_slow_loses_everything_and_costs_no_more() {
        let queue = Queue::new(100);
        assert!(queue.put(vec![0; 100]));
        assert!(!queue.put(vec![0]));
        assert_eq!(queue.waiting().bytes, 0);
        assert_eq!(queue.next().await, None);
    }

    #[tokio::test]
    async fn its_end_is_heard_by_one_who_does_not_read_it() {
        for end in [
            |queue: &Queue| queue.finish(),
            |queue: &Queue| {
                queue.put(vec![0; 101]);
            },
        ] {
            let queue = Queue::new(100);
            queue.put(vec![7]);
            let waiter = tokio::spawn({
                let queue = queue.clone();
                async move { queue.ended().await }
            });
            tokio::task::yield_now().await;
            assert!(!waiter.is_finished());
            end(&queue);
            waiter.await.unwrap();
            queue.ended().await;
        }
    }

    #[tokio::test]
    async fn a_reader_that_waits_hears_of_a_message() {
        let queue = Queue::new(100);
        let reader = tokio::spawn({
            let queue = queue.clone();
            async move { queue.next().await }
        });
        tokio::task::yield_now().await;
        assert!(queue.put(vec![7]));
        assert_eq!(reader.await.unwrap(), Some(vec![7]));
    }
}
