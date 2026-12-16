//! Cavern of Souls and the Mana-AI's payment (live report, 15 Dec 2026): the
//! seat's one source of green is a Cavern naming the green creature's type.
//! A creature that needs no green is cast; the Cavern was tapped for it, and
//! the green creature in hand had no green left.
//!
//! Every payment goes through the click path (`activate_card`, the cast, the
//! window's payment), for each way the client can pay: the net or the
//! heuristic, with and without the game's format (`Duel::mana_format`).

use super::*;
use baylee_ai::mana::Payment;
use baylee_core::generated::subtypes::creature as kind;
use baylee_core::preset::FormatId;

/// Plays Cavern of Souls naming Elf, then casts `cast` through the click.
/// With `early` the Cavern is the seat's first land (the lowest object id,
/// which is what breaks the planner's ties), else it is played last onto
/// `lands`. Returns whether Elvish Visionary, `{1}{G}`, is lit afterwards.
fn green_left_after(
    cast: &str,
    lands: usize,
    early: bool,
    format: Option<FormatId>,
    mode: Payment,
) -> bool {
    let lands: Vec<&str> = vec!["Mountain"; lands];
    let mut hand = vec!["Cavern of Souls", cast, "Elvish Visionary"];
    let mut table = if early {
        hand.extend(&lands);
        Table::open("Mountain", &hand, &[], &[])
    } else {
        Table::open("Mountain", &hand, &lands, &[])
    };
    let cavern = table.card("Cavern of Souls");
    table.apply(PlayerAction::PlayLand { card: cavern });
    table.apply(PlayerAction::ChooseSubtype(kind::ELF));
    if early {
        for n in 0..lands.len() as u32 {
            table.play_to_my_main(3 + 2 * n);
            let land = table.card("Mountain");
            table.apply(PlayerAction::PlayLand { card: land });
        }
        table.play_to_my_main(3 + 2 * lands.len() as u32);
    }
    table.duel.mana_format = format.map(|f| f as u8);
    table.duel.mana_payment = mode;
    let cast = table.card(cast);
    assert!(table.lit(cast), "the cast creature is payable");
    table.click_and_cast(cast, &mut nothing);
    table.resolve(&mut nothing);
    let visionary = table.card("Elvish Visionary");
    table.lit(visionary)
}

fn every_way(check: impl Fn(Option<FormatId>, Payment)) {
    for format in [
        None,
        Some(FormatId::Commander),
        Some(FormatId::Highlander),
        Some(FormatId::Freeform),
    ] {
        for mode in [Payment::Net, Payment::Heuristic] {
            check(format, mode);
        }
    }
}

/// Cavern and three Mountains, a `{2}` Construct cast first: two Mountains
/// pay it and the Cavern's green and the third Mountain pay the Elf.
#[test]
fn a_colourless_creature_is_not_paid_with_the_cavern_that_the_elf_needs() {
    for early in [true, false] {
        every_way(|format, mode| {
            assert!(
                green_left_after("Steel Overseer", 3, early, format, mode),
                "early={early} {format:?} {}: the Cavern's green was spent on {{2}}",
                mode.name()
            );
        });
    }
}

/// The same with a coloured cost: `{1}{R}` is the Mountain's red and a
/// second Mountain, never the Cavern's `{C}`.
#[test]
fn a_red_creature_is_not_paid_with_the_cavern_that_the_elf_needs() {
    for early in [true, false] {
        every_way(|format, mode| {
            assert!(
                green_left_after("Goblin Piker", 3, early, format, mode),
                "early={early} {format:?} {}: the Cavern's green was spent on {{1}}{{R}}",
                mode.name()
            );
        });
    }
}

/// With only two Mountains the Cavern must pay: the first creature is still
/// cast, which is all the keeping back may cost.
#[test]
fn the_cavern_still_pays_when_nothing_else_can() {
    let mut table = Table::open(
        "Mountain",
        &["Cavern of Souls", "Steel Overseer", "Elvish Visionary"],
        &["Mountain"],
        &[],
    );
    let cavern = table.card("Cavern of Souls");
    table.apply(PlayerAction::PlayLand { card: cavern });
    table.apply(PlayerAction::ChooseSubtype(kind::ELF));
    let overseer = table.card("Steel Overseer");
    assert!(table.lit(overseer), "a Mountain and the Cavern pay {{2}}");
    table.click_and_cast(overseer, &mut nothing);
}
