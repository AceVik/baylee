//! Here pictures come through the pipe: nothing both sides see is made yet.

pub(super) enum Memory {}

impl Memory {
    pub(super) fn new<T>() -> Option<(Self, T)> {
        None
    }

    pub(super) fn read(&self, _: usize, _: usize, _: &mut Vec<u8>) -> Option<()> {
        match *self {}
    }
}

pub(super) enum Places {}

impl Places {
    pub(super) fn given() -> Option<Self> {
        None
    }

    pub(super) fn full(&self) -> bool {
        match *self {}
    }

    pub(super) fn free(&mut self, _: u32) {
        match *self {}
    }

    pub(super) fn room(&mut self, _: usize) -> Option<&mut [u8]> {
        match *self {}
    }

    pub(super) fn give(&mut self) -> Option<u32> {
        match *self {}
    }
}
