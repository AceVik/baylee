//! A spell with two emerge costs, the printed one and one an effect gives it
//! (CR 702.119a), in the cast chooser: both rows stand at their own price,
//! and the row picked is the way the engine is answered with.
use super::*;
use crate::activation_payment_tests::table_holding;
use crate::modesheet_tests::{cast, sync};
use baylee_client_core::touch::Answer;
use baylee_core::mana::ManaCost;
use baylee_engine::choice::{CastModeKind, Pending};
use baylee_engine::zone::ZoneLocation;

const ME: PlayerId = PlayerId::new(0);

/// Six Islands and Xeketh to sacrifice (mana value 4): Elder Deep-Fiend's
/// printed `{5}{U}{U}` is `{1}{U}{U}`, its given `{8}` is `{4}`.
#[test]
fn each_emerge_row_is_paid_and_answered_at_its_own_price() {
    let prices = [ManaCost::parse("{1}{U}{U}"), ManaCost::parse("{4}")];
    for (at, price) in prices.iter().enumerate() {
        let mut board = vec!["Island"; 6];
        board.push("Xeketh, Revenist Faithful");
        let mut engine = table_holding(&board, &[], &["Elder Deep-Fiend"]);
        let mut duel = Duel::default();
        sync(&mut duel, &engine);
        let fiend = engine.state().zones.list(ZoneLocation::Hand(ME))[0];

        assert_eq!(input::activate_card(&mut duel, fiend), Answer::Took);
        let rows: Vec<_> = duel
            .cast_menu
            .as_ref()
            .expect("two ways: a chooser")
            .modes
            .iter()
            .map(|mode| (mode.kind, mode.cost))
            .collect();
        assert_eq!(rows, prices.map(|cost| (CastModeKind::Emerge, cost)));

        input::pick_choice(&mut duel, at);
        assert_eq!(duel.cast_answer, Some((fiend, CastModeKind::Emerge)));
        assert_eq!(duel.cast_price, Some(*price));
        input::fire_armed(&mut duel);
        cast(&mut duel, &mut engine);
        assert_eq!(duel.last_error, None);
        let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
            panic!("the creature to sacrifice, got {:?}", engine.pending())
        };
        assert_eq!(options.len(), 1, "Xeketh alone");
        engine
            .apply(ME, PlayerAction::ChooseObjects { objects: options })
            .unwrap();
        sync(&mut duel, &engine);
        cast(&mut duel, &mut engine);
        assert_eq!(duel.last_error, None);
        let islands = engine
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .filter(|id| {
                engine
                    .state()
                    .object(**id)
                    .is_some_and(|o| o.status.contains(baylee_engine::object::Status::TAPPED))
            })
            .count();
        assert_eq!(u32::try_from(islands).unwrap(), price.cmc(), "{price:?}");
    }
}
