use super::*;
use crate::Browser;
use crate::Interaction;
use crate::test_support::{Asked, KINDS, ViewBuilder, every_question, kind_of, printed};
use baylee_core::ids::{AbilityRef, CardIndex, ObjectId, PlayerId};
use baylee_engine::choice::{LegalActions, PriorityHold};
use std::collections::BTreeSet;

const ME: PlayerId = PlayerId::new(0);

fn id(n: u32) -> ObjectId {
    ObjectId::new(n, 0)
}

fn questions() -> Vec<Asked> {
    every_question(ME, &[id(10), id(11), id(12)])
}

fn mine(question: &Pending) -> Standing<'_> {
    Standing {
        question: Some(question),
        mine: true,
        casting: false,
        owed: false,
        put_aside: false,
        answered: false,
    }
}

/// Everything a player might press that begins something: what must stay
/// where it is while another question waits.
fn deeds() -> Vec<PlayerAction> {
    let card = id(10);
    vec![
        PlayerAction::PassPriority,
        PlayerAction::PlayLand { card },
        PlayerAction::CastSpell { card },
        PlayerAction::ActivateManaAbility { source: card },
        PlayerAction::ActivateAbility {
            source: card,
            ability_index: 0,
        },
        PlayerAction::Suspend { card },
        PlayerAction::Foretell { card },
        PlayerAction::OfferDraw,
        PlayerAction::CancelCast,
        PlayerAction::PayWindow { steps: Vec::new() },
        PlayerAction::SetPriorityHold(PriorityHold::UntilEndOfTurn { turn: 3 }),
        PlayerAction::SetPriorityHold(PriorityHold::UntilStackEmpty { depth: 1 }),
    ]
}

#[test]
fn the_fixture_asks_one_question_of_every_kind_and_each_answer_fits() {
    let asked = questions();
    let kinds: BTreeSet<&str> = asked.iter().map(|asked| asked.kind).collect();
    assert_eq!(kinds.len(), KINDS);
    assert_eq!(asked.len(), KINDS);
    for Asked {
        kind,
        question,
        answer,
    } in &asked
    {
        assert_eq!(*kind, kind_of(question));
        if let Some(answer) = answer {
            assert_eq!(question.answer_fault(answer), None, "{kind}");
        }
    }
}

#[test]
fn a_question_takes_its_own_answer_and_no_other_question_s() {
    let asked = questions();
    for Asked { kind, question, .. } in &asked {
        for other in &asked {
            let Some(answer) = &other.answer else {
                continue;
            };
            let fits = question.answer_fault(answer).is_none();
            let said = admits(mine(question), answer);
            assert_eq!(
                said.is_ok(),
                fits,
                "{kind} given the answer to {}",
                other.kind
            );
            if !fits && !matches!(question, Pending::Priority { .. } | Pending::GameOver(_)) {
                assert_eq!(said, Err(Held::AnswerFirst), "{kind}, {}", other.kind);
            }
        }
    }
}

#[test]
fn nothing_can_be_begun_while_a_question_waits() {
    for Asked { kind, question, .. } in questions() {
        if matches!(question, Pending::Priority { .. } | Pending::GameOver(_)) {
            continue;
        }
        let standing = mine(&question);
        assert!(standing.needs_an_answer(), "{kind}");
        assert_eq!(standing.at_rest(), Some(Held::AnswerFirst), "{kind}");
        // Skipping past a combat declaration declares nobody.
        let combat = matches!(
            question,
            Pending::ChooseAttackers { .. } | Pending::ChooseBlockers { .. }
        );
        assert_eq!(standing.skipping().is_none(), combat, "{kind}");
        for deed in deeds() {
            let skips = matches!(deed, PlayerAction::SetPriorityHold(_));
            let expected = if combat && skips {
                Ok(())
            } else {
                Err(Held::AnswerFirst)
            };
            assert_eq!(admits(standing, &deed), expected, "{kind}, {deed:?}");
        }
    }
}

#[test]
fn a_question_put_aside_takes_no_answer_until_it_is_open_again() {
    for Asked {
        kind,
        question,
        answer,
    } in questions()
    {
        let Some(answer) = answer.filter(|_| !matches!(question, Pending::Priority { .. })) else {
            continue;
        };
        let aside = Standing {
            put_aside: true,
            ..mine(&question)
        };
        assert_eq!(aside.at_rest(), Some(Held::PutAside), "{kind}");
        assert_eq!(admits(aside, &answer), Err(Held::PutAside), "{kind}");
        for deed in deeds() {
            if aside.skipping().is_none() && matches!(deed, PlayerAction::SetPriorityHold(_)) {
                continue;
            }
            assert_eq!(
                admits(aside, &deed),
                Err(Held::PutAside),
                "{kind}, {deed:?}"
            );
        }
        assert_eq!(admits(aside, &PlayerAction::Concede), Ok(()), "{kind}");
    }
}

#[test]
fn one_question_is_answered_once() {
    for Asked {
        kind,
        question,
        answer,
    } in questions()
    {
        let Some(answer) = answer else { continue };
        let answered = Standing {
            answered: true,
            ..mine(&question)
        };
        assert_eq!(admits(answered, &answer), Err(Held::Answered), "{kind}");
        assert_eq!(admits(answered, &PlayerAction::Concede), Ok(()), "{kind}");
    }
}

#[test]
fn what_another_player_is_asked_is_not_this_seat_s_to_answer() {
    let ability = AbilityRef::new(CardIndex::new(1), 0);
    for Asked {
        kind,
        question,
        answer,
    } in questions()
    {
        let Some(answer) = answer else { continue };
        let theirs = Standing {
            mine: false,
            ..mine(&question)
        };
        assert_eq!(admits(theirs, &answer), Err(Held::NothingAsked), "{kind}");
        assert_eq!(theirs.at_rest(), None, "{kind}: nothing of ours waits");
        for free in [
            PlayerAction::Concede,
            PlayerAction::SetPriorityHold(PriorityHold::UntilEndOfTurn { turn: 3 }),
            PlayerAction::SetAbilityYield {
                ability,
                enabled: true,
            },
        ] {
            assert_eq!(admits(theirs, &free), Ok(()), "{kind}, {free:?}");
        }
    }
    let between = Standing {
        question: None,
        mine: false,
        casting: false,
        owed: false,
        put_aside: false,
        answered: false,
    };
    assert_eq!(
        admits(between, &PlayerAction::PassPriority),
        Err(Held::NothingAsked)
    );
}

#[test]
fn a_setting_may_be_made_over_a_question_but_no_hold_that_passes() {
    let ability = AbilityRef::new(CardIndex::new(1), 0);
    for Asked { kind, question, .. } in questions() {
        if matches!(question, Pending::GameOver(_)) {
            continue;
        }
        for setting in [
            PlayerAction::SetPriorityHold(PriorityHold::Always),
            PlayerAction::SetPriorityHold(PriorityHold::PassWhenNothingToDo),
            PlayerAction::SetAbilityYield {
                ability,
                enabled: true,
            },
            PlayerAction::SetAbilityPolicy {
                ability,
                pass: true,
                answer: None,
            },
        ] {
            assert_eq!(admits(mine(&question), &setting), Ok(()), "{kind}");
        }
    }
}

#[test]
fn priority_offers_what_its_list_names_and_a_payment_only_what_pays() {
    let legal = LegalActions {
        can_pass: true,
        lands: vec![id(1)],
        castable: vec![id(2)],
        payable: vec![id(3)],
        abilities: vec![(id(4), 0)],
        mana_abilities: vec![id(5)],
        suspendable: vec![id(6)],
        foretellable: vec![id(7)],
        ..LegalActions::default()
    };
    let question = Pending::Priority {
        player: ME,
        legal: Box::new(legal),
    };
    let standing = mine(&question);
    let hold = PlayerAction::SetPriorityHold(PriorityHold::UntilEndOfTurn { turn: 3 });
    for offered in [
        PlayerAction::PassPriority,
        PlayerAction::PlayLand { card: id(1) },
        PlayerAction::CastSpell { card: id(2) },
        PlayerAction::CastSpell { card: id(3) },
        PlayerAction::ActivateAbility {
            source: id(4),
            ability_index: 0,
        },
        PlayerAction::ActivateManaAbility { source: id(5) },
        PlayerAction::Suspend { card: id(6) },
        PlayerAction::Foretell { card: id(7) },
        PlayerAction::OfferDraw,
        hold.clone(),
    ] {
        assert_eq!(admits(standing, &offered), Ok(()), "{offered:?}");
    }
    for unheard_of in [
        PlayerAction::PlayLand { card: id(2) },
        PlayerAction::CastSpell { card: id(1) },
        PlayerAction::ActivateAbility {
            source: id(4),
            ability_index: 1,
        },
        PlayerAction::CancelCast,
        PlayerAction::PayWindow { steps: Vec::new() },
        PlayerAction::YesNo(true),
    ] {
        assert_eq!(
            admits(standing, &unheard_of),
            Err(Held::NotOffered),
            "{unheard_of:?}"
        );
    }
    // The payment window of a cast (CR 605.3a, CR 734.1): mana abilities, the
    // payment and taking the cast back, but no skip and no draw offer.
    let owed = Standing {
        owed: true,
        casting: true,
        ..standing
    };
    for pays in [
        PlayerAction::ActivateManaAbility { source: id(5) },
        PlayerAction::PayWindow { steps: Vec::new() },
        PlayerAction::CancelCast,
        PlayerAction::PassPriority,
    ] {
        assert_eq!(admits(owed, &pays), Ok(()), "{pays:?}");
    }
    for skips in [
        hold,
        PlayerAction::OfferDraw,
        PlayerAction::ActivateManaAbility { source: id(1) },
    ] {
        assert_eq!(admits(owed, &skips), Err(Held::AnswerFirst), "{skips:?}");
    }
}

/// The list of kinds is what opens the dialog, tried on a moment that would
/// open it for each: cards shown that lie nowhere the table draws.
#[test]
fn the_kinds_that_open_the_dialog_are_the_ones_the_list_names() {
    let shown: Vec<_> = (10..13).map(|n| printed(n, 0, "Forest", 1)).collect();
    let mut view = ViewBuilder::new(2).build();
    view.looking_at = shown;
    let mut opens = BTreeSet::new();
    for Asked { kind, question, .. } in questions() {
        let place = in_dialog(&question);
        let asked = Interaction::new(question, ME);
        let wanted = Browser::wanted(&view, &asked);
        assert_eq!(wanted, place != InDialog::Never, "{kind}: {place:?}");
        if wanted {
            opens.insert(kind);
        }
    }
    assert_eq!(opens.len(), KINDS - 2, "all but priority and the end");
    // And none of them opens it for another seat's question.
    for Asked { kind, question, .. } in every_question(PlayerId::new(1), &[id(10), id(11)]) {
        let asked = Interaction::new(question, ME);
        assert!(!Browser::wanted(&view, &asked), "{kind}");
    }
}
