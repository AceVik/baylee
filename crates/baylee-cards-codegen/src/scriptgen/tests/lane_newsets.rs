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
        "{} | NoPeek$ True\nSVar:Heaps:DB$ TwoPiles | ValidTgts$ Opponent | Separator$ Targeted | Chooser$ You | DefinedCards$ Remembered | {PILES}",
        look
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
