use super::{cats, parse, read, refusal_reason};

/// An enchantment that draws a card on `history`: the `SpellCast` keys that
/// say what was cast, by whom and as which spell of the turn.
fn script(history: &str) -> String {
    format!(
        "Name:Test Chronicle\nManaCost:2 U\nTypes:Enchantment\n\
         T:Mode$ SpellCast | {history} | TriggerZones$ Battlefield | Execute$ Reward\n\
         SVar:Reward:DB$ Draw | NumCards$ 1"
    )
}

#[test]
fn the_first_matching_spell_each_turn_asks_the_same_filter_twice() {
    for (history, spell) in [
        (
            "ValidCard$ Enchantment | ValidActivatingPlayer$ You | ActivatorThisTurnCast$ EQ1",
            "Filter::And(&[Filter::ENCHANTMENT, Filter::ControlledByYou])",
        ),
        (
            "ValidCard$ Creature | ValidActivatingPlayer$ Opponent | ActivatorThisTurnCast$ EQ1",
            "Filter::OPPONENT_CREATURE",
        ),
        (
            "ValidCard$ Artifact | ActivatorThisTurnCast$ EQ1",
            "Filter::ARTIFACT",
        ),
    ] {
        let body = read(&script(history));
        // A filter with a constant of its own is named, any other is kept
        // in a static of its own.
        let name = body
            .statics
            .lines()
            .find(|line| line.ends_with(&format!("= {spell};")))
            .and_then(|line| line.strip_prefix("static ")?.split_once(':'))
            .map_or(spell, |(name, _)| name);
        assert!(
            body.statics.contains(&format!(
                "Filter::And(&[{spell}, Filter::FirstMatchingSpellThisTurn(&{name})])"
            )),
            "{}",
            body.statics
        );
        assert!(
            body.abilities[0].contains("Trigger::SpellCast(&TRIGGER"),
            "{}",
            body.abilities[0]
        );
    }
}

/// A name chosen by one chapter and asked for by the trigger the next one
/// registers is kept on the source, or that trigger would know no name.
#[test]
fn a_name_that_a_later_trigger_asks_for_is_remembered() {
    let body = read(
        "Name:Test Foretelling\nManaCost:1 U\nTypes:Enchantment Saga\n\
         K:Chapter:2:Naming,Waiting\n\
         SVar:Naming:DB$ NameCard | SpellDescription$ Choose a card name.\n\
         SVar:Waiting:DB$ Effect | Triggers$ Heard\n\
         SVar:Heard:Mode$ SpellCast | ValidCard$ Card.NamedCard | ValidActivatingPlayer$ You | \
         ActivatorThisTurnCast$ EQ1 | OneOff$ True | TriggerZones$ Command | Execute$ Reward\n\
         SVar:Reward:DB$ Draw | NumCards$ 1",
    );
    assert!(
        body.abilities[0].contains("remember: true"),
        "{}",
        body.abilities[0]
    );
    assert!(
        body.abilities[1].contains("Trigger::SpellCast(&TRIGGER")
            && body.abilities[1].contains("DelayedDuration::OneShotThisTurn"),
        "{}",
        body.abilities[1]
    );
    assert!(
        body.statics
            .contains("Filter::And(&[Filter::NamedBySource, Filter::ControlledByYou])"),
        "{}",
        body.statics
    );

    let at_once = read(
        "Name:Test Foretelling\nManaCost:1 U\nTypes:Enchantment Saga\n\
         K:Chapter:1:Naming\n\
         SVar:Naming:DB$ NameCard | SubAbility$ Waiting | SpellDescription$ Choose a card name.\n\
         SVar:Waiting:DB$ Effect | Triggers$ Heard\n\
         SVar:Heard:Mode$ SpellCast | ValidCard$ Card.NamedCard | ValidActivatingPlayer$ You | \
         OneOff$ True | TriggerZones$ Command | Execute$ Reward\n\
         SVar:Reward:DB$ Draw | NumCards$ 1",
    );
    assert!(
        at_once.abilities[0].contains("remember: false"),
        "one resolution keeps its own name: {}",
        at_once.abilities[0]
    );
}

/// "Your first spell each turn" and "your first noncreature spell" keep the
/// triggers they had, "your second enchantment spell" is a filter of its own,
/// and a count that is not one number is refused.
#[test]
fn the_other_counts_keep_their_reading_or_are_refused() {
    let any = read(&script(
        "ValidCard$ Card | ValidActivatingPlayer$ You | ActivatorThisTurnCast$ EQ1",
    ));
    assert!(
        any.abilities[0].contains("Trigger::NthSpellCast { n: 1,"),
        "{any:?}"
    );
    let noncreature = read(&script(
        "ValidCard$ Card.nonCreature | ValidActivatingPlayer$ You | ActivatorThisTurnCast$ EQ1",
    ));
    assert!(
        noncreature.abilities[0].contains("Trigger::FirstNoncreatureSpellCast(PlayerRel::You)"),
        "{noncreature:?}"
    );
    let second = read(&script(
        "ValidCard$ Enchantment | ValidActivatingPlayer$ You | ActivatorThisTurnCast$ EQ2",
    ));
    assert!(
        format!("{}{}", second.statics, second.abilities[0])
            .contains("Filter::NthMatchingSpellThisTurn(2, &"),
        "{second:?}"
    );
    for count in ["GE1", "GT1"] {
        let refusal = refusal_reason(
            &parse(&script(&format!(
                "ValidCard$ Enchantment | ValidActivatingPlayer$ You | \
                 ActivatorThisTurnCast$ {count}"
            ))),
            &cats(),
            None,
        )
        .expect("refused");
        assert!(
            refusal.contains(&format!("cast history `Enchantment` compared `{count}`")),
            "{refusal}"
        );
    }
}
