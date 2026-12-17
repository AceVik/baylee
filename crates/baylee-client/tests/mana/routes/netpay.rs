//! #614: a card the pool cannot pay for yet is cast first and paid in the
//! window the cast opens, and the lands tapped there are the lands the player
//! was shown armed: the Mana-AI's pick where the net chose, not the
//! heuristic's own suggestion for the window. A draft the player touched
//! stays theirs.

use super::*;
use baylee_ai::mana::model::{Model, contrary, contrary3};
use baylee_ai::mana::{Engine as ManaEngine, Payment};
use baylee_core::generated::subtypes::creature as kind;
use baylee_core::preset::FormatId;
use baylee_view::ObjectStatus;
use std::collections::BTreeSet;

/// The formats a table says it is played in, none included.
const FORMATS: [Option<FormatId>; 4] = [
    None,
    Some(FormatId::Commander),
    Some(FormatId::Highlander),
    Some(FormatId::Freeform),
];

/// Seat 0's untapped lands.
fn untapped_lands(table: &Table) -> BTreeSet<ObjectId> {
    table
        .view()
        .battlefield
        .iter()
        .filter(|o| o.controller == ME && !o.status.contains(ObjectStatus::TAPPED))
        .filter(|o| o.types.contains(baylee_core::types::TypeSet::LAND))
        .map(|o| o.id)
        .collect()
}

fn sources(plan: &baylee_client_core::manaplan::Plan) -> BTreeSet<ObjectId> {
    plan.steps.iter().map(|step| step.source).collect()
}

/// Arms `plan` for the cast of `card` as a click on it would.
fn arm(table: &mut Table, card: ObjectId, plan: baylee_client_core::manaplan::Plan) {
    table.duel.armed = Some(baylee_client::Armed {
        object: card,
        deed: baylee_client::Deed::Run {
            plan,
            then: baylee_client::RunEnd::Cast,
        },
    });
    // As the arming click leaves it: the draft is kept for this payment.
    table.duel.refresh_owed_plan();
}

/// What a click on `card` arms, and which of seat 0's lands the click then
/// taps for the cast. Everything through the click path.
fn armed_and_tapped(table: &mut Table, card: ObjectId) -> (BTreeSet<ObjectId>, BTreeSet<ObjectId>) {
    baylee_client::input::activate_card(&mut table.duel, card);
    if table.duel.cast_menu.is_some() {
        baylee_client::input::pick_choice(&mut table.duel, 0);
    }
    let Some(baylee_client::Armed {
        deed: baylee_client::Deed::Run { plan, .. },
        ..
    }) = table.duel.armed.as_ref()
    else {
        panic!("the click armed no payment: {:?}", table.duel.armed);
    };
    let armed = sources(plan);
    let plan = plan.clone();
    let tapped = fire_and_tapped(table, card, plan);
    (armed, tapped)
}

/// Fires what is armed (`plan`, for `card`) and returns the lands it taps.
fn fire_and_tapped(
    table: &mut Table,
    card: ObjectId,
    plan: baylee_client_core::manaplan::Plan,
) -> BTreeSet<ObjectId> {
    let before = untapped_lands(table);
    arm(table, card, plan);
    baylee_client::input::fire_armed(&mut table.duel);
    for _ in 0..40 {
        if table.stack_len() > 0 {
            break;
        }
        baylee_client::advance_mana_run(&mut table.duel);
        baylee_client::take_the_chosen_cast_mode(&mut table.duel);
        let sent = table.duel.take_outbox();
        assert!(
            !sent.is_empty() || table.duel.last_error.is_none(),
            "the run stopped: {:?}",
            table.engine.pending()
        );
        for action in sent {
            table.apply(action);
        }
    }
    assert!(table.stack_len() > 0, "the spell never reached the stack");
    before.difference(&untapped_lands(table)).copied().collect()
}

/// Two lands of different classes that pay a `{G}` creature alike, the spell
/// payable but not castable: cast first.
fn nacatl_table(mode: Payment, format: Option<FormatId>) -> (Table, ObjectId) {
    let mut table = Table::open(
        "Mountain",
        &["Wild Nacatl"],
        &["Forest", "Snow-Covered Forest"],
        &[],
    );
    table.duel.mana_format = format.map(|f| f as u8);
    table.duel.mana_payment = mode;
    let card = table.card("Wild Nacatl");
    assert!(table.lit(card), "Wild Nacatl is payable");
    let Pending::Priority { legal, .. } = table.engine.pending() else {
        panic!("priority")
    };
    assert!(
        !legal.castable.contains(&card) && legal.payable.contains(&card),
        "payable, not castable: it is cast first"
    );
    (table, card)
}

/// A net that never picks the heuristic's payment where one ties with it: the
/// lands tapped are the net's, which the heuristic's suggestion for the
/// window would not have been.
#[test]
fn the_lands_tapped_are_the_net_s_pick_not_the_windows_suggestion() {
    // A local engine, not the process's: other tests of this binary click.
    let mut engine = ManaEngine::with(Model::unverified(&contrary(16)));
    for format in FORMATS.into_iter().flatten() {
        let (mut table, card) = nacatl_table(Payment::Net, Some(format));
        let heuristic = sources(&baylee_client::mana_for(&table.duel, card).expect("a plan"));
        let picked =
            baylee_client::mana_ai::to_play_with(&mut engine, &table.duel, card).expect("a plan");
        assert_ne!(
            sources(&picked),
            heuristic,
            "{format:?}: the net chose another payment"
        );
        let tapped = fire_and_tapped(&mut table, card, picked.clone());
        assert_eq!(
            tapped,
            sources(&picked),
            "{format:?}: what was tapped is what was armed"
        );
    }
}

/// The same with the switch on the heuristic: what was armed is tapped.
#[test]
fn the_heuristic_s_armed_payment_is_tapped_as_armed() {
    for format in FORMATS {
        let (mut table, card) = nacatl_table(Payment::Heuristic, format);
        let (armed, tapped) = armed_and_tapped(&mut table, card);
        assert_eq!(tapped, armed, "{format:?}");
    }
}

/// A payment the player edited is theirs: the tap they chose, not the net's.
#[test]
fn a_draft_the_player_edited_is_paid_as_edited() {
    let mut engine = ManaEngine::with(Model::unverified(&contrary(16)));
    let (mut table, card) = nacatl_table(Payment::Net, Some(FormatId::Commander));
    let picked =
        baylee_client::mana_ai::to_play_with(&mut engine, &table.duel, card).expect("a plan");
    let armed = sources(&picked);
    arm(&mut table, card, picked);
    // The player takes the other land.
    let other = untapped_lands(&table)
        .into_iter()
        .find(|id| !armed.contains(id))
        .expect("the other land");
    let step = baylee_client_core::manaplan::Step {
        source: other,
        tap: baylee_client_core::manaplan::Tap::Intrinsic,
        color: None,
        second: None,
    };
    let before = untapped_lands(&table);
    assert!(table.duel.stage(step), "the draft takes the player's tap");
    // `stage` struck the armed one's twin out; the player's choice stands.
    baylee_client::input::fire_armed(&mut table.duel);
    for _ in 0..40 {
        if table.stack_len() > 0 {
            break;
        }
        baylee_client::advance_mana_run(&mut table.duel);
        for action in table.duel.take_outbox() {
            table.apply(action);
        }
    }
    let tapped: BTreeSet<ObjectId> = before
        .difference(&untapped_lands(&table))
        .copied()
        .collect();
    assert_eq!(tapped, BTreeSet::from([other]), "the player's tap, only it");
}

/// The shipped net, on the Cavern tables of the live report: in every format
/// what is tapped is what the click armed.
#[test]
fn the_shipped_net_taps_what_it_armed_in_every_format() {
    for format in FORMATS {
        for early in [true, false] {
            for cast in ["Steel Overseer", "Goblin Piker"] {
                let lands: Vec<&str> = vec!["Mountain"; 3];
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
                table.duel.mana_payment = Payment::Net;
                let spell = table.card(cast);
                let (armed, tapped) = armed_and_tapped(&mut table, spell);
                assert_eq!(
                    tapped, armed,
                    "{format:?} early={early} {cast}: tapped what was armed"
                );
            }
        }
    }
}

// ------------------------------------------------------- spells outside the hand

/// What a counts record says about `engine`'s last decisions.
fn asked(engine: &mut ManaEngine) -> (u32, u32, u32, u32) {
    use baylee_ai::mana::Outside;
    let counts = *engine.ledger().counts();
    (
        counts.decisions,
        counts.compared,
        counts.outside_of(Outside::NotFromHand),
        counts.outside_of(Outside::CostDiffers),
    )
}

/// A game where seat 0's commander is Isamaru, `{W}`, with `hand` and `mine`.
fn commander_table(hand: &[&str], mine: &[&str]) -> Table {
    let mut preset = preset("Plains", hand, mine, &[]);
    preset.seats[0].commanders = vec![named("Isamaru, Hound of Konda")];
    let mut table = Table::dealt(&preset);
    table.duel.mana_format = Some(FormatId::Commander as u8);
    table
}

fn commander(table: &Table) -> ObjectId {
    table.view().seats[0].commanders[0].object
}

/// The commander from the command zone, at tax 0 and again after it died: the
/// net is asked (the price it reads is the client's), and what is tapped is
/// what was armed, for a net that does not agree with the heuristic and for
/// the shipped one.
#[test]
fn a_commander_is_assessed_at_every_tax_and_tapped_as_armed() {
    // Once with the contrary net's pick fired and once with the shipped net's:
    // both are asked at every tax, and what is tapped is the fired one's pick.
    for fire_shipped in [false, true] {
        commander_at_every_tax(fire_shipped);
    }
}

fn commander_at_every_tax(fire_shipped: bool) {
    let mut table = commander_table(
        &["Lightning Bolt"],
        &["Plains", "Snow-Covered Plains", "Mountain", "Mountain"],
    );
    let mut contrary = ManaEngine::with(Model::unverified(&contrary3(16)));
    let mut shipped = ManaEngine::embedded();
    for tax in [0_u32, 2] {
        let card = commander(&table);
        assert_eq!(table.view().seats[0].commanders[0].casts * 2, tax);
        assert!(table.lit(card), "the commander is payable at tax {tax}");
        let heuristic = sources(&baylee_client::mana_for(&table.duel, card).expect("a plan"));
        let picked =
            baylee_client::mana_ai::to_play_with(&mut contrary, &table.duel, card).expect("a plan");
        let (decisions, compared, not_from_hand, differs) = asked(&mut contrary);
        assert_eq!(
            (decisions, compared, not_from_hand, differs),
            (tax / 2 + 1, tax / 2 + 1, 0, 0),
            "tax {tax}: the net was asked and the prices agree"
        );
        if tax == 0 {
            assert_ne!(sources(&picked), heuristic, "the net chose another payment");
        }
        // The shipped net is asked too, and what it armed is what is tapped.
        let shipped_pick =
            baylee_client::mana_ai::to_play_with(&mut shipped, &table.duel, card).expect("a plan");
        let (.., not_from_hand, differs) = asked(&mut shipped);
        assert_eq!((not_from_hand, differs), (0, 0), "tax {tax}: shipped net");
        assert_eq!(shipped.ledger().counts().compared, tax / 2 + 1);
        let fired = if fire_shipped { shipped_pick } else { picked };
        let tapped = fire_and_tapped(&mut table, card, fired.clone());
        assert_eq!(
            tapped,
            sources(&fired),
            "tax {tax}: tapped what was armed (shipped net fired: {fire_shipped})"
        );
        table.resolve(&mut nothing);
        if tax == 2 {
            break;
        }
        // Lightning Bolt sends it home: the tax grows by {2}.
        let isamaru = table.mine("Isamaru, Hound of Konda")[0];
        let bolt = table.card("Lightning Bolt");
        let mut aim = |_: &PlayerView, pending: &Pending| match pending {
            Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
                objects: vec![isamaru],
                players: vec![],
            }),
            // To the command zone, where the tax counts it.
            Pending::YesNo { .. } => Some(PlayerAction::YesNo(true)),
            _ => None,
        };
        table.click_and_cast(bolt, &mut aim);
        table.resolve(&mut aim);
        assert!(
            table.mine("Isamaru, Hound of Konda").is_empty(),
            "the commander died"
        );
        let turn = table.view().turn + 1;
        table.play_to_my_main(turn);
    }
}

/// Without a v3 net the command zone is the heuristic's, as it was.
#[test]
fn a_v2_net_leaves_the_command_zone_to_the_heuristic() {
    let table = commander_table(&[], &["Plains", "Snow-Covered Plains"]);
    let card = commander(&table);
    let mut v2 = ManaEngine::with(Model::fallback_v2());
    let heuristic = baylee_client::mana_for(&table.duel, card);
    assert_eq!(
        baylee_client::mana_ai::to_play_with(&mut v2, &table.duel, card),
        heuristic
    );
    let (_, compared, not_from_hand, _) = asked(&mut v2);
    assert_eq!((compared, not_from_hand), (0, 1));
}

/// A flashback from the graveyard, priced as the engine names it: the net is
/// asked with the price the client armed, and what is tapped is what was armed.
#[test]
fn a_flashback_is_assessed_and_tapped_as_armed() {
    let mut table = Table::open(
        "Mountain",
        &["Faithless Looting", "Mountain", "Mountain"],
        &["Mountain", "Mountain", "Mountain", "Mountain"],
        &[],
    );
    table.duel.mana_format = Some(FormatId::Commander as u8);
    let looting = table.card("Faithless Looting");
    table.click_and_cast(looting, &mut nothing);
    table.resolve(&mut nothing);
    let looting = table.card("Faithless Looting");
    assert!(table.lit(looting));
    let mut engine = ManaEngine::embedded();
    let picked =
        baylee_client::mana_ai::to_play_with(&mut engine, &table.duel, looting).expect("a plan");
    let (decisions, compared, not_from_hand, differs) = asked(&mut engine);
    assert_eq!(
        (decisions, compared, not_from_hand, differs),
        (1, 1, 0, 0),
        "the flashback was assessed at the client's price"
    );
    let tapped = fire_and_tapped(&mut table, looting, picked.clone());
    assert_eq!(tapped, sources(&picked));
}
