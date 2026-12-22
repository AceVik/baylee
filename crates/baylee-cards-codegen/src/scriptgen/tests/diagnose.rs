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
fn a_gap_is_named_by_the_attempt_that_got_furthest() {
    // The rule tried last on this ability gives up at `Origin$`, before it
    // comes to what an earlier one could not read.
    let sweep = |what: &str| {
        format!(
            "Name:Test\nManaCost:1 B\nTypes:Sorcery\n\
             A:SP$ Draw | NumCards$ 1 | SubAbility$ Sweep\n\
             SVar:Sweep:DB$ ChangeZoneAll | Origin$ Hand | Destination$ Exile | \
             ChangeType$ {what}\n"
        )
    };
    assert!(causes(&sweep("Artifact")).is_empty());
    assert_eq!(
        causes(&sweep("Targeted.juggled")),
        ["`ChangeZoneAll` refused at `ChangeType$ Targeted.juggled`"]
    );
}

#[test]
fn a_reason_left_behind_by_a_line_that_reads_is_not_the_next_ones() {
    let grows = format!(
        "{FACE}S:Mode$ Continuous | Affected$ Card.Self | AddToughness$ X\n\
         SVar:X:Count$ValidGraveyard Artifact$GreatestCardManaCost\n"
    );
    let (read, log) = listen(|| transcode(&parse(&grows), &cats(), None).is_some());
    assert!(read);
    let notes = log.iter().filter(|e| matches!(e, Event::Note(_))).count();
    assert!(notes > 0, "the first reading of this line refuses it");
    // This one is refused without a word.
    let coin = "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Flip\n\
                SVar:Flip:DB$ FlipCoin | NoCall$ True | HeadsSubAbility$ Gain\n\
                SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 1\n";
    assert_eq!(
        causes(&format!("{grows}{coin}")),
        ["`FlipCoin` refused at `NoCall$ True`"]
    );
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

#[test]
fn lines_that_do_not_go_together_are_not_judged_behind_an_unread_one() {
    let spell = "Name:Test\nManaCost:1 R\nTypes:Sorcery\nK:Overload:1 R\n";
    let draw = "A:SP$ Draw | NumCards$ 1\n";
    let clash = "`Overload` on an unsupported spell shape";
    assert_eq!(causes(&format!("{spell}{draw}")), [clash]);

    let behind = found(&format!("{spell}{draw}K:Juggle\n"));
    let [blocker] = &behind.blockers[..] else {
        panic!("{behind:#?}");
    };
    assert_eq!(blocker.cause, "keyword `Juggle`");
    let [unjudged] = &behind.unjudged[..] else {
        panic!("{behind:#?}");
    };
    assert_eq!(unjudged.unit, format!("face: {clash}"));
    assert_eq!(unjudged.behind, blocker.cause);

    // Nothing is in doubt where the lines that were read do go together, or
    // where there are none.
    for text in [
        format!("{FACE}K:Haste\nK:Juggle\n"),
        format!("{FACE}K:Juggle\n"),
    ] {
        let found = found(&text);
        assert_eq!(found.blockers.len(), 1, "{found:#?}");
        assert!(found.unjudged.is_empty(), "{found:#?}");
    }
}

#[test]
fn faces_that_do_not_go_together_are_not_judged_behind_an_unread_line() {
    let card = |back: &str| {
        format!(
            "Name:Test\nManaCost:2 R\nTypes:Creature Goblin\nPT:2/2\nK:Disturb:1 R\n\
             AlternateMode:DoubleFaced\n\nALTERNATE\n\nName:Back\nManaCost:no cost\n\
             Types:Creature Spirit\nPT:2/2\n{back}"
        )
    };
    let whole = found(&card("K:Haste\n"));
    assert_eq!((whole.blockers.len(), whole.unjudged.len()), (1, 0));
    assert_eq!(whole.blockers[0].unit, "card");

    let unread = found(&card("K:Juggle\n"));
    assert_eq!(unread.blockers.len(), 1, "{unread:#?}");
    assert_eq!(unread.blockers[0].cause, "keyword `Juggle`");
    assert_eq!(unread.unjudged.len(), 1, "{unread:#?}");
    assert_eq!(
        unread.unjudged[0].unit,
        format!("card: {}", whole.blockers[0].cause)
    );
}

#[test]
fn a_line_that_asks_for_an_unread_optional_cost_is_not_judged() {
    let spell = "Name:Test\nManaCost:1 U\nTypes:Sorcery\n";
    let cost = |cost: &str| {
        format!(
            "S:Mode$ OptionalCost | EffectZone$ All | ValidCard$ Card.Self | \
             ValidSA$ Spell | Cost$ {cost}\n"
        )
    };
    let paid = "A:SP$ Draw | NumCards$ 1 | ConditionCheckSVar$ X | ConditionSVarCompare$ GE1\n\
                SVar:X:Count$OptionalGenericCostPaid.1.0\n";
    let flash = |cost: &str| format!("K:MayFlashCost:{cost}\n");
    let entered = "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | \
                   ValidCard$ Card.Self | Execute$ Root\n\
                   SVar:Root:DB$ Draw | NumCards$ 1 | Condition$ OptionalCostPaid\n";
    for (face, cost, asks) in [
        (spell, &cost as &dyn Fn(&str) -> String, paid),
        (FACE, &flash, entered),
    ] {
        let reads = format!("{face}{}{asks}", cost("2"));
        assert!(causes(&reads).is_empty(), "{reads}");
        let found = found(&format!("{face}{}{asks}", cost("Juggle<1>")));
        let [blocker] = &found.blockers[..] else {
            panic!("one gap, {found:#?}");
        };
        assert_eq!(found.unjudged.len(), 1, "{found:#?}");
        assert_eq!(found.unjudged[0].behind, blocker.unit);
    }
}

#[test]
fn both_halves_of_a_block_have_the_same_gap() {
    let half = |card: &str, blocker: &str| {
        format!(
            "T:Mode$ AttackerBlockedByCreature | ValidCard$ {card} | \
             ValidBlocker$ {blocker} | Execute$ Gain\n"
        )
    };
    let gain = "SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 1\n";
    let text = format!(
        "{FACE}{}{}{gain}",
        half("Creature", "Creature.AttachedBy"),
        half("Creature.AttachedBy", "Creature")
    );
    let gap = "a block between `Creature` and `Creature.AttachedBy`";
    assert_eq!(causes(&text), [gap, gap]);
}
