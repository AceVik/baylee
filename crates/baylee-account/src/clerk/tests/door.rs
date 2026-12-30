//! The page's sign-in against the stand-in for Central, and what an account's
//! program keeps, in memory.
use super::central::Central;
use crate::{
    Account, Endpoint, Error,
    clerk::far::{Keeper, Kept, Served},
};
use std::{
    pin::pin,
    sync::{Arc, Mutex},
    task::{Context, Poll, Waker},
};
use zeroize::Zeroizing;

/// Everything in these tests answers at once.
pub(super) fn at_once<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("it waits"),
    }
}

type Records = [Option<Zeroizing<Vec<u8>>>; 2];

#[derive(Clone, Default)]
pub(super) struct Memory(Arc<Mutex<Records>>);

impl Memory {
    pub(super) fn has(&self, what: Kept) -> bool {
        self.0.lock().unwrap()[what as usize].is_some()
    }
    pub(super) fn clone_of(&self, what: Kept) -> Zeroizing<Vec<u8>> {
        self.0.lock().unwrap()[what as usize].clone().unwrap()
    }
    /// Changes what is kept as `what`.
    pub(super) fn change(&self, what: Kept, change: impl FnOnce(&mut Vec<u8>)) {
        change(self.0.lock().unwrap()[what as usize].as_mut().unwrap());
    }
}

#[allow(clippy::unused_async_trait_impl)] // a page's keeper waits
impl Keeper for Memory {
    async fn keep(&self, what: Kept, plain: &Zeroizing<Vec<u8>>) -> Result<(), Error> {
        self.0.lock().unwrap()[what as usize] = Some(plain.clone());
        Ok(())
    }
    async fn take(&self, what: Kept) -> Option<Zeroizing<Vec<u8>>> {
        self.0.lock().unwrap()[what as usize].clone()
    }
    async fn forget(&self, what: Kept) {
        self.0.lock().unwrap()[what as usize] = None;
    }
}

pub(super) type Program = Served<Memory>;

/// The account's program with nobody signed in, as a page starts it.
pub(super) fn program(central: &Endpoint, memory: &Memory) -> Program {
    Served::at_the_door(central.clone(), memory.clone())
}

/// One whose account was kept from the visit before.
pub(super) fn serving(central: &Central) -> Program {
    central.start_over();
    let memory = Memory::default();
    let (address, away) = Account::leave_for_the_website(&central.endpoint()).unwrap();
    at_once(memory.keep(Kept::SignIn, &away)).unwrap();
    at_once(program(&central.endpoint(), &memory).arrive(&central.consent(&address)));
    let mut served = program(&central.endpoint(), &memory);
    at_once(served.arrive(""));
    central.forget_what_was_asked();
    served
}
