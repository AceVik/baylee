//! The game's end of the account's worker in a page: it starts the worker,
//! carries the bytes between the two and runs the game's account jobs one after
//! another, as the desktop's `central-account` thread does.
#![forbid(unsafe_code)]

use baylee_account::clerk::{
    Clerk,
    far::{Far, Message},
};
use js_sys::{Array, Uint8Array};
use std::{cell::RefCell, collections::VecDeque, pin::Pin, rc::Rc};
use wasm_bindgen::{JsCast as _, prelude::*};
use web_sys::{Event, MessageEvent, Worker, WorkerOptions, WorkerType};

/// A piece of account work.
pub type Job = Box<dyn for<'a> FnOnce(&'a mut Clerk) -> Pin<Box<dyn Future<Output = ()> + 'a>>>;

/// As many wait on a desktop.
const MOST_JOBS: usize = 64;

#[derive(Default)]
struct Jobs {
    waiting: VecDeque<Job>,
    running: bool,
}

/// The account's worker. It ends, and its memory with it, when the account is
/// gone, when either side fails and when this is dropped. Only
/// [`Far::sign_out`] ends the session at Central too.
pub struct AccountWorker {
    worker: Worker,
    far: Far,
    jobs: Rc<RefCell<Jobs>>,
    _hear: Closure<dyn FnMut(MessageEvent)>,
    _fail: Closure<dyn FnMut(Event)>,
}

impl AccountWorker {
    /// Starts the worker at `script`, an address of the page's own origin.
    ///
    /// # Errors
    /// The browser starts no worker there.
    pub fn start(script: &str) -> Result<Self, JsValue> {
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);
        let worker = Worker::new_with_options(script, &options)?;
        // Until it listens, what is said to it waits here.
        let early = Rc::new(RefCell::new(Some(Vec::<Message>::new())));
        let far = Far::new({
            let (worker, early) = (worker.clone(), Rc::clone(&early));
            move |message| match &mut *early.borrow_mut() {
                Some(waiting) => waiting.push(message),
                None => post(&worker, &message),
            }
        });
        let hear = Closure::<dyn FnMut(MessageEvent)>::new({
            let (worker, far) = (worker.clone(), far.clone());
            move |event: MessageEvent| {
                if let Ok(bytes) = event.data().dyn_into::<Uint8Array>() {
                    far.hear(&Message::new(bytes.to_vec()));
                    if !far.lives() {
                        worker.terminate();
                    }
                } else {
                    // Its first word, that it listens.
                    let waiting = early.borrow_mut().take();
                    for message in waiting.into_iter().flatten() {
                        post(&worker, &message);
                    }
                }
            }
        });
        worker.set_onmessage(Some(hear.as_ref().unchecked_ref()));
        let fail = Closure::<dyn FnMut(Event)>::new({
            let (worker, far) = (worker.clone(), far.clone());
            move |_| {
                far.lose();
                worker.terminate();
            }
        });
        worker.set_onerror(Some(fail.as_ref().unchecked_ref()));
        worker.set_onmessageerror(Some(fail.as_ref().unchecked_ref()));
        Ok(Self {
            worker,
            far,
            jobs: Rc::default(),
            _hear: hear,
            _fail: fail,
        })
    }

    /// For the sign-in, the sign-out and whether it still lives.
    #[must_use]
    pub const fn far(&self) -> &Far {
        &self.far
    }

    /// Takes a job. It runs after those before it, and to its end; `false` when
    /// the account is gone or too many wait.
    #[must_use]
    pub fn submit(&self, job: Job) -> bool {
        {
            let mut jobs = self.jobs.borrow_mut();
            if !self.far.lives() || jobs.waiting.len() >= MOST_JOBS {
                return false;
            }
            jobs.waiting.push_back(job);
            if std::mem::replace(&mut jobs.running, true) {
                return true;
            }
        }
        wasm_bindgen_futures::spawn_local(run(self.far.clone(), Rc::clone(&self.jobs)));
        true
    }
}

impl Drop for AccountWorker {
    fn drop(&mut self) {
        self.far.lose();
        self.worker.terminate();
    }
}

async fn run(far: Far, jobs: Rc<RefCell<Jobs>>) {
    loop {
        let next = jobs.borrow_mut().waiting.pop_front();
        let Some(job) = next else {
            break;
        };
        let mut clerk = far.clerk();
        if !far.work(job(&mut clerk)).await {
            // Whoever waits for one of these hears that nobody will answer.
            jobs.take();
            return;
        }
    }
    jobs.borrow_mut().running = false;
}

fn post(worker: &Worker, message: &Message) {
    let bytes = Uint8Array::from(message.as_slice());
    let _ = worker.post_message_with_transfer(&bytes, &Array::of1(&bytes.buffer()));
}
