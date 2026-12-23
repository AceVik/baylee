//! "Any number of target players" and "two target opponents": which effects
//! are read for several players, and which are refused.

use super::*;

const EVERY: &str = "TargetMin$ 0 | TargetMax$ Max";
const COUNT: &str = "SVar:Max:PlayerCountPlayers$Amount";

/// One sorcery whose ability is `line`, with `svars` behind it.
fn sorcery(line: &str, svars: &str) -> Option<String> {
    let script = format!("Name:X\nManaCost:1 B\nTypes:Sorcery\nA:SP$ {line}\n{svars}\n");
    transcode(&parse(&script), &cats(), None)
        .map(|body| format!("{}{}", body.statics, body.abilities.join("\n")))
}

#[test]
fn any_number_of_target_players_is_read_with_what_each_of_them_does() {
    let read = sorcery(
        &format!("Discard | ValidTgts$ Opponent | {EVERY} | Mode$ Hand | SubAbility$ They"),
        &format!(
            "SVar:They:DB$ Draw | Defined$ Targeted | NumCards$ 7 | SubAbility$ You\n\
             SVar:You:DB$ Draw\n{COUNT}"
        ),
    )
    .expect("the line is read");
    for part in [
        "Effect::DiscardHand { who: PlayerRel::Chosen }",
        "Effect::DrawCardsFor { amount: Amount::Fixed(7), who: PlayerRel::Chosen }",
        "Effect::draw(1)",
        "TargetReq::up_to(TargetSpec::AnyOpponent, 255)",
    ] {
        assert!(read.contains(part), "{part} in {read}");
    }
}

#[test]
fn two_target_players_are_an_exact_number() {
    for (bounds, req) in [
        (
            "TargetMin$ 2 | TargetMax$ 2",
            "TargetReq::exactly(TargetSpec::AnyPlayer, 2)",
        ),
        (
            "TargetMin$ 0 | TargetMax$ 2",
            "TargetReq::up_to(TargetSpec::AnyPlayer, 2)",
        ),
        // One player stays the question it was.
        (
            "TargetMin$ 1 | TargetMax$ 1",
            "TargetReq::one(TargetSpec::AnyPlayer)",
        ),
    ] {
        let read = sorcery(&format!("Draw | ValidTgts$ Player | {bounds}"), "").expect("read");
        assert!(read.contains(req), "{req} in {read}");
    }
}

/// A search acts on one library, so it is repeated for each player.
#[test]
fn each_of_them_searches_their_own_library() {
    let read = sorcery(
        "ChangeZone | DefinedPlayer$ Targeted | ValidTgts$ Player | TargetMin$ 2 | TargetMax$ 2 \
         | Origin$ Library | Destination$ Hand | ChangeType$ Land.Basic | ChangeNum$ 1",
        "",
    )
    .expect("read");
    assert!(
        read.contains(
            "Effect::ForEachPlayer { players: PlayerRel::Chosen, effects: \
             &[Effect::SearchLibraryOf { library: PlayerRel::EventPlayer, owner_searches: true, "
        ),
        "{read}"
    );
}

/// What acts on one player would act on the first of them alone.
#[test]
fn an_effect_on_one_player_is_refused_for_several() {
    for line in [
        "RevealHand | ValidTgts$ Player | Look$ True",
        "Scry | ValidTgts$ Player | ScryNum$ 2",
        // "Equal to the number of creatures that player controls" differs
        // from one of them to the next.
        "LoseLife | ValidTgts$ Player | LifeAmount$ Theirs",
    ] {
        let one = sorcery(line, "SVar:Theirs:Count$Valid Creature.TargetedPlayerCtrl");
        let several = sorcery(
            &format!("{line} | {EVERY}"),
            &format!("SVar:Theirs:Count$Valid Creature.TargetedPlayerCtrl\n{COUNT}"),
        );
        assert!(one.is_some(), "{line} reads for one player");
        assert_eq!(several, None, "{line}");
    }
}
