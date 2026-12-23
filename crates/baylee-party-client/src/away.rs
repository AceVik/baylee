//! Where there is no LAN party: the same calls, answered at once.

use crate::page::{NoAnswer, NotOpen, Page};
use crate::{Hosted, Press, Screen, SeatHeard};

pub(crate) const HERE: bool = false;

/// Nobody works for the page here.
#[derive(Debug)]
pub(crate) enum Line {}

impl Line {
    pub fn news(&mut self) -> Option<Screen> {
        match *self {}
    }

    pub fn press(&self, _: Press) {
        match *self {}
    }
}

pub(crate) fn knock(_: String) -> (Page, Option<Line>) {
    (Page::NoAnswer(NoAnswer::Nobody), None)
}

pub(crate) fn host(_: Hosted) -> (Page, Option<Line>) {
    (Page::NotOpen(NotOpen::System), None)
}

/// No game begins here.
#[derive(Debug)]
pub(crate) enum SeatCall {}

impl SeatCall {
    pub fn connect(&self, _: SeatHeard) -> SeatLine {
        match *self {}
    }
}

#[derive(Debug)]
pub(crate) enum SeatLine {}

impl SeatLine {
    pub fn send(&self, _: Vec<u8>) -> bool {
        match *self {}
    }
}
