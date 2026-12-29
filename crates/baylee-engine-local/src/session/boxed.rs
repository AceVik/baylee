//! A local game behind one pointer, whichever loop capability it has.
use super::LocalGame;
use baylee_core::{
    ids::{CardIndex, PlayerId},
    preset::{GamePreset, LoopPolicy},
};
use baylee_engine::{
    choice::PlayerAction,
    engine::{DetectLoops, LoopDetection, NoLoopDetection},
};
use baylee_local_link::{HostMessage, ResumePoint};

/// What a host asks of its game.
///
/// [`open`] and [`reopen`] hand one out. A crate that names `LocalGame<D>` itself compiles the
/// rules for `D` once more, beside the copy this crate's replays need: that was 4 MB of the
/// browser's module.
#[allow(missing_docs)] // each is `LocalGame`'s of the same name
pub trait Game: Send + Sync {
    fn poll(&mut self) -> Vec<HostMessage>;
    fn submit(&mut self, action: PlayerAction);
    fn seat_setting(&mut self, setting: baylee_view::SeatSetting);
    fn own_deck(&self) -> Vec<CardIndex>;
    fn seat(&self) -> PlayerId;
    fn record(&self) -> &[u8];
    fn record_name(&self) -> &str;
    fn resume_point(&self) -> ResumePoint;
    fn hash(&self) -> String;
    fn busy(&self) -> bool;
    /// How many of the house's answers were searched.
    #[cfg(test)]
    fn searched(&self) -> u64;
}

impl<D: LoopDetection> Game for LocalGame<D> {
    fn poll(&mut self) -> Vec<HostMessage> {
        Self::poll(self)
    }
    fn submit(&mut self, action: PlayerAction) {
        Self::submit(self, action);
    }
    fn seat_setting(&mut self, setting: baylee_view::SeatSetting) {
        Self::seat_setting(self, setting);
    }
    fn own_deck(&self) -> Vec<CardIndex> {
        Self::own_deck(self)
    }
    fn seat(&self) -> PlayerId {
        Self::seat(self)
    }
    fn record(&self) -> &[u8] {
        Self::record(self)
    }
    fn record_name(&self) -> &str {
        Self::record_name(self)
    }
    fn resume_point(&self) -> ResumePoint {
        Self::resume_point(self)
    }
    fn hash(&self) -> String {
        Self::hash(self)
    }
    fn busy(&self) -> bool {
        Self::busy(self)
    }
    #[cfg(test)]
    fn searched(&self) -> u64 {
        self.session.foresight_stats().searched
    }
}

impl Game for Box<dyn Game> {
    fn poll(&mut self) -> Vec<HostMessage> {
        (**self).poll()
    }
    fn submit(&mut self, action: PlayerAction) {
        (**self).submit(action);
    }
    fn seat_setting(&mut self, setting: baylee_view::SeatSetting) {
        (**self).seat_setting(setting);
    }
    fn own_deck(&self) -> Vec<CardIndex> {
        (**self).own_deck()
    }
    fn seat(&self) -> PlayerId {
        (**self).seat()
    }
    fn record(&self) -> &[u8] {
        (**self).record()
    }
    fn record_name(&self) -> &str {
        (**self).record_name()
    }
    fn resume_point(&self) -> ResumePoint {
        (**self).resume_point()
    }
    fn hash(&self) -> String {
        (**self).hash()
    }
    fn busy(&self) -> bool {
        (**self).busy()
    }
    #[cfg(test)]
    fn searched(&self) -> u64 {
        (**self).searched()
    }
}

/// The game as a program's own tables have it: the house searches as at a hosted table.
fn at_a_table<D: LoopDetection + 'static>(mut game: LocalGame<D>) -> Box<dyn Game> {
    // PLATFORM-TODO(browser): a page has no worker for it yet, and on the frame's own thread a
    // searched answer would hold the page for up to a second. The house plays without it there.
    if !cfg!(target_arch = "wasm32") {
        game.enable_search();
    }
    Box::new(game)
}

/// [`LocalGame::with_detection`] with the capability the preset asks for.
#[must_use]
pub fn open(
    preset: &GamePreset,
    seat: PlayerId,
    names: &[&str],
    record_name: String,
) -> Option<Box<dyn Game>> {
    Some(match preset.house_rules.loop_policy {
        LoopPolicy::Off => at_a_table(LocalGame::<NoLoopDetection>::with_detection(
            preset,
            seat,
            names,
            record_name,
        )?),
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => {
            at_a_table(LocalGame::<DetectLoops>::with_detection(
                preset,
                seat,
                names,
                record_name,
            )?)
        }
    })
}

/// [`LocalGame::resume_with_detection`] with the capability the record was played with.
///
/// # Errors
/// A malformed record, or one that does not rebuild its game.
pub fn reopen(
    record: Vec<u8>,
    record_name: &str,
    seat: PlayerId,
    names: &[String],
) -> Result<Box<dyn Game>, String> {
    let policy = baylee_local_link::wire::recorded_preset(&record)?
        .house_rules
        .loop_policy;
    Ok(match policy {
        LoopPolicy::Off => at_a_table(LocalGame::<NoLoopDetection>::resume_with_detection(
            record,
            record_name,
            seat,
            names,
        )?),
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => at_a_table(
            LocalGame::<DetectLoops>::resume_with_detection(record, record_name, seat, names)?,
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards::decks::{house_deck, preset_for};
    use baylee_cards_pool as _;
    use baylee_core::preset::{AIProfile, SeatController};
    use baylee_engine::choice::timeout_answer;

    /// Plays on, the person giving only what the clock would, until `done`.
    fn play(game: &mut dyn Game, done: impl Fn(&dyn Game) -> bool) {
        for _ in 0..400 {
            let asked = game.poll().into_iter().rev().find_map(|said| match said {
                HostMessage::Choice(asked, _) => Some(asked),
                _ => None,
            });
            if done(game) {
                return;
            }
            if let Some(asked) = asked {
                game.submit(timeout_answer(&asked).expect("every question has one"));
            }
        }
        panic!("not in 400 steps");
    }

    #[test]
    fn the_house_searches_at_a_new_table_and_at_one_taken_up_again() {
        let goblins = "[deck:Goblins]\n22 Mountain\n22 Goblin Piker\n16 Lightning Bolt\n";
        let goblins = house_deck(goblins).expect("the pool has all three");
        let seat = PlayerId::new(0);
        for policy in [
            LoopPolicy::Off,
            LoopPolicy::RunOnceThenBreak,
            LoopPolicy::CompRulesDraw,
        ] {
            let mut preset = preset_for(11, &goblins, &goblins);
            preset.house_rules.loop_policy = policy;
            preset.seats[0].controller = SeatController::Open;
            // Nothing to choose from: a pass answers every question.
            preset.seats[0].starting_hand = Some(Vec::new());
            preset.seats[1].controller = SeatController::Ai(AIProfile::EXPERT);
            let mut game = open(&preset, seat, &["You", "House"], "kept".into()).expect("a game");
            play(&mut *game, |game| game.searched() > 0);

            let names = ["You", "House"].map(str::to_owned);
            let record = game.record().to_vec();
            let mut again = reopen(record, "kept", seat, &names).expect("the same game");
            assert_eq!(again.hash(), game.hash());
            assert_eq!(again.searched(), 0, "played again and not thought through");
            play(&mut *again, |game| game.searched() > 0);
        }
    }
}
