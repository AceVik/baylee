//! When a call is heard: it rings here while somebody calls, one hears it ring
//! there while one waits, and two short steps say that both are connected and
//! that it is over. A ring ends with the press that answers it, not with its
//! last note.
use super::{Calls, End, Stage};
use crate::{
    social::SocialHost,
    sound::{CallSound, CallTone, Effects},
};
use bevy::prelude::*;

/// How often it rings, from the start of one to the start of the next.
const EVERY: f32 = 3.6;

/// How a call stood when it was last heard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Heard {
    #[default]
    Nothing,
    Here,
    /// It is being called, and not known to ring yet.
    Reaching,
    There,
    /// It was taken, and the two are not connected yet.
    Joining,
    Talking,
    Over,
}

/// What is heard of a call in `stage`, and whether both are there.
fn heard(stage: Option<Stage>, both: bool) -> Heard {
    match stage {
        None | Some(Stage::Over(End::Elsewhere)) => Heard::Nothing,
        Some(Stage::Incoming) => Heard::Here,
        Some(Stage::Outgoing { rings: false }) => Heard::Reaching,
        Some(Stage::Outgoing { rings: true }) => Heard::There,
        Some(Stage::Talking | Stage::Mending) if !both => Heard::Joining,
        Some(Stage::Talking | Stage::Mending) => Heard::Talking,
        Some(Stage::Over(_)) => Heard::Over,
    }
}

/// The one sound for a step from `was` to `now`. Whoever let a call ring here
/// without taking it needs no sound for its end.
const fn step(was: Heard, now: Heard) -> Option<CallSound> {
    match (was, now) {
        (Heard::Here | Heard::Reaching | Heard::There | Heard::Joining, Heard::Talking) => {
            Some(CallSound::Joined)
        }
        (Heard::Reaching | Heard::There | Heard::Joining | Heard::Talking, Heard::Over) => {
            Some(CallSound::Over)
        }
        _ => None,
    }
}

pub(super) fn sound(
    mut c: Commands,
    calls: Res<Calls>,
    host: Option<Res<SocialHost>>,
    time: Res<Time<Real>>,
    mut effects: Effects,
    tones: Query<(Entity, &CallTone)>,
    mut was: Local<(Heard, f32)>,
) {
    let call = calls.call.as_ref();
    let now = heard(
        call.map(|call| call.stage),
        call.is_some_and(|call| call.since.is_some()),
    );
    let (before, since) = &mut *was;
    if *before != now {
        for (tone, CallTone(sound)) in &tones {
            if matches!(sound, CallSound::Ring | CallSound::RingBack) {
                c.entity(tone).despawn();
            }
        }
        if let Some(sound) = step(*before, now) {
            effects.call(sound);
        }
        *before = now;
        *since = EVERY;
    }
    let sound = match now {
        Heard::Here => CallSound::Ring,
        Heard::There => CallSound::RingBack,
        _ => return,
    };
    *since += time.delta_secs();
    if *since < EVERY {
        return;
    }
    *since = 0.;
    // Somebody who asked this device for quiet sees the card and no more.
    let quiet = host
        .as_deref()
        .and_then(SocialHost::machine)
        .is_some_and(baylee_client_core::social::Social::quiet);
    if !(quiet && sound == CallSound::Ring) {
        effects.call(sound);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_step_of_a_call_has_its_sound() {
        let there = Some(Stage::Outgoing { rings: true });
        let talking = Some(Stage::Talking);
        let over = |end| Some(Stage::Over(end));
        let step = |was, now| step(heard(was, true), heard(now, true));
        assert_eq!(step(there, talking), Some(CallSound::Joined));
        assert_eq!(
            step(Some(Stage::Incoming), talking),
            Some(CallSound::Joined)
        );
        assert_eq!(step(talking, over(End::HungUp)), Some(CallSound::Over));
        assert_eq!(step(there, over(End::Busy)), Some(CallSound::Over));
        // Taken is not connected: the sound waits for both.
        let joining = heard(talking, false);
        assert_eq!(super::step(heard(there, false), joining), None);
        assert_eq!(
            super::step(heard(Some(Stage::Incoming), false), joining),
            None
        );
        assert_eq!(
            super::step(joining, heard(talking, true)),
            Some(CallSound::Joined)
        );
        assert_eq!(
            super::step(joining, heard(over(End::Lost), false)),
            Some(CallSound::Over)
        );
        // A line that is mended is not a new call.
        assert_eq!(step(Some(Stage::Mending), talking), None);
        // What rang here and was not taken just stops.
        assert_eq!(step(Some(Stage::Incoming), over(End::Missed)), None);
        assert_eq!(step(Some(Stage::Incoming), over(End::Elsewhere)), None);
        assert_eq!(step(over(End::HungUp), None), None);
    }
}
