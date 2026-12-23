use super::*;
use baylee_client_core::i18n::Lang;
use baylee_client_core::interaction::Interaction;
use baylee_client_core::manaplan::Tap;
use baylee_client_core::test_support::{ViewBuilder, printed};
use baylee_core::ids::PlayerId;
use baylee_core::mana::ManaColor;
use baylee_engine::choice::{LegalActions, Pending, granted_ability};
use baylee_view::{GrantedMana, RulesFace, StackText};

const ANY: [ManaColor; 5] = [
    ManaColor::White,
    ManaColor::Blue,
    ManaColor::Black,
    ManaColor::Red,
    ManaColor::Green,
];

/// The grant of the one sentence of `card` that writes one, as the host
/// describes it to a seat that sees the grantor.
fn grant(card: &str, slot: u32) -> GrantSource {
    let index = baylee_cards::decks::by_name(card).expect(card);
    let abilities = baylee_cards::by_index(index)
        .expect(card)
        .abilities_for_face(0);
    let (at, written) = abilities
        .iter()
        .enumerate()
        .find_map(|(at, ability)| {
            baylee_cards::lines::grants_matching(ability, &mut 0, |_| true)
                .into_iter()
                .find_map(|(_, modifier)| Written::of(modifier))
                .map(|written| (u32::try_from(at).unwrap(), written))
        })
        .expect("the card grants an ability");
    let mana_ability = match written {
        Written::Plain { mana_ability, .. } => mana_ability,
        Written::Whole(definition) => definition.is_mana_ability(),
    };
    GrantSource {
        slot,
        mana_ability,
        source: Some(ObjectId::new(100 + slot, 0)),
        rules: Some(RulesFace {
            card: index,
            face: 0,
        }),
        text: baylee_cards::lines::ability_line(index, 0, at).map(|line| StackText {
            face: 0,
            line: line.line,
            of: line.of,
        }),
        taps: written
            .cost()
            .is_some_and(|cost| cost.parts.contains(&CostPart::TapSelf)),
        ..GrantSource::default()
    }
}

fn mana(card: &str, slot: u32, colors: &[ManaColor], amount: u8) -> GrantSource {
    GrantSource {
        mana: Some(GrantedMana {
            slot,
            colors: colors.to_vec(),
            amount,
        }),
        ..grant(card, slot)
    }
}

/// What a grantor this seat may not see leaves of its grant.
fn hidden(grant: GrantSource) -> GrantSource {
    GrantSource {
        source: None,
        rules: None,
        text: None,
        ability: None,
        ..grant
    }
}

/// `object` (a Grizzly Bears of mine) granted `grants`, each on offer.
fn granted(grants: Vec<GrantSource>) -> (PlayerView, Interaction, ObjectId) {
    let mut bears = printed(1, 0, "Grizzly Bears", 2);
    let id = bears.id;
    let abilities = grants
        .iter()
        .map(|grant| (id, granted_ability(grant.slot)))
        .collect();
    bears.grants = grants;
    let view = ViewBuilder::new(2).with_battlefield(0, [bears]).build();
    let interaction = Interaction::new(
        Pending::Priority {
            player: PlayerId::new(0),
            legal: Box::new(LegalActions {
                abilities,
                ..LegalActions::default()
            }),
        },
        PlayerId::new(0),
    );
    (view, interaction, id)
}

#[test]
fn copies_of_one_grant_are_one_and_what_reads_its_grantor_is_not() {
    let two = |card| same(&grant(card, 0), &grant(card, 1));
    assert!(two("Viridian Longbow"), "{{T}}: 1 damage, whoever's bow");
    assert!(
        !two("Deconstruction Hammer"),
        "each sacrifices the Hammer that granted it"
    );
    assert!(!same(
        &grant("Viridian Longbow", 0),
        &grant("Deconstruction Hammer", 1)
    ));
    let bow = grant("Viridian Longbow", 0);
    assert!(
        !same(&bow, &hidden(grant("Viridian Longbow", 1))),
        "nothing is known of a hidden grantor's ability"
    );
    let inherited = GrantSource {
        ability: Some(0),
        ..grant("Viridian Longbow", 1)
    };
    assert!(
        !same(&bow, &inherited),
        "a linked ability keeps its own card"
    );
}

#[test]
fn mana_is_compared_by_what_it_makes_and_not_by_who_grants_it() {
    let guide = mana("Great Divide Guide", 0, &ANY, 1);
    assert!(same(&guide, &mana("Chromatic Lantern", 1, &ANY, 1)));
    assert!(same(&guide, &hidden(mana("Chromatic Lantern", 1, &ANY, 1))));
    assert!(!same(&guide, &mana("Chromatic Lantern", 1, &ANY, 2)));
    assert!(!same(
        &guide,
        &mana("Chromatic Lantern", 1, &[ManaColor::Green], 1)
    ));
}

/// The walk [`Written::reads_its_grantor`] makes names each effect by hand.
/// This reads the whole pool's grants for a definition that mentions its
/// grantor by any other name.
#[test]
fn every_grant_that_mentions_its_grantor_is_known_to() {
    let (mut read, mut mention) = (0, 0);
    for def in baylee_cards::all() {
        for face in 0..def.faces.len() {
            for ability in def.abilities_for_face(face) {
                for written in baylee_cards::lines::grants_matching(ability, &mut 0, |_| true)
                    .into_iter()
                    .filter_map(|(_, modifier)| Written::of(modifier))
                {
                    read += 1;
                    let spelled = format!("{written:?}");
                    if spelled.contains("Grantor") || spelled.contains("GrantedSource") {
                        mention += 1;
                        assert!(
                            written.reads_its_grantor(),
                            "{}: {spelled}",
                            def.faces[face].name
                        );
                    }
                }
            }
        }
    }
    assert!(read > 200 && mention > 3, "{read} read, {mention} mention");
}

#[test]
fn a_permanent_lists_each_granted_ability_once() {
    let (view, interaction, id) = granted(vec![
        grant("Viridian Longbow", 0),
        grant("Deconstruction Hammer", 1),
        grant("Viridian Longbow", 2),
        grant("Deconstruction Hammer", 3),
    ]);
    let actions: Vec<u32> = super::super::options(Lang::En, &view, &interaction, id)
        .iter()
        .filter_map(|row| slot_of(&row.action))
        .collect();
    assert_eq!(actions, vec![0, 1, 3], "one bow, and each Hammer");
}

#[test]
fn only_equal_mana_grants_come_to_pips_alone_and_another_amount_stays_written() {
    let pips_and_rows = |grants| {
        let (view, interaction, id) = granted(grants);
        let options = super::super::options(Lang::En, &view, &interaction, id);
        let split = super::super::Split::of(&options);
        (split.pips, split.rows)
    };
    assert_eq!(
        pips_and_rows(vec![
            mana("Great Divide Guide", 0, &ANY, 1),
            mana("Great Divide Guide", 1, &ANY, 1),
            mana("Chromatic Lantern", 2, &ANY, 1),
        ]),
        (5, 0),
        "the click asks the colour and nothing else"
    );
    assert_eq!(
        pips_and_rows(vec![
            mana("Great Divide Guide", 0, &ANY, 1),
            mana("Chromatic Lantern", 1, &ANY, 2),
        ]),
        (5, 1),
        "one mana and two are two choices"
    );
}

#[test]
fn a_grant_moves_to_its_equal_when_its_grantor_leaves() {
    let (last, _, id) = granted(vec![
        mana("Great Divide Guide", 4, &ANY, 1),
        grant("Viridian Longbow", 5),
        mana("Chromatic Lantern", 6, &ANY, 1),
    ]);
    let (next, _, _) = granted(vec![mana("Chromatic Lantern", 6, &ANY, 1)]);
    let to = |slot| moved(&last, &next, id, granted_ability(slot));
    assert_eq!(to(4), Some(granted_ability(6)));
    assert_eq!(to(5), None, "nothing equal is left of the bow");
    assert_eq!(to(6), None, "still granted");
    assert_eq!(moved(&last, &next, id, 0), None, "printed, not granted");
}

/// The whole way through the duel: the tap lit and the deed armed point at
/// the surviving Guide once the view without the other arrives.
#[test]
fn what_is_armed_follows_the_grant_that_stays() {
    use baylee_client_core::manaplan::{Plan, Step};
    let (last, interaction, id) = granted(vec![
        mana("Great Divide Guide", 0, &ANY, 1),
        mana("Great Divide Guide", 1, &ANY, 1),
    ]);
    let step = |slot| Step {
        source: id,
        tap: Tap::Ability(granted_ability(slot)),
        color: Some(ManaColor::Red),
        second: None,
    };
    let mut duel = crate::Duel {
        interaction: Some(interaction),
        ..Default::default()
    };
    duel.receive_view(last);
    duel.armed = Some(crate::Armed {
        object: id,
        deed: crate::Deed::Ability(PlayerAction::ActivateAbility {
            source: id,
            ability_index: granted_ability(0),
        }),
    });
    duel.mana_run = Some(crate::ManaRun::new(
        Plan {
            steps: vec![step(0)],
            ..Default::default()
        },
        id,
        crate::RunEnd::Float,
    ));
    let (next, _, _) = granted(vec![mana("Great Divide Guide", 1, &ANY, 1)]);
    duel.receive_view(next);
    assert_eq!(
        duel.armed.as_ref().map(|armed| armed.deed.clone()),
        Some(crate::Deed::Ability(PlayerAction::ActivateAbility {
            source: id,
            ability_index: granted_ability(1),
        }))
    );
    assert_eq!(
        duel.mana_run.as_ref().unwrap().steps.front(),
        Some(&step(1))
    );
}
