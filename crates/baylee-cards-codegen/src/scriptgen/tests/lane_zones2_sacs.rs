//! Invented scripts for permanents picked, destroyed and sacrificed.
use super::*;

/// The statics and abilities of a card that must read, with every basic
/// land type known.
fn text(script: &str) -> String {
    let mut known = cats();
    known.land.extend(["Plains".into(), "Swamp".into()]);
    known.normalize();
    let card = transcode(&parse(script), &known, None).expect("should be read in full");
    format!("{}\n{}", card.statics, card.abilities.join("\n"))
}

fn assert_reads(script: &str, parts: &[&str]) {
    let got = text(script);
    for part in parts {
        assert!(got.contains(part), "{part} is missing from {got}");
    }
}

fn assert_refused_without(script: &str, swaps: &[(&str, &str)]) {
    for (from, to) in swaps {
        assert!(script.contains(from), "{from} is not in the script");
        assert!(refused(&script.replace(from, to)), "{from} -> {to} reads");
    }
}

fn card(types: &str, lines: &str, oracle: &str) -> String {
    format!("Name:Culler\nManaCost:2 B\nTypes:{types}\n{lines}\nOracle:{oracle}")
}

const FORGET: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True";

#[test]
fn somebody_picks_what_is_destroyed() {
    let theirs = card(
        "Sorcery",
        "A:SP$ Sacrifice | ValidTgts$ Opponent | SacValid$ Artifact | Destroy$ True",
        "Target opponent chooses an artifact they control. Destroy that artifact.",
    );
    assert_reads(
        &theirs,
        &[
            "Effect::ChooseCardEx { chooser: PlayerRel::Chosen, zone: ChooseZone::Battlefield",
            "Filter::ControlledBy(PlayerRel::Chosen)",
            "then: &[Effect::DestroyAll { filter: &Filter::IsRemembered, no_regen: false }]",
        ],
    );
    let both = card(
        "Sorcery",
        "A:SP$ Sacrifice | Defined$ You | SacValid$ Land.withoutIndestructible | Amount$ 3 | SubAbility$ Theirs | Destroy$ True\n\
         SVar:Theirs:DB$ Sacrifice | ValidTgts$ Opponent | SacValid$ Land.withoutIndestructible | Amount$ 3 | Destroy$ True",
        "You destroy three lands you control, then target opponent destroys three lands they control.",
    );
    assert_reads(
        &both,
        &[
            "chooser: PlayerRel::You",
            "chooser: PlayerRel::Chosen",
            "min: 3, max: Amount::Fixed(3)",
        ],
    );
    assert!(!text(&both).contains("ndestructible"));
}

#[test]
fn one_land_of_each_basic_type_is_destroyed() {
    let source = card(
        "Artifact Creature Golem",
        "PT:5/5\nT:Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Any | Destination$ Battlefield | Execute$ Pick\n\
         SVar:Pick:DB$ ChooseCard | Defined$ You | Choices$ Land | EachBasicType$ True | SubAbility$ Break\n\
         SVar:Break:DB$ DestroyAll | ValidCards$ Card.ChosenCard",
        "When Culler enters, choose a land of each basic land type, then destroy those lands.",
    );
    let got = text(&source);
    assert_eq!(got.matches("Effect::ChooseCardEx").count(), 5, "{got}");
    assert_eq!(got.matches("Effect::DestroyAll").count(), 1, "{got}");
    for land in ["PLAINS", "ISLAND", "SWAMP", "MOUNTAIN", "FOREST"] {
        assert!(got.contains(land), "{land} is missing from {got}");
    }
}

#[test]
fn whoever_has_the_most_pays() {
    let source = card(
        "Creature Worm",
        "PT:4/4\nT:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Pay\n\
         SVar:Pay:DB$ Sacrifice | Amount$ 3 | SacValid$ Land | Defined$ Player.withMostTypeLand",
        "Whenever Culler attacks, each player who controls the most lands sacrifices three lands.",
    );
    assert_reads(
        &source,
        &[
            "Amount::HighestControlledCount { among: PlayerRel::EachPlayer, filter: &Filter::LAND }",
            "then: &[Effect::SacrificeAmountForPlayers { who: PlayerRel::RememberedPlayer, filter: &Filter::LAND, amount: Amount::Fixed(3) }]",
        ],
    );
}

#[test]
fn a_legendary_one_costs_another() {
    let source = card(
        "Sorcery",
        "A:SP$ Destroy | ValidTgts$ Land | SubAbility$ More\n\
         SVar:More:DB$ Sacrifice | Defined$ TargetedController | SacValid$ Land | ConditionDefined$ Targeted | ConditionPresent$ Land.Legendary | ConditionCompare$ EQ1",
        "Destroy target land. If that land was legendary, its controller sacrifices another land.",
    );
    assert_reads(
        &source,
        &[
            "Effect::RememberTargetsThen { then: &[Effect::destroy(",
            "Condition::RememberedMatches(&WAS1), then: &[Effect::SacrificeFilter { who: PlayerRel::ControllerOfTarget",
            "Filter::NotRemembered",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("ConditionCompare$ EQ1", "ConditionCompare$ EQ0"),
            ("sacrifices another land", "sacrifices a land"),
        ],
    );
}

#[test]
fn the_target_is_given_up() {
    let source = card(
        "Creature Shaman",
        "PT:4/4\nT:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | Execute$ Take | CombatDamage$ True\n\
         SVar:Take:DB$ SacrificeAll | Defined$ Targeted | ValidTgts$ Creature.ControlledBy TriggeredTarget",
        "Whenever Culler deals combat damage to a player, choose target creature that player controls. The player sacrifices that creature.",
    );
    assert_reads(
        &source,
        &[
            "Effect::RememberTargetsThen { then: &[Effect::SacrificeAll { filter: &Filter::IsRemembered }] }",
        ],
    );
}

#[test]
fn you_and_an_opponent_share_it() {
    let source = card(
        "Sorcery",
        &format!(
            "A:SP$ ChoosePlayer | Defined$ You | Choices$ Player.Opponent | SubAbility$ Give\n\
             SVar:Give:DB$ Sacrifice | Defined$ Player.Chosen,You | SacValid$ Creature | RememberSacrificed$ True | SubAbility$ Each\n\
             SVar:Each:DB$ RepeatEach | RepeatPlayers$ Player.Chosen,You | RepeatSubAbility$ Draw | SubAbility$ Again\n\
             SVar:Draw:DB$ Draw | Defined$ Player.IsRemembered | NumCards$ 3 | ConditionCheckSVar$ X | ConditionSVarCompare$ GE1\n\
             SVar:X:RememberedLKI$Valid Creature.RememberedPlayerCtrl\n\
             SVar:Again:DB$ ChoosePlayer | Defined$ You | Choices$ Player.Opponent | SubAbility$ Mine\n\
             SVar:Mine:DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ChangeType$ Artifact.YouCtrl | ChangeNum$ 1 | Hidden$ True | Mandatory$ True | SubAbility$ Yours\n\
             SVar:Yours:DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ChangeType$ Artifact.ChosenCtrl | DefinedPlayer$ ChosenPlayer | Chooser$ ChosenPlayer | ChangeNum$ 1 | Hidden$ True | Mandatory$ True | SubAbility$ Forget\n{FORGET}"
        ),
        "Choose an opponent. You and that player each sacrifice a creature. Each player who sacrificed a creature this way draws three cards. Choose an opponent. Return an artifact card from your graveyard to the battlefield, then that player returns an artifact card from their graveyard to the battlefield.",
    );
    assert_reads(
        &source,
        &[
            "first: &[Effect::ChoosePlayerFrom { among: PlayerRel::You }, Effect::ChoosePlayerFrom { among: PlayerRel::EachOpponent }]",
            "Effect::DrawCardsFor { amount: Amount::Fixed(3), who: PlayerRel::RememberedController }",
            "zone: ChooseZone::Graveyard(PlayerRel::Chosen)",
            "owner_control: true",
        ],
    );
}

#[test]
fn a_basic_land_for_each_one_lost() {
    let given = card(
        "Sorcery",
        &format!(
            "A:SP$ SacrificeAll | ValidCards$ Artifact,Land.nonBasic | RememberSacrificed$ True | SubAbility$ Each\n\
             SVar:Each:DB$ RepeatEach | DefinedCards$ DirectRemembered.Land | UseImprinted$ True | RepeatSubAbility$ Find | ClearRemembered$ True | SubAbility$ Shuffle\n\
             SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Land.Basic | Tapped$ True | RememberSearcher$ True | DefinedPlayer$ ImprintedController | Chooser$ ImprintedController | NoShuffle$ True | Optional$ True\n\
             SVar:Shuffle:DB$ Shuffle | Defined$ Player.IsRemembered | SubAbility$ Forget\n{FORGET}"
        ),
        "Each player sacrifices all artifacts and nonbasic lands they control. For each land sacrificed this way, its controller may search their library for a basic land card and put it onto the battlefield tapped. Then each player who searched their library this way shuffles.",
    );
    assert_reads(
        &given,
        &[
            "Amount::RememberedMatching(&Filter::And(&[Filter::LAND, Filter::ControlledBy(PlayerRel::EventPlayer)]))",
            "Effect::PlayersSearch { players: PlayerRel::EventPlayer",
            "find: &Find::BATTLEFIELD_TAPPED",
        ],
    );
    let exiled = card(
        "Sorcery",
        &format!(
            "A:SP$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Artifact.YouDontCtrl | SubAbility$ Each | RememberLKI$ True\n\
             SVar:Each:DB$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ Find | SubAbility$ Forget\n\
             SVar:Find:DB$ ChangeZone | Optional$ True | Origin$ Library | Destination$ Battlefield | Tapped$ True | ChangeType$ Land.Basic | ChangeNum$ X | DefinedPlayer$ Player.IsRemembered | ConditionCheckSVar$ X | ConditionSVarCompare$ GE1\n\
             SVar:X:RememberedLKI$Valid Card.RememberedPlayerCtrl\n{FORGET}\nK:Overload:3 B B"
        ),
        "Exile target artifact you don't control. For each artifact exiled this way, its controller searches their library for a basic land card. Those players put those cards onto the battlefield tapped, then shuffle.",
    );
    let got = text(&exiled);
    assert!(
        got.contains("first: &[Effect::exile(TargetSpec::Object(&"),
        "{got}"
    );
    assert!(
        got.contains("first: &[Effect::ExileAll { filter: &"),
        "{got}"
    );
}

#[test]
fn a_token_for_everything_paid() {
    let source = card(
        "Creature Horror",
        "PT:1/1\nA:AB$ Token | Cost$ 2 Sac<X/Creature.Other> | TokenAmount$ Y | TokenScript$ r_1_1_goblin | TokenOwner$ You\n\
         SVar:X:Count$xPaid\nSVar:Y:Sacrificed$Valid Creature",
        "{2}, Sacrifice Culler and any number of other creatures: Create a token for each creature sacrificed this way.",
    );
    let got = read_with_tokens(&source).abilities.join("\n");
    assert!(
        got.contains("Amount::Plus { base: &Amount::X, offset: 1 }"),
        "{got}"
    );
    assert!(refused_with_tokens(&source.replace(
        "for each creature sacrificed",
        "for each one sacrificed"
    )));
}
