//! Colour or 2 life (CR 107.4f), against an engine that takes the life
//! without a word wherever nothing else is open: no press of this client's
//! may spend life the player did not choose on the pay row, and the engine's
//! own question is never asked a second time.

use super::*;
use baylee_client_core::i18n::{Phrase, Refusal};

impl Table {
    fn life(&self) -> i32 {
        self.view().seat(ME).expect("seat 0").life
    }

    fn untapped(&self, name: &str) -> usize {
        self.view()
            .battlefield
            .iter()
            .filter(|o| o.controller == ME && o.name.as_ref() == name && !o.status.is_tapped())
            .count()
    }

    /// One press of the confirm key, and everything this client sends for
    /// it. A question left over is one the player would be asked again.
    fn confirm(&mut self) {
        baylee_client::input::fire_armed(&mut self.duel);
        for _ in 0..40 {
            baylee_client::advance_mana_run(&mut self.duel);
            baylee_client::take_the_chosen_cast_mode(&mut self.duel);
            baylee_client::take_the_chosen_life(&mut self.duel);
            let sent = self.duel.take_outbox();
            if sent.is_empty() {
                match self.engine.pending().clone() {
                    Pending::YesNo { prompt, .. } => panic!("asked again: {prompt:?}"),
                    pending @ Pending::ChooseTargets { .. } => {
                        let answer = fallback(self.view(), &pending).expect("an answer");
                        self.apply(answer);
                        continue;
                    }
                    _ => return,
                }
            }
            for action in sent {
                self.apply(action);
            }
        }
        panic!("the deed never ended");
    }

    fn click(&mut self, object: ObjectId) {
        baylee_client::input::activate_card(&mut self.duel, object);
        assert!(self.duel.armed.is_some(), "the click arms a payment");
    }

    /// A Pay that must send nothing and say why.
    fn refused(&mut self) {
        let before = self.life();
        baylee_client::input::fire_armed(&mut self.duel);
        assert!(self.duel.take_outbox().is_empty(), "nothing goes out");
        assert!(self.duel.mana_run.is_none());
        assert!(self.duel.armed.is_some(), "the payment still stands");
        assert_eq!(
            self.duel.last_error,
            Some(Refusal::Said(Phrase::PhyrexianShort))
        );
        assert_eq!(self.life(), before);
    }
}

/// Gut Shot, `{R/P}`, castable for life alone. Beside a Mountain the red is
/// tapped for and the life stays.
#[test]
fn an_untapped_mountain_pays_and_not_the_life() {
    let mut table = Table::open("Forest", &["Gut Shot"], &["Mountain"], &[]);
    let shot = table.card("Gut Shot");
    table.click(shot);
    table.confirm();
    assert_eq!(table.stack_len(), 1);
    assert_eq!((table.life(), table.untapped("Mountain")), (20, 0));
}

/// With no red at all two presses in a row spend nothing; one switch does.
#[test]
fn without_the_colour_two_presses_spend_no_life() {
    let mut table = Table::open("Forest", &["Gut Shot"], &["Forest"], &[]);
    let shot = table.card("Gut Shot");
    table.click(shot);
    table.refused();
    table.refused();
    assert!(table.duel.switch_life(0));
    table.confirm();
    assert_eq!(table.stack_len(), 1);
    assert_eq!((table.life(), table.untapped("Forest")), (18, 1));
}

/// Life chosen over a red that was there: the Mountain stays untapped.
#[test]
fn life_is_paid_where_the_player_says_so() {
    let mut table = Table::open("Forest", &["Gut Shot"], &["Mountain"], &[]);
    let shot = table.card("Gut Shot");
    table.click(shot);
    assert!(table.duel.switch_life(0));
    table.confirm();
    assert_eq!(table.stack_len(), 1);
    assert_eq!((table.life(), table.untapped("Mountain")), (18, 1));
}

/// Red floating: both ways are open, and the engine's question about it is
/// answered with the mana.
#[test]
fn floating_mana_pays_the_symbol() {
    let mut table = Table::open("Forest", &["Gut Shot"], &["Mountain"], &[]);
    let mountain = table.mine("Mountain")[0];
    table.apply(PlayerAction::ActivateManaAbility { source: mountain });
    let shot = table.card("Gut Shot");
    table.click(shot);
    table.confirm();
    assert_eq!(table.stack_len(), 1);
    assert_eq!(table.life(), 20);
}

/// Dismember, `{1}{B/P}{B/P}`: each symbol is settled on its own, and a cast
/// paid in its own window carries the answers there.
#[test]
fn each_symbol_is_settled_on_its_own() {
    for (switches, life, swamps) in [(&[][..], 20, 0), (&[1][..], 18, 1), (&[0, 1][..], 16, 2)] {
        let mut table = Table::open(
            "Forest",
            &["Dismember"],
            &["Swamp", "Swamp", "Mountain"],
            &["Grizzly Bears"],
        );
        let dismember = table.card("Dismember");
        table.click(dismember);
        for &symbol in switches {
            assert!(table.duel.switch_life(symbol));
        }
        table.confirm();
        assert_eq!(table.stack_len(), 1, "{switches:?}");
        assert_eq!(
            (table.life(), table.untapped("Swamp")),
            (life, swamps),
            "{switches:?}"
        );
    }
}

/// Dismember beside a Mountain alone, at 20 life: lit, since a Mountain and
/// 4 life pay it, and cast once the player has said so for both symbols.
#[test]
fn a_mountain_and_four_life_pay_dismember() {
    let mut table = Table::open(
        "Mountain",
        &["Dismember"],
        &["Mountain"],
        &["Grizzly Bears"],
    );
    let dismember = table.card("Dismember");
    assert!(table.lit(dismember));
    table.click(dismember);
    table.refused();
    assert!(table.duel.step_life());
    table.refused();
    assert!(table.duel.step_life());
    table.confirm();
    assert_eq!(table.stack_len(), 1);
    assert_eq!((table.life(), table.untapped("Mountain")), (16, 0));
}

/// One Swamp for two black symbols: the click lights the taps there are and
/// waits for the other symbol.
#[test]
fn the_symbol_nothing_pays_waits_for_the_player() {
    let mut table = Table::open(
        "Forest",
        &["Dismember"],
        &["Swamp", "Mountain"],
        &["Grizzly Bears"],
    );
    let dismember = table.card("Dismember");
    assert!(table.lit(dismember));
    table.click(dismember);
    table.refused();
    assert_eq!(table.duel.drafted_steps().len(), 2, "both lands stay lit");
    assert!(table.duel.step_life(), "the key switches the first symbol");
    table.confirm();
    assert_eq!(table.stack_len(), 1);
    assert_eq!(table.life(), 18);
}

/// Immolating Souleater's `{R/P}: +1/+0`, offered by the engine for life
/// alone: the same draft, the same rule.
#[test]
fn an_ability_is_paid_as_a_spell_is() {
    let mut table = Table::open("Forest", &[], &["Immolating Souleater", "Mountain"], &[]);
    let souleater = table.mine("Immolating Souleater")[0];
    table.click(souleater);
    table.confirm();
    assert_eq!(table.stack_len(), 1);
    assert_eq!((table.life(), table.untapped("Mountain")), (20, 0));

    // Again, with the Mountain spent: nothing until the switch is thrown.
    table.click(souleater);
    table.refused();
    assert!(table.duel.switch_life(0));
    table.confirm();
    assert_eq!(table.stack_len(), 2);
    assert_eq!(table.life(), 18);
}

/// An ability whose generic mana is missing and whose colour is not there is
/// offered too, the symbol open (Bonded Herdbeast's `{4}{R/P}`).
#[test]
fn an_ability_short_of_its_colour_is_still_offered() {
    let mut table = Table::open(
        "Forest",
        &[],
        &["Bonded Herdbeast", "Forest", "Forest", "Forest", "Forest"],
        &[],
    );
    let herdbeast = table.mine("Bonded Herdbeast")[0];
    assert!(table.duel.ability_reach.contains(&herdbeast));
    table.click(herdbeast);
    table.refused();
    assert!(table.duel.switch_life(0));
    table.confirm();
    assert_eq!(table.stack_len(), 1);
    assert_eq!((table.life(), table.untapped("Forest")), (18, 0));
}

/// Life that is not there is refused at the switch, and the total before
/// and after is what the row says.
#[test]
fn the_switch_knows_the_life_total() {
    let mut deal = preset(
        "Forest",
        &["Dismember"],
        &["Swamp", "Mountain"],
        &["Grizzly Bears"],
    );
    deal.seats[0].starting_life = Some(3);
    let mut table = Table::dealt(&deal);
    let dismember = table.card("Dismember");
    table.click(dismember);
    assert!(table.duel.switch_life(0));
    let life = table.duel.life_readout().expect("a readout");
    assert_eq!((life.before, life.after), (3, 1));
    assert!(
        table.duel.switch_life(1),
        "the press is spent on saying why"
    );
    assert_eq!(
        table.duel.last_error,
        Some(Refusal::Said(Phrase::PhyrexianNoLife))
    );
    assert_eq!(table.duel.pay_staged.by_life(), 0b01);
    table.confirm();
    assert_eq!((table.stack_len(), table.life()), (1, 1));
}
