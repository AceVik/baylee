//! What `lane_newsets` reads, and the changed sentences it must not take.

use super::*;

const MOVES: &str = "SVar:Take:DB$ ChangeZone | Defined$ Remembered | Origin$ Library | Destination$ Hand\nSVar:Drop:DB$ ChangeZone | Defined$ Remembered | Origin$ Library | Destination$ Graveyard";
const PILES: &str = "ChosenPile$ Take | UnchosenPile$ Drop | FaceDown$ One";

fn sorcery(rest: &str) -> String {
    format!("Name:Two Heaps\nManaCost:2 U\nTypes:Sorcery\n{rest}\n{MOVES}")
}

fn holds(text: &str, parts: &[&str]) {
    let card = read(text);
    let all = card.abilities.join("\n");
    for part in parts {
        assert!(all.contains(part), "`{part}` is missing from:\n{all}");
    }
}

#[test]
fn cards_looked_at_go_into_a_face_down_and_a_face_up_pile() {
    let look = "A:SP$ PeekAndReveal | PeekAmount$ 3 | NoReveal$ True | RememberPeeked$ True | SubAbility$ Heaps";
    let mine = "Defined$ You | Separator$ You | Chooser$ Opponent | DefinedCards$ Remembered";
    let heaps = |piles: &str| sorcery(&format!("{look}\nSVar:Heaps:DB$ TwoPiles | {piles}"));
    holds(
        &heaps(&format!("{mine} | {PILES}")),
        &[
            "Effect::SeparateFaceDownAndFaceUp { separator: PlayerRel::You, pile_chooser: PlayerRel::Opponent, library: PlayerRel::You, count: Amount::Fixed(3)",
            "chosen_pile: &[Effect::ChooseCardEx",
            "not_chosen_movement: ChooseMove::Hand",
        ],
    );
    let theirs = format!(
        "{look} | NoPeek$ True\nSVar:Heaps:DB$ TwoPiles | ValidTgts$ Opponent | Separator$ Targeted | Chooser$ You | DefinedCards$ Remembered | {PILES}"
    );
    holds(
        &sorcery(&theirs),
        &[
            "TargetReq::one(TargetSpec::AnyOpponent)",
            "separator: PlayerRel::Chosen, pile_chooser: PlayerRel::You",
        ],
    );
    // One who looks and one who separates are the same player.
    assert!(refused(&heaps(&format!(
        "Separator$ Opponent | Chooser$ You | DefinedCards$ Remembered | {PILES}"
    ))));
    // A player who is no target of the spell.
    assert!(refused(&sorcery(
        &theirs.replace("ValidTgts$ Opponent | ", "")
    )));
    // Both piles face down is another sentence.
    assert!(refused(&heaps(&format!(
        "{mine} | {}",
        PILES.replace("One", "All")
    ))));
}

#[test]
fn an_opponent_separates_the_top_cards_named_in_one_line() {
    let line = format!(
        "A:SP$ TwoPiles | Defined$ You | Separator$ Opponent | Chooser$ You | DefinedCards$ Top_5_OfLibrary | {PILES} | SubAbility$ Gain\nSVar:Gain:DB$ GainLife | LifeAmount$ 2"
    );
    holds(
        &sorcery(&line),
        &[
            "separator: PlayerRel::Opponent, pile_chooser: PlayerRel::You, library: PlayerRel::You, count: Amount::Fixed(5)",
            "gain_life(2)",
        ],
    );
    assert!(refused(&sorcery(&line.replace("Top_", "Bottom_"))));
}

/// A permanent with one replacement of created tokens; `rule` is what the
/// line says beside the event, `body` what is created instead.
fn offers(types: &str, rule: &str, body: &str) -> String {
    format!(
        "Name:Second Thoughts\nManaCost:3\nTypes:{types}\n\
         R:Event$ CreateToken | ActiveZones$ Battlefield | {rule} | ReplaceWith$ Other\n\
         SVar:Other:DB$ ReplaceToken | Type$ ReplaceToken | {body}\n\
         SVar:Made:Count$ThisTurnEntered_Battlefield_Card.tokenCreated+YouOwn"
    )
}

#[test]
fn tokens_you_may_create_instead_of_others() {
    let (c, tok) = super::saga_ward_convoke::wave20d_cats_and_tokens();
    let read = |text: &str| {
        let card =
            transcode(&parse(text), &c, Some(&tok)).unwrap_or_else(|| panic!("not read:\n{text}"));
        format!("{}\n{}", card.statics, card.abilities.join("\n"))
    };
    let refused = |text: &str| transcode(&parse(text), &c, Some(&tok)).is_none();
    let first = "ValidPlayer$ You | CheckSVar$ Made | SVarCompare$ EQ0 | Optional$ True";

    let treasures = offers(
        "Artifact",
        "ValidToken$ Permanent.YouCtrl | Optional$ True",
        "TokenScript$ tok_treasure",
    );
    let text = read(&treasures);
    assert!(
        text.contains(
            "ReplacementRule::MayCreateTokensInstead { controller_filter: \
             &Filter::ControlledByYou, instead: \
             TokensInstead::Token(&generated_tokens::TREASURE), condition: None }"
        ),
        "{text}"
    );

    let host = offers(
        "Artifact Equipment",
        &format!("IsPresent$ Card.Self+AttachedTo Creature | {first} | Layer$ Copy"),
        "ValidChoices$ Card.EquippedBy | TokenScript$ Chosen",
    );
    let text = read(&host);
    for part in [
        "instead: TokensInstead::CopiesOfAttached",
        "Condition::AttachedMatches(&Filter::CREATURE)",
        "Amount::TokensCreatedThisTurn",
    ] {
        assert!(text.contains(part), "`{part}` is missing from:\n{text}");
    }

    let chosen = offers(
        "Creature",
        &format!("{first} | PlayerTurn$ True | Layer$ Copy"),
        "ValidChoices$ Creature.Other | TokenScript$ Chosen",
    )
    .replace("ManaCost:3", "ManaCost:3\nPT:2/2");
    let text = read(&chosen);
    for part in ["TokensInstead::CopiesOfChosen(&", "Condition::YourTurn"] {
        assert!(text.contains(part), "`{part}` is missing from:\n{text}");
    }

    // Somebody else's tokens, one of two tokens, a number of its own, an
    // offer that is none, a turn that is not yours.
    for (from, to) in [
        ("Permanent.YouCtrl", "Permanent.OppCtrl"),
        ("tok_treasure", "tok_treasure,tok_food"),
        ("tok_treasure", "tok_treasure | Amount$ 1"),
        ("Optional$ True", "Optional$ False"),
        ("Optional$ True", "Optional$ True | PlayerTurn$ False"),
        ("Permanent.YouCtrl", "Creature.YouCtrl"),
    ] {
        let changed = treasures.replace(from, to);
        assert_ne!(changed, treasures);
        assert!(refused(&changed), "read:\n{changed}");
    }
}

#[test]
fn a_target_that_perpetually_gains_something() {
    let pump = |rest: &str| {
        format!(
            "Name:Lasting Lesson\nManaCost:1 W\nTypes:Instant\n\
             A:SP$ Pump | ValidTgts$ Creature | {rest} | Duration$ Perpetual"
        )
    };
    for rest in ["KW$ Lifelink", "NumAtt$ +1 | NumDef$ +2"] {
        holds(&pump(rest), &["duration: Duration::Perpetual"]);
    }
    // Damage prevented for the rest of the game follows no card.
    assert!(refused(&pump(
        "KW$ Prevent all damage that would be dealt to CARDNAME."
    )));
    assert!(refused(&pump("KW$ Lifelink | PumpZone$ Hand")));
}

#[test]
fn auras_and_curses_attached_to_a_player() {
    let mut c = cats();
    c.enchantment = vec!["Aura".into(), "Curse".into()];
    c.normalize();
    let counted = |valid: &str| {
        let text = format!(
            "Name:Shared Grudge\nManaCost:1 B\nTypes:Sorcery\n\
             A:SP$ GainLife | LifeAmount$ X\nSVar:X:Count$Valid {valid}"
        );
        transcode(&parse(&text), &c, None)
            .map(|card| format!("{}{}", card.abilities.join("\n"), card.statics))
    };
    for (valid, filter) in [
        ("Aura.AttachedTo Player.You", "PlayerRel::You"),
        ("Curse.AttachedTo You", "PlayerRel::You"),
        ("Aura.AttachedTo Opponent", "PlayerRel::EachOpponent"),
    ] {
        let text = counted(valid).unwrap_or_else(|| panic!("`{valid}` is not read"));
        assert!(
            text.contains(&format!("Filter::AttachedToPlayer({filter})")),
            "{text}"
        );
    }
    assert!(counted("Aura").is_some());
    assert!(counted("Aura.AttachedTo Player").is_none());
    assert!(counted("Aura.AttachedTo Player.Active").is_none());
}

/// A permanent with one replacement of lost life.
fn loses(types: &str, rule: &str, value: &str) -> String {
    format!(
        "Name:Open Vein\nManaCost:2 B\nTypes:{types}\n\
         R:Event$ LifeReduced | ActiveZones$ Battlefield | {rule} | ReplaceWith$ More\n\
         SVar:More:DB$ ReplaceEffect | VarName$ Amount | VarValue$ {value}"
    )
}

#[test]
fn a_player_loses_twice_the_life() {
    const TWICE: &str = "ReplaceCount$Amount/Twice";
    for (types, rule, who) in [
        ("Artifact", "ValidPlayer$ Opponent", "EachOpponent"),
        ("Artifact", "ValidPlayer$ You", "You"),
        (
            "Enchantment Aura\nK:Enchant:Player",
            "ValidPlayer$ Player.EnchantedBy",
            "EnchantedPlayer",
        ),
    ] {
        let card = read(&loses(types, rule, TWICE));
        let said = format!("{}{}", card.abilities.join("\n"), card.statics);
        let deed = format!(
            "Modifier::DoesInstead(DeedInstead::LoseTwiceTheLife {{ who: PlayerRel::{who} }})"
        );
        assert!(said.contains(&deed), "{said}");
        assert!(!said.contains("condition"), "{said}");
    }
    let mine = "ValidPlayer$ Opponent | PlayerTurn$ True";
    let card = read(&loses("Artifact", mine, TWICE));
    let said = format!("{}{}", card.abilities.join("\n"), card.statics);
    assert!(said.contains("Condition::YourTurn"), "{said}");
    // Damage alone, another number, another turn.
    for (rule, value) in [
        ("ValidPlayer$ Opponent | IsDamage$ True", TWICE),
        ("ValidPlayer$ Opponent", "ReplaceCount$Amount/Thrice"),
        ("ValidPlayer$ Opponent", "2"),
        ("ValidPlayer$ Opponent | PlayerTurn$ False", TWICE),
        ("ValidPlayer$ Player.Chosen", TWICE),
    ] {
        assert!(refused(&loses("Artifact", rule, value)), "{rule} {value}");
    }
}
