//! The page's sign-in, where the stand-in's pairing link does the website's
//! part, and what an account's program keeps, in memory.
use super::{central, central::Central};
use crate::{
    Account, Endpoint, Error,
    clerk::far::{Door, Keeper, Kept, Served},
};
use std::{
    cell::RefCell,
    pin::pin,
    sync::{Arc, Mutex},
    task::{Context, Poll, Waker},
};
use zeroize::Zeroizing;

/// What the website sends the browser back with.
pub(super) const CODE: &str = "#code=made-up";
const BEGUN: &[u8] = b"begun";

/// Everything in these tests answers at once.
pub(super) fn at_once<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("it waits"),
    }
}

/// Signs in by the stand-in's link, or with the account it was given.
#[derive(Default)]
pub(super) struct Link(RefCell<Option<Account>>);

fn claim(central: &Endpoint) -> Result<Account, Error> {
    let (handle, secret) = central::LINK;
    Account::claim_pairing(central.clone(), &handle, &secret)?
        .redeem()?
        .accept()
}

impl Door for Link {
    fn begin(&self, _: &Endpoint) -> Result<(String, Zeroizing<Vec<u8>>), Error> {
        Ok((
            "https://website.example/#key".into(),
            Zeroizing::new(BEGUN.into()),
        ))
    }
    fn redeem(&self, central: &Endpoint, begun: &[u8], fragment: &str) -> Result<Account, Error> {
        if (begun, fragment) != (BEGUN, CODE) {
            return Err(Error::Rejected);
        }
        claim(central)
    }
    fn put_away(&self, _: &Account) -> Result<Zeroizing<Vec<u8>>, Error> {
        Ok(Zeroizing::new(central::TOKEN.into()))
    }
    fn take_up(&self, central: &Endpoint, kept: &[u8]) -> Result<Account, Error> {
        assert_eq!(kept, central::TOKEN.as_bytes());
        self.0.take().map_or_else(|| claim(central), Ok)
    }
}

type Records = [Option<Zeroizing<Vec<u8>>>; 2];

#[derive(Clone, Default)]
pub(super) struct Memory(Arc<Mutex<Records>>);

impl Memory {
    pub(super) fn has(&self, what: Kept) -> bool {
        self.0.lock().unwrap()[what as usize].is_some()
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

pub(super) type Program = Served<Memory, Link>;

/// The account's program with nobody signed in, as a page starts it.
pub(super) fn program(central: &Endpoint, memory: &Memory) -> Program {
    Served::at_the_door(central.clone(), memory.clone(), Link::default())
}

/// One whose account was kept from the visit before.
pub(super) fn serving(central: &Central) -> Program {
    let memory = Memory::default();
    at_once(memory.keep(Kept::Session, &Zeroizing::new(central::TOKEN.into()))).unwrap();
    let door = Link(RefCell::new(Some(central.account())));
    let mut served = Served::at_the_door(central.endpoint(), memory, door);
    at_once(served.arrive(""));
    served
}
