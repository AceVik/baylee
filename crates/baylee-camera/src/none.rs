//! A system whose cameras nobody here speaks to yet: it has none.

use crate::{Camera, Permission, Refused, Wish, desk::Desk, worker};

pub(crate) fn list() -> Vec<Camera> {
    vec![]
}

pub(crate) fn permission() -> Permission {
    Permission::Denied
}

pub(crate) enum Source {}

impl worker::Source for Source {
    fn open(_: &str, _: Wish, _: &mut Desk) -> Result<Self, Refused> {
        Err(Refused::Missing)
    }

    fn waker(&self) -> Box<dyn Fn() + Send + Sync> {
        match *self {}
    }

    fn next(&mut self, _: &mut Desk) -> Result<(), Refused> {
        match *self {}
    }

    fn change(&mut self, _: Wish, _: &mut Desk) -> Result<(), Refused> {
        match *self {}
    }
}

pub(crate) struct Watch;

impl Watch {
    pub(crate) fn new() -> Self {
        Self
    }

    #[allow(clippy::unused_self, reason = "the other systems' have something")]
    pub(crate) fn changed(&mut self) -> bool {
        false
    }
}
