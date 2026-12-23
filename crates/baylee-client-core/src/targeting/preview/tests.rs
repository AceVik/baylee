use super::*;
use crate::test_support::{ViewBuilder, token};
use baylee_core::{
    generated::index,
    ids::{CardIndex, ObjectId},
};
use baylee_view::RulesFace;

/// Counts nothing: only what the card prints is read.
fn printed(_: &Amount) -> Option<i64> {
    None
}

fn offer(card: CardIndex) -> (PlayerView, Interaction, Target) {
    let mut view = ViewBuilder::new(2)
        .with_battlefield(1, [token(1, 1, "Cat", 2, 4)])
        .build();
    let mut source = token(2, 0, "source", 1, 1);
    source.rules = Some(RulesFace { card, face: 0 });
    view.targeting = Some(TargetingContext {
        source,
        whole_spell: true,
        text: None,
        second: false,
        batch_count: 1,
        side: None,
    });
    let id = view.battlefield[0].id;
    let i = Interaction::new(
        Pending::ChooseTargets {
            player: view.seat,
            options: vec![id],
            player_options: vec![view.seat],
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        view.seat,
    );
    (view, i, Target::Object(id))
}

#[test]
fn growth_is_measured_from_current_values_and_does_not_make_a_pick() {
    let (view, i, target) = offer(index::GIANT_GROWTH);
    assert_eq!(
        Impact::read(&view, &i, target, &printed),
        Some(Impact::Stats {
            before: (2, 4),
            after: (5, 7),
            granted: 0,
            lethal: false,
        })
    );
    assert_eq!(i.pick_count(), 0);
    assert_eq!(view.battlefield[0].power, Some(2));
}

#[test]
fn an_activated_ability_requires_the_right_public_face_and_sentence() {
    let (mut view, i, target) = offer(index::PRODIGAL_SORCERER);
    let context = view.targeting.as_mut().expect("offer");
    context.whole_spell = false;
    context.text = Some(baylee_view::StackText {
        face: 0,
        line: 0,
        of: 1,
    });
    assert_eq!(
        Impact::read(&view, &i, target, &printed),
        Some(Impact::Damage {
            amount: 1,
            before: 4,
            after: 3,
            lethal: false,
        })
    );
    for (face, line, of) in [(1, 0, 1), (0, 1, 1), (0, 0, 2)] {
        view.targeting.as_mut().expect("offer").text =
            Some(baylee_view::StackText { face, line, of });
        assert_eq!(
            Impact::read(&view, &i, target, &printed),
            Some(Impact::Unknown)
        );
    }
}

#[test]
fn a_bolt_accounts_for_existing_damage_and_different_target_kinds() {
    let (mut view, i, target) = offer(index::LIGHTNING_BOLT);
    assert_eq!(
        Impact::read(&view, &i, Target::Player(view.seat), &printed),
        Some(Impact::Damage {
            amount: 3,
            before: 40,
            after: 37,
            lethal: false
        })
    );
    view.battlefield[0].damage = 1;
    assert_eq!(
        Impact::read(&view, &i, target, &printed),
        Some(Impact::Damage {
            amount: 3,
            before: 3,
            after: 0,
            lethal: true
        })
    );
    view.battlefield[0].keywords = K::INDESTRUCTIBLE.bits();
    assert!(
        !Impact::read(&view, &i, target, &printed)
            .expect("damage")
            .lethal()
    );
}

#[test]
fn indestructible_does_not_prevent_exile_or_return() {
    let (mut view, i, target) = offer(index::TERROR);
    assert_eq!(
        Impact::read(&view, &i, target, &printed),
        Some(Impact::Destroy)
    );
    view.battlefield[0].keywords = K::INDESTRUCTIBLE.bits();
    assert_eq!(
        Impact::read(&view, &i, target, &printed),
        Some(Impact::Protected)
    );
    for (card, impact) in [
        (index::SWORDS_TO_PLOWSHARES, Impact::Exile(Some(2))),
        (index::UNSUMMON, Impact::Return),
    ] {
        view.targeting.as_mut().expect("offer").source.rules = Some(RulesFace { card, face: 0 });
        assert_eq!(Impact::read(&view, &i, target, &printed), Some(impact));
    }
}

#[test]
fn hidden_missing_and_unrelated_sources_and_targets_never_supply_predictions() {
    let (mut view, i, target) = offer(index::GIANT_GROWTH);
    let source = view.targeting.as_ref().expect("offer").source.id;
    assert_eq!(
        Impact::read(&view, &i, Target::Object(source), &printed),
        None
    );
    view.targeting.as_mut().expect("offer").second = true;
    assert_eq!(
        Impact::read(&view, &i, target, &printed),
        Some(Impact::Unknown)
    );
    let context = view.targeting.as_mut().expect("offer");
    context.second = false;
    context.source.rules = None;
    assert_eq!(
        Impact::read(&view, &i, target, &printed),
        Some(Impact::Unknown)
    );
    view.targeting = None;
    assert_eq!(Impact::read(&view, &i, target, &printed), None);
}

/// The question a trigger of `card` asks, with the line its card prints it on.
fn trigger_offer(card: CardIndex, options: Vec<PublicObject>) -> (PlayerView, Interaction) {
    let line = baylee_cards::lines::ability_line(card, 0, 0).expect("printed");
    let ids = options.iter().map(|o| o.id).collect();
    let mut view = ViewBuilder::new(3).with_battlefield(1, options).build();
    let mut source = token(2, 0, "source", 2, 2);
    source.rules = Some(RulesFace { card, face: 0 });
    view.targeting = Some(TargetingContext {
        source,
        whole_spell: false,
        text: Some(baylee_view::StackText {
            face: 0,
            line: line.line,
            of: line.of,
        }),
        second: false,
        batch_count: 2,
        side: None,
    });
    let i = Interaction::new(
        Pending::ChooseTargets {
            player: view.seat,
            options: ids,
            player_options: view.seats.iter().map(|s| s.player).collect(),
            min: 0,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        view.seat,
    );
    (view, i)
}

const THEM: PlayerId = PlayerId::new(1);

/// Six Allies stand on the table.
const SIX: fn(&Amount) -> Option<i64> = |_| Some(6);

#[test]
fn hagra_diabolist_says_whose_life_goes_and_how_far_a_run_takes_it() {
    let (mut view, i) = trigger_offer(index::HAGRA_DIABOLIST, vec![]);
    view.seats[1].life = 20;
    let them = Target::Player(THEM);
    assert_eq!(
        Impact::read(&view, &i, them, &SIX),
        Some(Impact::LifeLoss {
            amount: 6,
            before: 20,
            after: 14
        })
    );
    assert_eq!(
        Impact::read(&view, &i, them, &printed),
        Some(Impact::Unknown),
        "a number nobody could count is not made up"
    );
    let four = [Pick::Seat(THEM); 4];
    let sum = |picks: &[Pick]| Tally::default().with(&view, &i, picks, &SIX);
    assert_eq!(sum(&four).hits().len(), 1);
    let hit = sum(&four).of(THEM).expect("hit");
    assert_eq!((hit.amount, hit.after()), (24, -4));
    assert!(hit.kills());
    assert!(!sum(&four[..3]).hits()[0].kills());
}

#[test]
fn tuktuk_scrapper_hits_only_for_an_artifact_it_destroys_and_once_for_each() {
    let ring = token(11, 1, "Sol Ring", 0, 0);
    let mut ingot = token(12, 1, "Darksteel Ingot", 0, 0);
    ingot.keywords = K::INDESTRUCTIBLE.bits();
    let theirs = token(13, 1, "Mind Stone", 0, 0);
    let (mut view, i) = trigger_offer(
        index::TUKTUK_SCRAPPER,
        vec![ring.clone(), ingot.clone(), theirs.clone()],
    );
    view.seats[1].life = 20;
    let hit = Hit {
        who: THEM,
        amount: 6,
        before: 20,
    };
    assert_eq!(
        Impact::read(&view, &i, Target::Object(ring.id), &SIX),
        Some(Impact::DestroyAndHit(hit))
    );
    assert_eq!(
        Impact::read(&view, &i, Target::Object(ingot.id), &SIX),
        Some(Impact::Protected),
        "it is not put into a graveyard, so nobody is burned"
    );
    let pick = |o: &PublicObject| Pick::Object(o.id);
    let all = |picks: &[Pick]| Tally::default().with(&view, &i, picks, &SIX);
    let sum = |picks: &[Pick]| all(picks).hits()[0].amount;
    assert_eq!(sum(&[pick(&ring), pick(&theirs)]), 12);
    assert_eq!(sum(&[pick(&ring), pick(&ring)]), 6, "destroyed only once");
    assert!(all(&[pick(&ingot)]).hits().is_empty());
    assert!(all(&[pick(&ring)]).is_spent(Target::Object(ring.id)));
}

/// A run is answered before its first trigger resolves, so what the ones on
/// the stack will take belongs to the sum.
#[test]
fn what_is_already_on_the_stack_counts_toward_the_sum() {
    let (mut view, i) = trigger_offer(index::HAGRA_DIABOLIST, vec![]);
    view.seats[1].life = 20;
    for id in 30..33 {
        let mut waiting = token(id, 0, "Hagra Diabolist", 0, 0);
        waiting.stack_item = Some(StackItem::Ability {
            source: ObjectId::new(2, 0),
            ability: Some(AbilityRef::new(index::HAGRA_DIABOLIST, 0)),
            text: None,
            rules: None,
            token: None,
        });
        waiting.targets = vec![TargetRef::Player(THEM)];
        view.stack.push(waiting);
    }
    let me = view.seat;
    let mine = Tally::on_the_stack(&view, me, &SIX);
    assert_eq!(mine.of(THEM).map(Hit::after), Some(2));
    let one_more = mine.with(&view, &i, &[Pick::Seat(THEM)], &SIX);
    assert!(one_more.of(THEM).is_some_and(Hit::kills));
    assert!(
        Tally::on_the_stack(&view, THEM, &SIX).hits().is_empty(),
        "another player's triggers are theirs"
    );
}

#[test]
fn a_trigger_is_named_by_its_printed_line_and_a_spell_by_nothing() {
    let (view, _) = trigger_offer(index::HAGRA_DIABOLIST, vec![]);
    let context = view.targeting.as_ref().expect("asked");
    assert_eq!(
        trigger(context),
        Some(TriggerKey::Card(AbilityRef::new(index::HAGRA_DIABOLIST, 0)))
    );
    let (view, ..) = offer(index::GIANT_GROWTH);
    assert_eq!(trigger(view.targeting.as_ref().expect("asked")), None);
}
