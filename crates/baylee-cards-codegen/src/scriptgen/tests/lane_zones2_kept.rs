//! Cards in exile that are playable only while something is so, and one found
//! permanent for each opponent ([`super::super::lane_zones2_kept`]).

use super::read;

/// The statics and the abilities of a script this reader takes, as one text.
fn said(script: &str) -> String {
    let body = read(script);
    format!("{}{}", body.statics, body.abilities.join("\n"))
}

#[track_caller]
fn says(script: &str, needles: &[&str]) {
    let said = said(script);
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[track_caller]
fn refused(script: &str) {
    assert!(super::refused(script), "read as\n{}", said(script));
}

fn creature(lines: &str) -> String {
    format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/3\n{lines}")
}

fn sorcery(lines: &str) -> String {
    format!("Name:Ledger Entry\nManaCost:1 U\nTypes:Sorcery\n{lines}")
}

const FORGETS: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True | ClearImprinted$ True";

#[test]
fn cards_exiled_face_down_are_playable_while_a_kind_is_controlled() {
    let hidden = |oracle: &str, holds: &str| {
        sorcery(&format!(
            "A:SP$ Dig | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | ExileFaceDown$ True | WithMayLook$ True | RememberChanged$ True | SubAbility$ Allow\n\
             SVar:Allow:DB$ Effect | StaticAbilities$ May | RememberObjects$ RememberedCard | ForgetOnMoved$ Exile | Duration$ Permanent | SubAbility$ Forget\n\
             SVar:May:Mode$ Continuous | MayPlay$ True | {holds} | Affected$ Card.IsRemembered | AffectedZone$ Exile\n\
             SVar:N:Count$Valid Goblin.YouCtrl\n{FORGETS}\n\
             Oracle:{oracle}"
        ))
    };
    let printed = "Exile two cards face down. You may play them as long as you control a Goblin.";
    says(
        &hidden(printed, "CheckSVar$ N"),
        &[
            "Effect::ExileTopFaceDown { who: PlayerRel::You, count: Amount::Fixed(2), permission: ExilePermission::play(PlayWindow::WhileExiledIf(&Condition::",
            "subtypes::creature::GOBLIN",
        ],
    );
    // A card that names no face-down pile, a count nobody knows, and a
    // permission for somebody else.
    refused(&hidden(
        "Exile two cards. You may play them.",
        "CheckSVar$ N",
    ));
    refused(&hidden(printed, "CheckSVar$ Unheard"));
    refused(&hidden(printed, "CheckSVar$ N | MayPlayPlayer$ Opponent"));
}

#[test]
fn each_opponent_gets_one_of_the_creatures_found() {
    let found = |goad: &str, chosen: &str| {
        creature(&format!(
            "A:AB$ DigUntil | Cost$ T | Amount$ X | Valid$ Creature.YouOwn | ValidDescription$ creature | RevealedDestination$ Library | RevealedLibraryPosition$ -1 | FoundDestination$ Battlefield | ImprintFound$ True | Shuffle$ True | SubAbility$ Goads\n\
             SVar:Goads:DB$ Goad | Defined$ Imprinted | {goad}SubAbility$ Each\n\
             SVar:Each:DB$ RepeatEach | RepeatCards$ Card.IsImprinted | RepeatSubAbility$ Whom | SubAbility$ Forget\n\
             SVar:Whom:DB$ ChoosePlayer | Defined$ You | Choices$ {chosen} | RememberChosen$ True | SubAbility$ Gives\n\
             SVar:Gives:DB$ GainControl | Defined$ Remembered | NewController$ ChosenPlayer\n\
             SVar:X:PlayerCountOpponents$Amount\n{FORGETS}\n\
             Oracle:They're goaded for the rest of the game. For each of them, choose a different opponent."
        ))
    };
    let forever = "Duration$ Permanent | ";
    says(
        &found(forever, "Opponent.!IsRemembered"),
        &[
            "Effect::CaptureAffected { first: &[Effect::RevealUntilThen { library: PlayerRel::You, filter: &Filter::CREATURE",
            "rest: RevealUntilRest::ShuffleIntoLibrary",
            "Modifier::Goaded, duration: Duration::Indefinitely",
            "PlayerFilter::NotYetRemembered(PlayerRel::EachOpponent)",
            "Effect::GainControlAll { filter: &Filter::Reference, to: PlayerRel::Chosen }",
        ],
    );
    // Goaded until your next turn is another sentence, and so is an opponent
    // who may be chosen twice.
    refused(&found("", "Opponent.!IsRemembered"));
    refused(&found(forever, "Opponent"));
}
