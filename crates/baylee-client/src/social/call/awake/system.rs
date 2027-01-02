//! A phone keeps its screen on, for a program nobody sees there stands still.

use super::Need;

pub(super) struct Hold;

impl Hold {
    pub(super) fn new(_: Need) -> Self {
        crate::activity::stay_on(true);
        Self
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        crate::activity::stay_on(false);
    }
}
