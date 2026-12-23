//! Invented scripts for cards that come onto the battlefield face down: what
//! reads, and what a word away does not.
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

fn sorcery(line: &str, more: &str, oracle: &str) -> String {
    format!("Name:Mask\nManaCost:2 U\nTypes:Sorcery\nA:SP$ {line}\n{more}\nOracle:{oracle}")
}

/// An enchantment with one trigger.
fn watcher(trigger: &str, more: &str, oracle: &str) -> String {
    format!("Name:Mask\nManaCost:2 U\nTypes:Enchantment\n{trigger}\n{more}\nOracle:{oracle}")
}

const HITS: &str = "T:Mode$ DamageDoneOnce | ValidSource$ Creature.YouCtrl | ValidTarget$ Player | CombatDamage$ True | TriggerZones$ Battlefield | Execute$ Do";
const DIES: &str = "T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature.YouCtrl+!token | TriggerZones$ Battlefield | Execute$ Do";
const FORGET: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True";

#[test]
fn the_top_cards_are_cloaked() {
    let source = sorcery(
        "Cloak | Defined$ TopOfLibrary | Amount$ 2",
        "",
        "Cloak the top two cards of your library.",
    );
    assert_reads(
        &source,
        &[
            "FaceDownCards::Top { library: PlayerRel::You, count: Amount::Fixed(2) }",
            "under: Some(PlayerRel::You)",
            "how: FaceDownAs::Cloaked",
        ],
    );
    assert_refused_without(&source, &[("TopOfLibrary", "BottomOfLibrary")]);
}

#[test]
fn a_cloaked_card_is_spoken_of_afterwards() {
    let source = sorcery(
        "Cloak | Defined$ TopOfLibrary | RememberCloaked$ True | SubAbility$ Grow",
        &format!(
            "SVar:Grow:DB$ PutCounter | Defined$ Remembered | CounterType$ P1P1 | CounterNum$ 2 | SubAbility$ Forget\n{FORGET}"
        ),
        "Cloak the top card of your library, then put two +1/+1 counters on it.",
    );
    assert_reads(
        &source,
        &["Effect::CaptureAffected", "FaceDownAs::Cloaked", "P1P1"],
    );
}

#[test]
fn the_damaged_players_top_card_is_manifested() {
    let source = watcher(
        HITS,
        "SVar:Do:DB$ Manifest | Amount$ 1 | Defined$ ValidLibrary Card.TopLibrary+OwnedBy TriggeredTarget",
        "Whenever one or more creatures you control deal combat damage to a player, manifest the top card of that player's library.",
    );
    assert_reads(
        &source,
        &[
            "FaceDownCards::Top { library: PlayerRel::",
            "under: Some(PlayerRel::You)",
            "how: FaceDownAs::Manifested",
        ],
    );
    assert!(!text(&source).contains("library: PlayerRel::You"));
    assert_refused_without(
        &source,
        &[
            ("Amount$ 1", "Amount$ 2"),
            ("Card.TopLibrary+OwnedBy", "Creature.OwnedBy"),
        ],
    );
}

#[test]
fn a_card_from_the_hand_is_manifested() {
    let source = sorcery(
        "Manifest | Choices$ Card.YouCtrl | ChoiceZone$ Hand",
        "",
        "Manifest a card from your hand.",
    );
    assert_reads(
        &source,
        &[
            "ChooseZone::Hand(PlayerRel::You)",
            "min: 1, max: Amount::Fixed(1)",
            "FaceDownCards::Of(DefinedObjects::Found)",
            "how: FaceDownAs::Manifested",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("ChoiceZone$ Hand", "ChoiceZone$ Graveyard"),
            ("Card.YouCtrl", "Creature.YouCtrl"),
            ("Card.YouCtrl", "Card.YouCtrl | Amount$ 2"),
        ],
    );
}

#[test]
fn cards_come_as_what_the_line_says() {
    let source = watcher(
        HITS,
        "SVar:Do:DB$ Dig | Defined$ TriggeredTarget | DigNum$ 2 | GainControl$ True | ChangeNum$ All | DestinationZone$ Battlefield | FaceDown$ True | FaceDownPower$ 1 | FaceDownToughness$ 3 | FaceDownSetType$ Artifact & Creature & Wizard",
        "Whenever one or more creatures you control deal combat damage to a player, put the top two cards of that player's library onto the battlefield face down under your control. They're 1/3 Wizard artifact creatures.",
    );
    assert_reads(
        &source,
        &[
            "count: Amount::Fixed(2)",
            "under: Some(PlayerRel::You)",
            "FaceDownAs::Plain(FaceDownSpec {",
            "TypeSet::ARTIFACT.union(TypeSet::CREATURE)",
            "power: Some(1), toughness: Some(3)",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("ChangeNum$ All", "ChangeNum$ 1"),
            ("GainControl$ True", "GainControl$ Opponent"),
        ],
    );
}

/// A land has no power or toughness (CR 208.3), and without `GainControl` it
/// comes back under its owner's control.
#[test]
fn a_creature_that_died_comes_back_as_a_land() {
    let source = watcher(
        DIES,
        "SVar:Do:DB$ ChangeZone | Defined$ TriggeredNewCardLKICopy | Origin$ Graveyard | Destination$ Battlefield | FaceDown$ True | FaceDownSetType$ Land & Forest",
        "Whenever a nontoken creature you control dies, return it to the battlefield face down under its owner's control. It's a Forest land.",
    );
    assert_reads(
        &source,
        &[
            "DefinedObjects::Spec(TargetSpec::EventObject)",
            "under: None",
            "types: TypeSet::LAND",
            "power: None, toughness: None",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("Origin$ Graveyard", "Origin$ Exile"),
            ("Land & Forest", "Land & Forest | FaceDownPower$ 3"),
        ],
    );
}

#[test]
fn only_a_permanent_card_comes_back() {
    let source = watcher(
        DIES,
        &format!(
            "SVar:Do:DB$ ChangeZone | Defined$ TriggeredNewCardLKICopy | Origin$ Graveyard | Destination$ Battlefield | FaceDown$ True | RememberChanged$ True | SubAbility$ Up | ConditionDefined$ TriggeredCard | ConditionPresent$ Card.Permanent\nSVar:Up:DB$ SetState | Defined$ Remembered | Mode$ TurnFaceUp | SubAbility$ Forget\n{FORGET}"
        ),
        "Whenever a nontoken creature you control dies, return it to the battlefield face down under its owner's control if it's a permanent card, then turn it face up.",
    );
    assert_reads(
        &source,
        &[
            "only: &FACE_DOWN",
            "FaceDownAs::Plain(FaceDownSpec::DEFAULT)",
            "StateSubject::Remembered",
            "StateTransition::TurnFaceUp",
        ],
    );
    assert_refused_without(&source, &[("Card.Permanent", "Card.Creature")]);
}

#[test]
fn the_creature_cards_milled_come_face_down() {
    let source = sorcery(
        "Mill | Defined$ Opponent | NumCards$ 3 | RememberMilled$ True | SubAbility$ Raise",
        &format!(
            "SVar:Raise:DB$ ChangeZone | Origin$ Graveyard,Exile | GainControl$ True | Destination$ Battlefield | Defined$ Remembered.Creature | FaceDown$ True | FaceDownSetType$ Creature | SubAbility$ Forget\n{FORGET}"
        ),
        "Each opponent mills three cards. Put all creature cards milled this way onto the battlefield face down under your control. They're 2/2 creatures.",
    );
    assert_reads(
        &source,
        &[
            "Effect::CaptureAffected",
            "cards: FaceDownCards::Remembered, only: &Filter::CREATURE",
        ],
    );
}

#[test]
fn any_number_of_held_cards_comes_face_down() {
    let source = sorcery(
        "ChangeZone | Origin$ Hand | Destination$ Battlefield | ChangeType$ Card | ChangeNum$ X | FaceDown$ True | FaceDownPower$ 5 | FaceDownToughness$ 5 | FaceDownSetType$ Artifact & Creature",
        "SVar:X:Count$ValidHand Card.YouOwn",
        "Put any number of cards from your hand onto the battlefield face down. They're 5/5 artifact creatures.",
    );
    assert_reads(
        &source,
        &[
            "ChooseZone::Hand(PlayerRel::You)",
            "min: 0, max: Amount::Fixed(255)",
            "power: Some(5), toughness: Some(5)",
        ],
    );
    assert_refused_without(
        &source,
        &[
            (
                "Count$ValidHand Card.YouOwn",
                "Count$ValidHand Creature.YouOwn",
            ),
            ("ChangeType$ Card", "ChangeType$ Creature"),
        ],
    );
}

#[test]
fn dread_is_manifested_once_for_each_x() {
    let source = sorcery(
        "ManifestDread | Amount$ X",
        "SVar:X:Count$xPaid",
        "Manifest dread X times.",
    )
    .replace("ManaCost:2 U", "ManaCost:X U");
    assert_reads(
        &source,
        &[
            "effects: &[Effect::ManifestDread]",
            "max_times: Some(Amount::X)",
            "optional: false",
        ],
    );
}

/// What a chapter exiles is found by the chapter that speaks of it.
#[test]
fn a_graveyard_exiled_with_the_card_is_linked_to_it() {
    let back = "SVar:Back:DB$ ChangeZoneAll | Origin$ Exile | GainControl$ True | Destination$ Battlefield | ChangeType$ Card.Creature+ExiledWithSource | FaceDown$ True | FaceDownSetType$ Artifact & Creature & Wizard";
    let saga = |last: &str, words: &str| {
        format!(
            "Name:Mask\nManaCost:2 B\nTypes:Enchantment Saga\nK:Chapter:2:Bury,Back\n\
             SVar:Bury:DB$ ChangeZoneAll | ValidTgts$ Player | Origin$ Graveyard | Destination$ Exile | ChangeType$ Card\n{last}\nOracle:I — Exile target player's graveyard.\\nII — {words}"
        )
    };
    let linked = saga(
        back,
        "Put all creature cards exiled with Mask onto the battlefield face down under your control. They're 2/2 Wizard artifact creatures.",
    );
    assert_reads(
        &linked,
        &[
            "zone: ChooseZone::Graveyard(PlayerRel::Chosen)",
            "not_chosen_movement: ChooseMove::ExileLinked",
            "DefinedObjects::AllInZone { zone: ZoneSel::LinkedExile, filter: &Filter::CREATURE }",
        ],
    );
    assert!(!text(&linked).contains("Effect::ExileGraveyard"));
    let plain = saga("SVar:Back:DB$ Draw", "Draw a card.");
    assert_reads(
        &plain,
        &["Effect::ExileGraveyard { player: PlayerRel::Chosen }"],
    );
}

/// The cards looked at stay in the library until some of them are picked.
#[test]
fn some_of_the_cards_looked_at_are_put_face_down() {
    let source = sorcery(
        "Dig | DigNum$ 4 | SkipReorder$ True | ChangeNum$ 2 | DestinationZone$ Library | RememberChanged$ True | LibraryPosition$ 0 | RestRandomOrder$ True | SubAbility$ Do",
        &format!("SVar:Do:DB$ Cloak | Defined$ Remembered | SubAbility$ Forget\n{FORGET}"),
        "Look at the top four cards of your library, cloak two of them, and put the rest on the bottom of your library in a random order.",
    );
    assert_reads(
        &source,
        &[
            "count: Amount::Fixed(4), reveal_all: false, reveal_chosen: false",
            "min: 2, max: Amount::Fixed(2), reveal_chosen: false, movement: ChooseMove::None, not_chosen_movement: ChooseMove::BottomOfLibraryRandom",
            "cards: FaceDownCards::Of(DefinedObjects::Found)",
            "how: FaceDownAs::Cloaked",
        ],
    );
    assert_refused_without(
        &source,
        &[
            ("DB$ Cloak", "DB$ Manifest"),
            ("ChangeNum$ 2", "ChangeNum$ 1"),
            ("RestRandomOrder$ True | ", ""),
            ("in a random order", "in any order"),
        ],
    );
    let other = sorcery(
        "Dig | DigNum$ 2 | ChangeNum$ 1 | RememberChanged$ True | DestinationZone$ Library | LibraryPosition$ 0 | LibraryPosition2$ 0 | SkipReorder$ True | SubAbility$ Do",
        &format!(
            "SVar:Do:DB$ Manifest | Amount$ 1 | Defined$ Remembered | SubAbility$ Other\nSVar:Other:DB$ Dig | DigNum$ 1 | ChangeNum$ 1 | NoReveal$ True | NoLooking$ True | Optional$ True | DestinationZone$ Library | LibraryPosition$ 0 | SubAbility$ Forget\n{FORGET}"
        ),
        "Look at the top two cards of your library. Manifest one of those cards, then put the other on the top or bottom of your library.",
    );
    assert_reads(
        &other,
        &[
            "min: 1, max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::None, not_chosen_movement: ChooseMove::None",
            "how: FaceDownAs::Manifested",
            "min: 0, max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::TopOfLibrary, not_chosen_movement: ChooseMove::BottomOfLibrary",
        ],
    );
    assert_refused_without(
        &other,
        &[
            ("DigNum$ 2", "DigNum$ 3"),
            ("Optional$ True | ", ""),
            ("on the top or bottom", "on the bottom"),
        ],
    );
}
