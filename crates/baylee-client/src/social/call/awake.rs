//! Keeps the machine awake while two friends talk.
//!
//! A system that hears neither a key nor a mouse for a while darkens its
//! screen and then sleeps, in the middle of a call. And macOS slows a program
//! down whose window nobody sees. So the client says what its call needs, and
//! takes it back when the call is over. Where the system cannot be asked,
//! all stays as its owner set it up.

use bevy::prelude::*;

use super::state::{Calls, Stage};

#[cfg_attr(target_os = "macos", path = "awake/macos.rs")]
#[cfg_attr(windows, path = "awake/windows.rs")]
#[cfg_attr(target_os = "linux", path = "awake/linux.rs")]
#[cfg_attr(
    not(any(target_os = "macos", windows, target_os = "linux")),
    path = "awake/other.rs"
)]
mod system;

/// What a call needs of the machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Need {
    #[default]
    Nothing,
    /// The machine goes on.
    Voice,
    /// Its screen stays on too.
    Picture,
}

impl Need {
    fn of(calls: &Calls) -> Self {
        let call = calls.call.as_ref();
        match call.filter(|call| !matches!(call.stage, Stage::Over(_))) {
            None => Self::Nothing,
            Some(call) if call.own.camera || call.theirs.camera => Self::Picture,
            Some(_) => Self::Voice,
        }
    }
}

/// What the system was asked for, for as long as it is kept.
#[derive(Default)]
struct Awake {
    need: Need,
    _hold: Option<system::Hold>,
}

/// Some systems bind it to the thread that asked, so it is always the main one.
fn keep(calls: Res<Calls>, mut awake: NonSendMut<Awake>) {
    let need = Need::of(&calls);
    if awake.need != need {
        // No test keeps the machine awake.
        let asks = need != Need::Nothing && !cfg!(test);
        *awake = Awake {
            need,
            _hold: asks.then(|| system::Hold::new(need)),
        };
    }
}

pub(super) fn install(app: &mut App) {
    app.insert_non_send(Awake::default())
        .add_systems(Update, keep);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::call::state::End;
    use crate::social::call::tests::call;

    #[test]
    fn a_call_keeps_the_machine_awake_and_a_picture_its_screen() {
        let mut app = App::new();
        app.init_resource::<Calls>();
        install(&mut app);
        let mut needs = |change: &dyn Fn(&mut Calls)| {
            change(&mut app.world_mut().resource_mut::<Calls>());
            app.update();
            app.world().non_send::<Awake>().need
        };
        assert_eq!(needs(&|_| ()), Need::Nothing);
        assert_eq!(
            needs(&|calls| calls.call = Some(call(Stage::Talking))),
            Need::Voice
        );
        let theirs = |on| move |calls: &mut Calls| calls.call.as_mut().unwrap().theirs.camera = on;
        assert_eq!(needs(&theirs(true)), Need::Picture);
        assert_eq!(needs(&theirs(false)), Need::Voice);
        let own = |calls: &mut Calls| calls.call.as_mut().unwrap().own.camera = true;
        assert_eq!(needs(&own), Need::Picture);
        // How it ended still stands there, and needs nothing any more.
        let over = |calls: &mut Calls| {
            calls.call.as_mut().unwrap().stage = Stage::Over(End::HungUp);
        };
        assert_eq!(needs(&over), Need::Nothing);
    }
}
