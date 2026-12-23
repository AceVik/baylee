//! Invented scripts for cards exiled off the top of a library and for the
//! greatest number discarded: what reads, and what a word away does not.
use super::*;

/// The abilities of a card that must read, one per line.
fn text(script: &str) -> String {
    let card = read(script);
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

const PLAY: &str = "SVar:Grant:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ May | Duration$ Permanent | ForgetOnMoved$ Exile | SubAbility$ Clean\nSVar:May:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile\nSVar:Clean:DB$ Cleanup | ClearRemembered$ True\n";

fn spell(body: &str, oracle: &str) -> String {
    format!("Name:Pickpocket\nManaCost:2 B\nTypes:Sorcery\nA:SP$ {body}\n{PLAY}Oracle:{oracle}")
}

#[test]
fn a_card_looked_at_and_exiled_face_down_may_be_played() {
    let source = spell(
        "Dig | ValidTgts$ Opponent | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | ExileFaceDown$ True | WithMayLook$ True | RememberChanged$ True | SubAbility$ Grant",
        "Look at the top two cards of target opponent's library, then exile them face down. You may play them for as long as they remain exiled.",
    );
    assert_reads(
        &source,
        &[
            "Effect::CaptureAffected",
            "library: PlayerRel::Chosen, count: Amount::Fixed(2)",
            "min_pick: u8::MAX, max_pick: u8::MAX",
            "PeekPickDest::ExileFaceDown { seen_by: Some(PlayerRel::You) }",
            "permission: ExilePermission::play(PlayWindow::WhileExiled) }",
            "TargetSpec::AnyOpponent",
        ],
    );
    assert_refused_without(
        &source,
        &[
            // The card lets you look; a script that does not say so is short.
            (" | WithMayLook$ True", ""),
            ("Remembered | StaticAbilities", "Targeted | StaticAbilities"),
            ("ForgetOnMoved$ Exile", "ForgetOnMoved$ Battlefield"),
            (
                "ExileFaceDown$ True",
                "ExileFaceDown$ True | WithCounters$ P1P1",
            ),
        ],
    );
}

#[test]
fn each_opponent_loses_a_card_and_only_the_corrupted_ones_when_it_says_so() {
    let source = spell(
        "Dig | Defined$ Opponent | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | ExileFaceDown$ True | WithMayLook$ True | RememberChanged$ True | SubAbility$ Grant",
        "Exile the top card of each opponent's library face down. You may look at and play those cards for as long as they remain exiled.",
    );
    let got = text(&source);
    assert!(got.contains("players: PlayerRel::EachOpponent"), "{got}");
    assert!(got.contains("library: PlayerRel::EventPlayer"), "{got}");
    assert!(!got.contains("Poison"), "{got}");
    let corrupted = source.replace("Defined$ Opponent", "Defined$ Opponent.IsCorrupted");
    assert_reads(
        &corrupted,
        &["kind: CounterKind::Poison }, 3)", "PlayerRel::EachOpponent"],
    );
}

#[test]
fn one_of_several_cards_is_picked_and_the_rest_goes_where_it_says() {
    let source = spell(
        "Dig | ValidTgts$ Opponent | DigNum$ 4 | ChangeNum$ 1 | DestinationZone$ Exile | DestinationZone2$ Library | LibraryPosition2$ -1 | RestRandomOrder$ True | ExileFaceDown$ True | WithMayLook$ True | RememberChanged$ True | SubAbility$ Grant",
        "Look at the top four cards of target opponent's library, exile one of them face down, then put the rest on the bottom of that library in a random order. You may play that card for as long as it remains exiled.",
    );
    assert_reads(
        &source,
        &[
            "min_pick: 1, max_pick: 1",
            "PeekRestDest::BottomOfLibrary { random: true }",
        ],
    );
    assert_reads(
        &source.replace(
            "DestinationZone2$ Library | LibraryPosition2$ -1 | RestRandomOrder$ True",
            "DestinationZone2$ Graveyard",
        ),
        &["PeekRestDest::Graveyard"],
    );
    assert_refused_without(
        &source,
        &[
            ("LibraryPosition2$ -1", "LibraryPosition2$ 0"),
            ("DestinationZone2$ Library", "DestinationZone2$ Hand"),
        ],
    );
}

#[test]
fn a_card_picked_face_up_may_be_cast_this_turn() {
    let source = spell(
        "Dig | DigNum$ 5 | Optional$ True | ChangeValid$ Creature | DestinationZone$ Exile | RestRandomOrder$ True | RememberChanged$ True | SubAbility$ Grant",
        "Look at the top five cards of your library. You may exile a creature card from among them. Put the rest on the bottom of your library in a random order. You may cast it this turn.",
    )
    .replace(" | Duration$ Permanent", "")
    .replace("Card.IsRemembered", "Card.IsRemembered+nonLand");
    assert_reads(
        &source,
        &[
            "library: PlayerRel::You, count: Amount::Fixed(5)",
            "filter: &Filter::CREATURE",
            "min_pick: 0, max_pick: 1, picked: PeekPickDest::Exile,",
            "ExilePermission::cast(PlayWindow::ThisTurn)",
        ],
    );
}

#[test]
fn the_excess_damage_is_how_many_cards_are_looked_at() {
    let source = spell(
        "DealDamage | ValidTgts$ Creature | NumDmg$ 5 | ExcessSVar$ Over | SubAbility$ Look",
        "This spell deals 5 damage to target creature. Look at the top X cards of your library, where X is the excess damage dealt this way. You may exile one of those cards. Put the rest on the bottom of your library in a random order. You may play the exiled card this turn.",
    )
    .replace(
        "SVar:Grant",
        "SVar:Look:DB$ Dig | DigNum$ Over | ChangeNum$ 1 | Optional$ True | DestinationZone$ Exile | RestRandomOrder$ True | RememberChanged$ True | SubAbility$ Grant\nSVar:Grant",
    );
    assert_reads(
        &source,
        &[
            "count: Amount::ThisWay(ThisWay::ExcessDamage)",
            "min_pick: 0, max_pick: 1",
        ],
    );
    assert_refused_without(&source, &[("DigNum$ Over", "DigNum$ Under")]);
}

#[test]
fn the_card_says_which_mana_may_be_spent() {
    let source = spell(
        "Dig | ValidTgts$ Opponent | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | ExileFaceDown$ True | WithMayLook$ True | RememberChanged$ True | SubAbility$ Grant",
        "Exile the top card of target opponent's library face down. You may look at and play that card for as long as it remains exiled, and you may spend mana as though it were mana of any type to cast that spell.",
    )
    .replace("MayPlay$ True", "MayPlay$ True | MayPlayIgnoreType$ True");
    assert_reads(&source, &["spend_mana_as_any_type()"]);
    assert_reads(
        &source.replace("mana of any type", "mana of any color"),
        &["spend_mana_as_any_color()"],
    );
}

#[test]
fn everyone_draws_the_greatest_number_a_player_discarded() {
    let source = "Name:Waterwheel\nManaCost:2 U\nTypes:Sorcery\nA:SP$ Discard | Defined$ Player | Mode$ Hand | RememberDiscarded$ True | SubAbility$ Fill\nSVar:Fill:DB$ Draw | Defined$ Player | NumCards$ X | SubAbility$ Clean\nSVar:Clean:DB$ Cleanup | ClearRemembered$ True\nSVar:X:PlayerCountPlayers$HighestValidGraveyard,Library,Hand,Exile Card.IsRemembered+YouOwn\nOracle:Each player discards their hand, then draws cards equal to the greatest number of cards a player discarded this way.";
    assert_reads(
        source,
        &[
            "Effect::DiscardHand { who: PlayerRel::EachPlayer }",
            "amount: Amount::HighestThisWay(ThisWay::Discarded), who: PlayerRel::EachPlayer",
        ],
    );
    assert_refused_without(
        source,
        &[
            ("HighestValid", "LowestValid"),
            (
                "the greatest number of cards a player",
                "the number of cards they",
            ),
        ],
    );
}

#[test]
fn a_land_played_from_exile_has_its_own_trigger() {
    let source = "Name:Toll\nManaCost:2 R\nTypes:Enchantment\nT:Mode$ LandPlayed | Origin$ Exile | ValidCard$ Land.YouCtrl | TriggerZones$ Battlefield | Execute$ Gain\nSVar:Gain:DB$ GainLife | LifeAmount$ 1\nOracle:Whenever you play a land from exile, you gain 1 life.";
    assert_reads(
        source,
        &["Trigger::PlaysLandFrom { who: PlayerRel::You, from: LandOrigin::Exile }"],
    );
    assert_reads(
        &source.replace(
            "Origin$ Exile",
            "Origin$ Ante,Command,Exile,Graveyard,Library",
        ),
        &["from: LandOrigin::NoHand"],
    );
    assert_refused_without(
        source,
        &[
            ("Origin$ Exile", "Origin$ Graveyard,Exile"),
            ("Land.YouCtrl", "Land.YouCtrl+YouDontOwn"),
        ],
    );
}

#[test]
fn an_owner_puts_it_second_from_the_top_or_on_the_bottom() {
    let source = spell(
        "ChangeZone | ValidTgts$ Creature | AlternativeDecider$ TargetedOwner | Origin$ Battlefield | Destination$ Library | LibraryPosition$ 1 | DestinationAlternative$ Library | LibraryPositionAlternative$ -1",
        "The owner of target creature puts it into their library second from the top or on the bottom.",
    );
    assert_reads(&source, &["Effect::OwnerPutsSecondFromTopOrBottom {"]);
    assert_reads(
        &source.replace("LibraryPosition$ 1", "LibraryPosition$ 0"),
        &["Effect::OwnerPutsOnTopOrBottom {"],
    );
    assert_refused_without(
        &source,
        &[
            ("LibraryPosition$ 1", "LibraryPosition$ 2"),
            (
                "AlternativeDecider$ TargetedOwner",
                "AlternativeDecider$ Opponent",
            ),
        ],
    );
}

/// One of the cards looked at is exiled for good; and cards nobody plays are
/// exiled face down, with and without a look at them.
#[test]
fn cards_are_exiled_without_a_permission_to_play_them() {
    let sorcery = |line: &str| {
        format!("Name:Pickpocket\nManaCost:2 B\nTypes:Sorcery\nA:SP$ Dig | {line}\nOracle:Do it.")
    };
    for (line, parts) in [
        (
            "DigNum$ 3 | DestinationZone$ Exile",
            [
                "min_pick: 1, max_pick: 1, picked: PeekPickDest::Exile",
                "rest: PeekRestDest::BottomOfLibrary { random: false }",
            ],
        ),
        (
            "Defined$ You | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | ExileFaceDown$ True | NoReveal$ True",
            [
                "library: PlayerRel::You, count: Amount::Fixed(2)",
                "picked: PeekPickDest::ExileFaceDown { seen_by: None }",
            ],
        ),
        (
            "ValidTgts$ Opponent | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | ExileFaceDown$ True",
            [
                "library: PlayerRel::Chosen",
                "picked: PeekPickDest::ExileFaceDown { seen_by: None }",
            ],
        ),
        (
            "Defined$ You | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | ExileFaceDown$ True | WithMayLook$ True",
            [
                "min_pick: u8::MAX",
                "picked: PeekPickDest::ExileFaceDown { seen_by: Some(PlayerRel::You) }",
            ],
        ),
    ] {
        assert_reads(&sorcery(line), &parts);
    }
}
