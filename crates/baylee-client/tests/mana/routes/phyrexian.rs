//! Colour or 2 life (CR 107.4f), against an engine that takes the life
//! without a word wherever nothing else is open: no press of this client's
//! may spend life the player did not choose on the pay row, and the engine's
//! own question is never asked a second time.

use super::*;
use baylee_client_core::i18n::{Phrase, Refusal};

impl Table {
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

impl Table {
    /// Taps `name` by hand, its mana left floating.
    fn float(&mut self, name: &str) {
        let source = self.mine(name)[0];
        self.apply(PlayerAction::ActivateManaAbility { source });
    }

    /// Something was refused because its price is not certain, and nothing
    /// left for the engine.
    fn unclear(&mut self) {
        assert!(self.duel.take_outbox().is_empty(), "nothing goes out");
        assert_eq!(
            self.duel.last_error,
            Some(Refusal::Said(Phrase::PhyrexianUnclear))
        );
    }
}

/// Suppression Field makes Immolating Souleater's `{R/P}` cost `{2}{R/P}`.
/// With `{R}{G}` floating the red would go into the tax and the engine would
/// take 2 life without a word: the row asks for the whole price instead.
#[test]
fn a_tax_on_abilities_is_part_of_the_price() {
    let mut table = Table::open(
        "Forest",
        &[],
        &["Immolating Souleater", "Mountain", "Forest"],
        &["Suppression Field"],
    );
    table.float("Mountain");
    table.float("Forest");
    let souleater = table.mine("Immolating Souleater")[0];
    table.click(souleater);
    assert_eq!(
        table.duel.draft_cost().map(|cost| cost.generic_total()),
        Some(2)
    );
    table.refused();
    assert!(table.duel.switch_life(0));
    table.confirm();
    assert_eq!((table.stack_len(), table.life()), (1, 18));
}

/// The same tax paid in full, with lands and with mana made by hand.
#[test]
fn a_taxed_ability_is_paid_with_mana_alone() {
    for floating in [false, true] {
        let mut table = Table::open(
            "Forest",
            &[],
            &["Immolating Souleater", "Mountain", "Mountain", "Mountain"],
            &["Suppression Field"],
        );
        if floating {
            for source in table.mine("Mountain") {
                table.apply(PlayerAction::ActivateManaAbility { source });
            }
        }
        let souleater = table.mine("Immolating Souleater")[0];
        table.click(souleater);
        table.confirm();
        assert_eq!(table.stack_len(), 1, "floating: {floating}");
        assert_eq!((table.life(), table.untapped("Mountain")), (20, 0));
    }
}

/// Tithe Taker taxes on its controller's turn only: on this seat's own the
/// red that floats is the whole price.
#[test]
fn a_tax_that_does_not_apply_is_not_asked_for() {
    let mut table = Table::open(
        "Forest",
        &[],
        &["Immolating Souleater", "Mountain"],
        &["Tithe Taker"],
    );
    table.float("Mountain");
    let souleater = table.mine("Immolating Souleater")[0];
    table.click(souleater);
    table.confirm();
    assert_eq!((table.stack_len(), table.life()), (1, 20));
}

/// Training Grounds takes `{2}` off Bonded Herdbeast's `{4}{R/P}`: the price
/// the engine named before the taps still holds after them.
#[test]
fn a_reduced_ability_is_paid_at_the_price_it_was_armed_at() {
    let mut table = Table::open(
        "Forest",
        &[],
        &[
            "Bonded Herdbeast",
            "Training Grounds",
            "Mountain",
            "Forest",
            "Forest",
        ],
        &[],
    );
    let herdbeast = table.mine("Bonded Herdbeast")[0];
    table.click(herdbeast);
    table.confirm();
    assert_eq!(table.stack_len(), 1);
    assert_eq!((table.life(), table.untapped("Mountain")), (20, 0));
}

/// A way out of an armed card, and what it is called.
type WayOut<'a> = (&'a str, &'a dyn Fn(&mut Table));

/// Life switched on is said about one arming. Every way out of it forgets
/// it: the same card clicked again starts from its mana.
#[test]
fn every_way_out_forgets_the_life_that_was_chosen() {
    use baylee_client::input::{activate_card, armed_keys, disarm};
    use baylee_client::keys::Fired;
    use baylee_client_core::prefs::Action;

    let esc = |table: &mut Table| {
        // The first press takes the corrections back, the next the deed.
        for _ in 0..2 {
            assert!(armed_keys(
                Fired::of_actions(&[Action::Cancel]),
                &mut table.duel
            ));
        }
    };
    let another = |table: &mut Table| {
        let shot = table.card("Gut Shot");
        table.click(shot);
    };
    let elsewhere = |table: &mut Table| {
        let bears = table
            .view()
            .battlefield
            .iter()
            .find(|o| o.name.as_ref() == "Grizzly Bears")
            .expect("the bears")
            .id;
        activate_card(&mut table.duel, bears);
        assert!(table.duel.armed.is_none());
    };
    let ways: [WayOut; 4] = [
        ("the row's cross", &|table| disarm(&mut table.duel)),
        ("Esc", &esc),
        ("another card", &another),
        ("a click elsewhere", &elsewhere),
    ];
    for (way, leave) in ways {
        let mut table = Table::open(
            "Forest",
            &["Dismember", "Gut Shot"],
            &["Swamp", "Swamp", "Mountain"],
            &["Grizzly Bears"],
        );
        let dismember = table.card("Dismember");
        table.click(dismember);
        assert!(table.duel.switch_life(1));
        leave(&mut table);
        table.click(dismember);
        assert_eq!(table.duel.pay_staged.by_life(), 0, "{way}");
        table.confirm();
        assert_eq!((table.stack_len(), table.life()), (1, 20), "{way}");
    }
}

/// An offer whose price nothing here explains is refused in words, by
/// whichever road it comes: the engine might settle its symbol with life.
#[test]
fn a_symbol_nobody_settled_is_never_sent() {
    let mut table = Table::open("Forest", &["Gut Shot"], &["Immolating Souleater"], &[]);
    let souleater = table.mine("Immolating Souleater")[0];
    let shot = table.card("Gut Shot");
    table.duel.submit(PlayerAction::ActivateAbility {
        source: souleater,
        ability_index: 0,
    });
    table.unclear();
    table.duel.submit(PlayerAction::CastSpell { card: shot });
    table.unclear();

    // Offered for life the view does not show: no price explains it.
    for seat in &mut table.duel.view.as_mut().expect("synced").seats {
        seat.life = 1;
    }
    for object in [souleater, shot] {
        baylee_client::input::activate_card(&mut table.duel, object);
        if table.duel.armed.is_some() {
            baylee_client::input::fire_armed(&mut table.duel);
        }
        table.unclear();
        baylee_client::input::disarm(&mut table.duel);
        table.duel.last_error = None;
    }
}

/// Dismember with a Mana Confluence for its `{1}`: 4 life for the symbols
/// and 1 for the land. At 5 it takes the last one and the row says so, at 4
/// it cannot be paid.
#[test]
fn the_life_a_land_costs_is_counted() {
    use baylee_client_core::phyrexian::Tone;
    for (life, both) in [(5, true), (4, false)] {
        let mut deal = preset(
            "Forest",
            &["Dismember"],
            &["Mana Confluence"],
            &["Grizzly Bears"],
        );
        deal.seats[0].starting_life = Some(life);
        let mut table = Table::dealt(&deal);
        let dismember = table.card("Dismember");
        table.click(dismember);
        assert!(table.duel.switch_life(0));
        let readout = table.duel.life_readout().expect("a readout");
        assert_eq!(readout.before - readout.after, 3, "2 and the land's 1");
        assert!(table.duel.switch_life(1));
        let readout = table.duel.life_readout().expect("a readout");
        if both {
            assert_eq!((readout.after, readout.tone()), (0, Tone::Last));
        } else {
            assert_eq!(table.duel.pay_staged.by_life(), 0b01);
            assert_eq!(
                table.duel.last_error,
                Some(Refusal::Said(Phrase::PhyrexianNoLife))
            );
        }
    }
}
