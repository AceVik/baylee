//! Every blocker of a refused script, on scripts written for the test.

use super::trace::{Event, listen};
use super::*;

/// What is known to block a script, checked against the reader itself: no
/// blocker exactly when it reads or is vanilla, and the reader's own reason
/// first whenever it has one that says what is wrong.
fn found(text: &str) -> Diagnosis {
    let script = parse(text);
    let found = diagnose(&script, &cats(), None);
    let read = transcode(&script, &cats(), None).is_some() || is_vanilla(&script);
    assert_eq!(found.blockers.is_empty(), read, "{text}\n{found:#?}");
    found
}

fn causes(text: &str) -> Vec<String> {
    found(text).blockers.into_iter().map(|b| b.cause).collect()
}

const FACE: &str = "Name:Test\nManaCost:2 R\nTypes:Creature Goblin\nPT:2/2\n";

#[test]
fn two_lines_that_do_not_read_are_two_blockers() {
    let cost = "A:AB$ Draw | Cost$ Juggle<3> | NumCards$ 1\n";
    let trigger = "T:Mode$ Juggled | ValidCard$ Card.Self | Execute$ Gain\n";
    let gain = "SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 1\n";
    let both = found(&format!("{FACE}{cost}{trigger}{gain}"));
    let classes: Vec<_> = both.blockers.iter().map(|b| b.class).collect();
    assert_eq!(classes, ["cost", "trigger"], "{both:#?}");
    assert_eq!(
        causes(&format!("{FACE}{cost}{gain}")),
        [both.blockers[0].cause.as_str()]
    );
    assert_eq!(
        causes(&format!("{FACE}{trigger}{gain}")),
        [both.blockers[1].cause.as_str()]
    );
    // What the unread trigger would do was never reached.
    let unjudged: Vec<_> = both
        .unjudged
        .iter()
        .filter_map(|u| u.svar.as_deref())
        .collect();
    assert_eq!(unjudged, ["Gain"]);
}

#[test]
fn each_saga_chapter_is_judged_on_its_own() {
    let saga = |first: &str, second: &str| {
        format!(
            "Name:Test\nManaCost:2 R\nTypes:Enchantment Saga\n\
             K:Chapter:3:One,Two,One\nSVar:One:{first}\nSVar:Two:{second}\n\
             SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 1\n"
        )
    };
    let atom =
        "DB$ PutCounter | ValidTgts$ Creature.juggledByYou | CounterType$ P1P1 | CounterNum$ 1";
    // This one is refused without a word.
    let coin = "DB$ FlipCoin | NoCall$ True | HeadsSubAbility$ Gain";
    let draw = "DB$ Draw | NumCards$ 1";
    assert!(causes(&saga(draw, draw)).is_empty());

    let both = found(&saga(atom, coin));
    let [first, second] = &both.blockers[..] else {
        panic!("two chapters, two blockers: {both:#?}");
    };
    assert_eq!(first.cause, "filter atom `juggledByYou`");
    assert_eq!(
        (first.class, first.svar.as_deref()),
        ("filter", Some("One"))
    );
    assert_eq!(second.cause, "`FlipCoin` refused at `NoCall$ True`");
    assert_eq!(second.evidence, Evidence::StoppedAt);
    assert_eq!(second.svar.as_deref(), Some("Two"));
    assert_eq!(causes(&saga(atom, draw)), [first.cause.as_str()]);
    assert_eq!(causes(&saga(draw, coin)), [second.cause.as_str()]);
}

#[test]
fn what_hangs_below_a_gap_is_not_judged() {
    let found = found(&format!(
        "{FACE}T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | \
         ValidCard$ Card.Self | Execute$ Root\n\
         SVar:Root:DB$ Draw | NumCards$ 1 | SubAbility$ Child\n\
         SVar:Child:DB$ PutCounter | Defined$ Self | CounterType$ JUGGLED | \
         CounterNum$ 1 | SubAbility$ Grandchild\n\
         SVar:Grandchild:DB$ GainLife | Defined$ You | LifeAmount$ 1\n"
    ));
    let [blocker] = &found.blockers[..] else {
        panic!("{found:#?}");
    };
    assert_eq!(blocker.svar.as_deref(), Some("Child"));
    assert!(blocker.cause.contains("JUGGLED"), "{blocker:?}");
    let unjudged: Vec<_> = found
        .unjudged
        .iter()
        .filter_map(|u| u.svar.as_deref())
        .collect();
    assert_eq!(unjudged, ["Grandchild"], "the root was read, {found:#?}");
}

#[test]
fn a_reading_that_was_given_up_for_another_is_not_a_blocker() {
    let spell = "Name:Test\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ Draw | NumCards$ 2 | \
         Cost$ 1 B AddCounter<1/M1M1/Creature.YouCtrl/one of yours>\n";
    let (read, log) = listen(|| transcode(&parse(spell), &cats(), None).is_some());
    assert!(read);
    let notes = log.iter().filter(|e| matches!(e, Event::Note(_))).count();
    assert!(notes > 0, "the first reading of this line refuses it");
    assert_eq!(causes(&format!("{spell}K:Juggle\n")), ["keyword `Juggle`"]);
}

#[test]
fn a_line_that_needs_an_unread_one_is_not_judged() {
    let found = found(&format!(
        "{FACE}K:Kicker:Juggle<3>\n\
         K:etbCounter:P1P1:1:ValidCard$ Card.Self+kicked:kicked\n"
    ));
    assert_eq!(found.blockers.len(), 1, "{found:#?}");
    assert_eq!(found.blockers[0].unit, "K:Kicker:Juggle<3>");
    assert_eq!(found.unjudged[0].behind, "K:Kicker:Juggle<3>");
}

#[test]
fn a_card_refused_as_a_whole_still_shows_its_lines() {
    let text = format!("{FACE}K:Juggle\nAlternateMode:Juggled\n\nALTERNATE\n\n{FACE}K:Haste\n");
    assert_eq!(
        causes(&text),
        ["unsupported alternate mode `Juggled`", "keyword `Juggle`"]
    );
    assert!(causes(FACE).is_empty(), "a vanilla creature has no gap");
}

#[test]
fn a_chapter_does_not_see_the_abilities_of_the_ones_before_it() {
    let saga = found(
        "Name:Test\nManaCost:2 R\nTypes:Enchantment Saga\nK:Chapter:2:One,Two\n\
         SVar:One:DB$ ChangeZoneAll | Origin$ Battlefield | Destination$ Exile | \
         ChangeType$ Creature\n\
         SVar:Two:DB$ ChangeZone | Origin$ Exile | Destination$ Hand | Hidden$ True | \
         ChangeType$ Creature.ExiledWithSource | Mandatory$ True\n",
    );
    assert!(saga.blockers.is_empty(), "{saga:#?}");
}
