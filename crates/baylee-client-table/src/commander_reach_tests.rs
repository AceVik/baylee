use super::*;
use baylee_client_core::test_support::{ViewBuilder, token};
use baylee_core::mana::ManaColor;
use baylee_engine::choice::GRANTED_ABILITY;

/// `n` lands that each make one mana of any colour, and the engine
/// offering every one of them.
///
/// Any-colour sources on purpose: what is under test is whether the
/// command zone is *looked at*, and a test that also had to get the
/// colours right would fail for two reasons and say one.
pub fn table_with(lands: usize, commander_casts: u32) -> Duel {
    let mut objects = Vec::new();
    for slot in 0..lands {
        let mut land = token(100 + slot as u32, 0, "Wastes", 0, 0);
        land.types = baylee_core::types::TypeSet::LAND;
        land.power = None;
        land.toughness = None;
        land.granted_mana = Some(baylee_view::GrantedMana {
            slot: 0,
            colors: vec![
                ManaColor::White,
                ManaColor::Blue,
                ManaColor::Black,
                ManaColor::Red,
                ManaColor::Green,
            ],
            amount: 1,
        });
        objects.push(land);
    }
    let ids: Vec<_> = objects.iter().map(|o| o.id).collect();
    let mut commander = crate::registry_printed(7, 0, "Katara, the Fearless");
    commander.commander = true;
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, objects)
        .with_command(0, vec![commander.clone()])
        .with_commanders(0, &[&commander])
        .build();
    view.seats[0].commanders[0].casts = commander_casts;
    // The engine lists a commander it would cast once paid as payable.
    let legal = baylee_engine::choice::LegalActions {
        can_pass: true,
        abilities: ids.iter().map(|id| (*id, GRANTED_ABILITY)).collect(),
        mana_abilities: ids,
        payable: vec![commander.id],
        ..baylee_engine::choice::LegalActions::default()
    };
    Duel {
        interaction: Some(baylee_client_core::interaction::Interaction::new(
            baylee_engine::choice::Pending::Priority {
                player: PlayerId::new(0),
                legal: Box::new(legal),
            },
            PlayerId::new(0),
        )),
        view: Some(view),
        ..Default::default()
    }
}

/// The commander is a card this client will tap lands for.
///
/// It was not, and that is the whole of "I cannot play my commander":
/// `reachable` read `view.hand` and nothing else, so the one card a
/// commander deck is built around was never in it. With the mana not
/// already floating the engine has not offered the card either, so a
/// click found no action, no ability and no selection — and fell through
/// to the last branch of `activate_card`, which opens the zone browser.
/// Pressing the commander opened a panel about the commander.
#[test]
fn a_commander_in_the_command_zone_is_reachable() {
    let duel = table_with(3, 0);
    let reach = reachable(&duel);
    let commander = duel.view.as_ref().unwrap().seats[0].commanders[0].object;
    assert!(
        reach.contains(&commander),
        "three lands pay {{G}}{{W}}{{U}} and the commander was not offered: {reach:?}"
    );
    assert!(
        mana_for(&duel, commander).is_some(),
        "and the plan that click would run has to exist too, or the card \
         lights up and then does nothing"
    );
}

/// And CR 903.8's tax is part of what it costs.
///
/// A commander cast once already needs `{2}` more. Three lands paid for
/// it the first time and must not the second, or the client offers a
/// plan the engine refuses — which is the failure mode the mana planner
/// exists to avoid, not one to introduce at a new door.
#[test]
fn the_commander_tax_is_part_of_what_the_client_plans_for() {
    let once = table_with(3, 1);
    let commander = once.view.as_ref().unwrap().seats[0].commanders[0].object;
    assert!(
        !reachable(&once).contains(&commander),
        "three lands do not pay {{G}}{{W}}{{U}} plus the {{2}} tax"
    );
    assert!(
        reachable(&table_with(5, 1)).contains(&commander),
        "and five do"
    );
}

/// Sigarda's Aid on the battlefield, as a permanent that grants flash by a
/// filter (`Modifier::GrantFlash`), for the command zone and the graveyard
/// paths of `reachable`.
fn with_a_flash_grant(duel: &mut Duel) {
    let mut aid = token(60, 0, "Sigarda's Aid", 0, 0);
    aid.types = baylee_core::types::TypeSet::ENCHANTMENT;
    aid.power = None;
    aid.toughness = None;
    aid.rules = Some(baylee_view::RulesFace {
        card: baylee_core::generated::index::SIGARDA_S_AID,
        face: 0,
    });
    duel.view.as_mut().expect("the view").battlefield.push(aid);
}

/// On another player's turn a sorcery-speed commander is not reached for;
/// with a flash grant by filter in play the engine's `payable`, which asked
/// the timing with the grant, lets it through, as it does a hand card
/// (deb2677718). The command zone was one of the paths left out.
#[test]
fn a_flash_grant_by_filter_reaches_a_commander_on_another_turn() {
    let mut duel = table_with(3, 0);
    duel.view.as_mut().expect("the view").active = PlayerId::new(1);
    let commander = duel.view.as_ref().unwrap().seats[0].commanders[0].object;
    // The engine does not list a sorcery-speed commander on another turn.
    let mut legal = duel
        .interaction
        .as_ref()
        .and_then(baylee_client_core::interaction::Interaction::legal_actions)
        .expect("a priority")
        .clone();
    let offered = legal.payable.clone();
    legal.payable.clear();
    duel.interaction = Some(baylee_client_core::interaction::Interaction::new(
        baylee_engine::choice::Pending::Priority {
            player: PlayerId::new(0),
            legal: Box::new(legal.clone()),
        },
        PlayerId::new(0),
    ));
    assert!(
        !reachable(&duel).contains(&commander),
        "a creature commander is cast at sorcery speed"
    );
    // With the grant in play the engine names it again.
    with_a_flash_grant(&mut duel);
    legal.payable = offered;
    duel.interaction = Some(baylee_client_core::interaction::Interaction::new(
        baylee_engine::choice::Pending::Priority {
            player: PlayerId::new(0),
            legal: Box::new(legal),
        },
        PlayerId::new(0),
    ));
    assert!(reachable(&duel).contains(&commander));
}

/// The same for a card the engine offers out of the seat's graveyard: the
/// graveyard path read printed flash only.
#[test]
fn a_flash_grant_by_filter_reaches_a_graveyard_card_on_another_turn() {
    let mut duel = table_with(3, 0);
    let view = duel.view.as_mut().expect("the view");
    view.active = PlayerId::new(1);
    let card = view.command[0].remove(0);
    view.seats[0].commanders.clear();
    let id = card.id;
    view.graveyards[0].push(card);
    assert!(!reachable(&duel).contains(&id));
    with_a_flash_grant(&mut duel);
    assert!(reachable(&duel).contains(&id));
}
