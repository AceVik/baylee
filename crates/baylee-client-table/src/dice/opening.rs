//! The roll for who goes first, from the first look at the table until it
//! says who begins.
//!
//! The view names that player from the start. The duel keeps the name back
//! ([`Duel::hide_who_begins`]) and this tells it, in this order: the table is
//! looked at, the dice are thrown and a tie again, the last of them lies and
//! is read, the turn hand runs out on the winner, and only then do their
//! plate, their step light and the gold caption say so. Every way out of it
//! tells: dice switched off, a game that is under way, a model that never
//! arrives.

use baylee_client_core::{
    dice::{
        first::{self, FirstRoll},
        opening::{begun, rolled_for},
    },
    prefs::DiceThrows,
};
use baylee_view::{LogTail, PlayerView};
use bevy::{ecs::system::SystemParam, prelude::*};

use super::{kit::Kit, show::Show};
use crate::{Duel, dial::DialReport, host::HostMessage, outside::Behind, prefs::Prefs};

/// The table is given this long to be looked at before the first roll.
const LOOKED_AT: f32 = 0.7;
/// The dice lie this long before the turn hand goes to the highest, so that
/// everybody can find it first.
const READ: f32 = 0.5;
/// The same where the player wants it short or the game already waits.
const READ_SHORT: f32 = 0.2;
/// Longer than the turn hand takes to run out, and than a die takes to be
/// made: nobody is kept in the dark by something that does not happen.
const LONGEST: f32 = 3.0;

/// How far the roll for the first turn is.
#[derive(Default)]
pub(super) enum Stage {
    /// Nothing is rolled for.
    #[default]
    Quiet,
    /// The table is looked at, for so many seconds.
    Looked(f32),
    /// The round to throw next, and how long it has waited for the table.
    Rolls {
        roll: FirstRoll,
        round: usize,
        waited: f32,
    },
    /// The last round is thrown, and has lain for so long.
    Lies(f32),
    /// The turn hand runs out on who begins, for so long.
    Falls(f32),
}

/// The roll for the first turn: once a game.
#[derive(Default)]
pub(super) struct First {
    /// The game it was shown in, or was not to be shown in.
    done: Option<String>,
    pub stage: Stage,
}

/// Whether a game that opens now is rolled for at this table.
#[derive(SystemParam)]
pub(crate) struct Chance<'w> {
    show: Option<Res<'w, Show>>,
    kit: Option<Res<'w, Kit>>,
    prefs: Option<Res<'w, Prefs>>,
    behind: Option<Res<'w, Behind>>,
}

impl Chance<'_> {
    /// Not where the first player was given, the dice are switched off or
    /// cannot be drawn, and only once in a game.
    pub(crate) fn rolls_for(&self, duel: &Duel) -> bool {
        let Some((show, statics)) = self.show.as_ref().zip(duel.statics.as_ref()) else {
            return false;
        };
        let given = duel.starter_given || self.behind.as_ref().is_some_and(|b| b.starter_given);
        let thrown = |prefs: &Res<Prefs>| prefs.all().dice.throws != DiceThrows::Off;
        !given
            && self.kit.is_some()
            && self.prefs.as_ref().is_some_and(thrown)
            && show.first.done.as_ref() != Some(&statics.game_id)
    }
}

impl Duel {
    /// Takes who begins out of a view about to be installed, where the table
    /// rolls for it first (`rolls`, asked of a game's first view). The first
    /// turn itself says it.
    pub(crate) fn hide_who_begins(
        &mut self,
        view: &mut PlayerView,
        log: Option<&LogTail>,
        rolls: bool,
    ) {
        if begun(self.view.as_ref(), view, log) {
            self.tell_who_begins();
        } else if self.opening.keeps() || (self.view.is_none() && rolls && rolled_for(view)) {
            self.opening.keep(view);
        }
    }

    /// Holds what came with the first turn, and everything behind it, until
    /// the dice have said whose it is. Gives back what goes through.
    ///
    /// It is a moment at most, and nobody waits for it at the table: the
    /// dice fly while the opening hands are read, and hurry once anything
    /// waits here. To the rest of the client it is a slow line.
    pub(crate) fn keep_back(&mut self, mut messages: Vec<HostMessage>) -> Vec<HostMessage> {
        let mut last = self.view.as_ref();
        let first = messages.iter().position(|message| {
            let HostMessage::View(view, log) = message else {
                return false;
            };
            let begun = begun(last, view, log.as_ref());
            last = Some(view);
            begun
        });
        if let Some(first) = first {
            self.kept_back = messages.split_off(first);
        }
        messages
    }

    /// Says who begins, to everything that reads the view.
    pub(crate) fn tell_who_begins(&mut self) {
        let Some(active) = self.opening.tell(self.view.as_mut()) else {
            return;
        };
        if let Some(view) = &self.view {
            self.cues.note_turn(active, view.turn);
        }
        crate::rebuild_board(self);
    }
}

/// Takes the roll for the first turn from one stage to the next.
pub(super) fn first(
    mut duel: ResMut<Duel>,
    mut show: ResMut<Show>,
    prefs: Res<Prefs>,
    dial: Option<Res<DialReport>>,
    time: Res<Time>,
) {
    let (Some(statics), Some(view)) = (&duel.statics, &duel.view) else {
        return;
    };
    let me = view.seat;
    let Some(begins) = duel.opening.begins() else {
        // The game itself said it, or there was nothing to roll for.
        if show.first.done.as_ref() != Some(&statics.game_id) {
            show.first.done = Some(statics.game_id.clone());
        }
        if !matches!(show.first.stage, Stage::Quiet) {
            show.crown();
        }
        return;
    };
    let waits = !duel.kept_back.is_empty();
    let short = waits || prefs.all().dice.throws == DiceThrows::Short;
    let tumbling = show.tumbling();
    let lies_bare = show.nothing_lies();
    #[allow(unused_mut)] // the harness steps it
    let mut dt = time.delta_secs();
    #[cfg(feature = "dev-control")]
    {
        dt = duel.glass.dice_delta(dt);
    }
    let mut told = prefs.all().dice.throws == DiceThrows::Off;
    let mut falls = false;
    let first = &mut show.first;
    match &mut first.stage {
        Stage::Quiet => {
            told |= first.done.as_ref() == Some(&statics.game_id);
            first.done = Some(statics.game_id.clone());
            first.stage = Stage::Looked(0.0);
        }
        Stage::Looked(waited) => {
            *waited += dt;
            if *waited >= LOOKED_AT {
                match first::roll(statics, begins) {
                    Some(roll) => {
                        first.stage = Stage::Rolls {
                            roll,
                            round: 0,
                            waited: 0.0,
                        }
                    }
                    None => told = true,
                }
            }
        }
        Stage::Rolls { waited, .. } => {
            *waited = if lies_bare { *waited + dt } else { 0.0 };
            falls = *waited > LONGEST;
        }
        Stage::Lies(waited) => {
            if !tumbling {
                *waited += dt;
            }
            falls = *waited >= if short { READ_SHORT } else { READ };
        }
        Stage::Falls(waited) => {
            *waited += dt;
            let lit = duel.opening.falls_on(me);
            told |= *waited > LONGEST
                || !crate::dial::stands(&duel)
                || dial.is_some_and(|dial| dial.stands_on.is_some() && dial.stands_on == lit);
        }
    }
    if falls {
        first.stage = Stage::Falls(0.0);
        duel.opening.fall();
    }
    if told {
        duel.tell_who_begins();
        show.crown();
    }
}
