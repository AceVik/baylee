//! The same ability granted by several permanents, as the engine offers it:
//! one tap to the player, whatever number of copies grant it.

use super::*;
use baylee_client::abilities::{AbilityOption, options_for};
use baylee_client::keys::Fired;
use baylee_client_core::Lang;
use baylee_client_core::prefs::Action;

impl Table {
    fn options(&self, object: ObjectId) -> Vec<AbilityOption> {
        let interaction = self.duel.interaction.as_ref().expect("synced");
        options_for(Lang::En, self.view(), interaction, object, None)
    }

    /// Presses row `row` of the sheet standing open.
    fn press(&mut self, row: usize) {
        self.duel.ability_pick = row;
        assert!(baylee_client::input::ability_menu_keys(
            Fired::of_actions(&[Action::Primary]),
            &mut self.duel
        ));
    }

    /// Sends what is staged and lets the tap answer its own colour question.
    fn run_taps(&mut self) {
        for _ in 0..4 {
            baylee_client::advance_mana_run(&mut self.duel);
            for action in self.duel.take_outbox() {
                self.apply(action);
            }
        }
    }

    fn life(&self) -> i32 {
        self.view().seat(ME).expect("seat 0").life
    }
}

/// Two Great Divide Guides give every land and Ally the same tap twice. A
/// Forest and a Guide each ask for a colour and nothing else, and the blue
/// that is picked is the blue that floats.
#[test]
fn two_guides_leave_one_question() {
    let mut table = Table::open(
        "Forest",
        &[],
        &["Great Divide Guide", "Great Divide Guide", "Forest"],
        &[],
    );
    let forest = table.mine("Forest")[0];
    let guide = table.mine("Great Divide Guide")[0];
    for object in [forest, guide] {
        let options = table.options(object);
        assert_eq!(options.len(), 5, "five colours: {options:?}");
        assert!(options.iter().all(|option| option.pour.is_some()));
    }

    baylee_client::input::activate_card(&mut table.duel, forest);
    assert_eq!(table.duel.ability_menu, Some(forest));
    let blue = table
        .options(forest)
        .iter()
        .position(|o| o.pour.is_some_and(|p| p.color == ManaColor::Blue))
        .expect("a blue pip");
    table.press(blue);
    table.run_taps();
    let pool = table.view().seat(ME).expect("seat 0").mana_pool;
    assert_eq!((pool.blue, pool.green), (1, 0));
}

/// Mana Confluence under a Chromatic Lantern taps for any colour twice, for a
/// life and for nothing. The pips are free, and the tap that costs a life is
/// still there to be chosen.
#[test]
fn a_confluence_under_a_lantern_pays_life_only_from_its_own_row() {
    let open = || {
        let mut table = Table::open(
            "Forest",
            &[],
            &["Mana Confluence", "Chromatic Lantern"],
            &[],
        );
        let land = table.mine("Mana Confluence")[0];
        baylee_client::input::activate_card(&mut table.duel, land);
        assert_eq!(table.duel.ability_menu, Some(land));
        let options = table.options(land);
        assert_eq!(options.len(), 6, "five pips and one row: {options:?}");
        (table, options)
    };

    let (mut table, options) = open();
    let life = table.life();
    let blue = options
        .iter()
        .position(|o| o.pour.is_some_and(|p| p.color == ManaColor::Blue))
        .expect("a blue pip");
    table.press(blue);
    table.run_taps();
    assert_eq!(table.view().seat(ME).expect("seat 0").mana_pool.blue, 1);
    assert_eq!(table.life(), life, "a pip costs the tap it is drawn on");

    let (mut table, options) = open();
    let row = options
        .iter()
        .position(|o| o.pour.is_none())
        .expect("the printed ability");
    table.press(row);
    table.run_taps();
    assert_eq!(
        table.life(),
        life - 1,
        "the row is the tap that costs a life"
    );
}
