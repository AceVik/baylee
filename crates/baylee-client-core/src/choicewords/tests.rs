use super::asked::{self, Options};
use super::option_words;
use super::words::Onto;
use crate::i18n::Lang;
use crate::test_support::{ViewBuilder, printed};
use baylee_cards_dsl::{AbilityDef, CardDef};
use baylee_core::ids::{AbilityRef, CardIndex, ObjectId, PlayerId};
use baylee_core::mana::ManaCost;
use baylee_engine::choice::{CastModeDesc, CastModeKind};
use baylee_engine::engine::DecisionNote;
use baylee_view::{PlayerView, PublicObject, RulesFace, StackItem};

/// Every definition a game can hold: the pool's, and those an old record
/// still plays (`baylee_cards::legacy`).
fn definitions() -> Vec<&'static CardDef> {
    let mut all: Vec<&'static CardDef> = Vec::new();
    for def in baylee_cards::all() {
        all.push(def);
        let index = def.index;
        let mut before = None;
        for revision in 0..baylee_core::preset::RULES_REVISION {
            let old = baylee_cards::legacy::before(index, revision);
            if let Some(old) = old
                && before.is_none_or(|seen: &CardDef| !std::ptr::eq(seen, old))
            {
                all.push(old);
                before = Some(old);
            }
        }
    }
    all
}

/// Each ability list of `def` once: a card of one face keeps its abilities
/// where every face would read them.
fn ability_lists(def: &'static CardDef) -> Vec<&'static [AbilityDef]> {
    let mut lists: Vec<&'static [AbilityDef]> = Vec::new();
    for list in (0..def.faces.len())
        .map(|face| def.abilities_for_face(face))
        .chain([def.abilities])
    {
        if !list.is_empty() && !lists.iter().any(|seen| std::ptr::eq(*seen, list)) {
            lists.push(list);
        }
    }
    lists
}

/// Every numbering the engine may offer `choice` under.
fn offers(choice: Options) -> Vec<Vec<usize>> {
    use baylee_cards_dsl::Effect;
    let first = |n: usize| (0..n).collect::<Vec<_>>();
    match choice {
        Options::Effects(options, _) => {
            let kept = options
                .iter()
                .filter(|effect| !matches!(effect, Effect::UntapSelf))
                .count();
            let mut offers = vec![first(options.len())];
            if kept != options.len() {
                offers.push(first(kept));
            }
            offers
        }
        Options::Kept(options, _) => vec![first(options.len()), vec![options.len() - 1]],
        Options::Shapes(shapes) => vec![first(shapes.len())],
        Options::Labels(labels) => vec![first(labels.len())],
        Options::Sides(choice) => vec![first(choice.labels.len())],
        // Any one of two costs may be out of reach.
        Options::Costs(costs, _) => vec![first(costs.len() + 1), first(costs.len())],
        Options::Numbers { min, max } => vec![(usize::from(min)..=usize::from(max)).collect()],
    }
}

/// What two lines of the chooser hold: its sheet is 440 pixels wide and a row
/// wraps at about 60 characters.
const TWO_LINES: usize = 110;

/// Whether `row` begins a second time after a comma. A creature type is a
/// name and keeps its letter.
fn large_inside(row: &str) -> bool {
    row.split([',', ':'])
        .skip(1)
        .map(str::trim_start)
        .filter(|part| *part != "Wall")
        .any(|part| part.starts_with(char::is_uppercase))
}

/// No option of the pool is a bare number. Walked over
/// every definition, every place one can hide a choice in and every language,
/// and the walk is held to the definitions' own text, so a new place to hide
/// one in fails here too.
#[test]
fn every_option_of_the_pool_says_what_it_does() {
    let mut wordless = Vec::new();
    let mut unseen = Vec::new();
    let (mut made, mut entered) = (0, 0);
    for def in definitions() {
        let name = def.faces[0].name;
        let resolving: Vec<Options> = ability_lists(def)
            .into_iter()
            .flatten()
            .flat_map(asked::as_it_resolves)
            .collect();
        let entering: Vec<Options> = def.faces.iter().flat_map(asked::as_it_enters).collect();
        let text = format!("{def:?}");
        let said = |needle: &str| text.matches(needle).count();
        let found = |is: fn(&Options) -> bool| {
            resolving
                .iter()
                .chain(&entering)
                .filter(|choice| is(choice))
                .count()
        };
        for (kind, in_text, in_walk) in [
            (
                "ChooseOne",
                said("ChooseOne {") + said("ChooseOneRestricted {"),
                found(|c| matches!(c, Options::Effects(..) | Options::Kept(..))),
            ),
            (
                "ChooseShape",
                said("ChooseShape("),
                found(|c| matches!(c, Options::Shapes(_))),
            ),
            (
                "labels",
                said("ChooseMode("),
                found(|c| matches!(c, Options::Labels(_) | Options::Sides(_))),
            ),
            (
                "costs",
                said("PlayerMayPayOneOfCostsOr {"),
                found(|c| matches!(c, Options::Costs(..))),
            ),
            (
                "numbers",
                said("SecretNumberGuess {"),
                found(|c| matches!(c, Options::Numbers { .. })),
            ),
        ] {
            if in_text != in_walk {
                unseen.push(format!("{name}: {in_text} {kind} written, {in_walk} read"));
            }
        }
        // "For each energy paid" is what this number is in the one card that
        // draws by it; another card's would need words of its own.
        let by_number = |choice: &Options| {
            matches!(choice, Options::Sides(_))
                && format!("{choice:?}").contains("ResolutionChosenNumber")
        };
        if resolving.iter().any(by_number) && !text.contains("pay_cost: Some(Energy)") {
            wordless.push(format!("{name}: a number that is no energy"));
        }
        made += resolving.len();
        entered += entering.len();
        for choice in resolving.into_iter().chain(entering) {
            for offered in offers(choice) {
                for lang in Lang::SUPPORTED {
                    let Some(words) = choice.words(lang, &offered, None) else {
                        wordless.push(format!("{name} ({lang:?}, {offered:?}): {choice:?}"));
                        break;
                    };
                    let mut distinct = words.clone();
                    distinct.sort();
                    distinct.dedup();
                    if words.len() != offered.len()
                        || distinct.len() != words.len()
                        || words
                            .iter()
                            .any(|w| w.trim().is_empty() || w.contains("{0}"))
                    {
                        wordless.push(format!("{name} ({lang:?}): {words:?}"));
                    }
                    if let Some(row) = words.iter().find(|w| w.chars().count() > TWO_LINES) {
                        wordless.push(format!("{name} ({lang:?}): more than two lines: {row}"));
                    }
                    if lang == Lang::En && words.iter().any(|row| large_inside(row)) {
                        wordless.push(format!("{name}: a large letter inside {words:?}"));
                    }
                }
            }
        }
    }
    assert!(unseen.is_empty(), "{unseen:#?}");
    assert!(
        wordless.is_empty(),
        "options without words of their own: {wordless:#?}"
    );
    assert!(made >= 90, "only {made} choices made while resolving");
    assert!(entered >= 13, "only {entered} choices made on entering");
}

/// What lets a question be read at all: one ability asks no two different
/// choices of one size, and a face that prints modes asks no other choice by
/// number. A card that breaks either keeps its numbers in the chooser, and
/// this says so before a player finds out.
#[test]
fn a_question_of_the_pool_has_one_reading() {
    let mut torn = Vec::new();
    for def in definitions() {
        let name = def.faces[0].name;
        let clashes = |choices: &[Options]| {
            choices.iter().any(|choice| {
                offers(*choice).into_iter().any(|offered| {
                    let own = choice.words(Lang::En, &offered, None);
                    choices.iter().any(|other| {
                        let said = other.words(Lang::En, &offered, None);
                        said.is_some() && said != own
                    })
                })
            })
        };
        for list in ability_lists(def) {
            for ability in list {
                if clashes(&asked::as_it_resolves(ability)) {
                    torn.push(format!("{name}: one ability, two choices of one size"));
                }
            }
        }
        for (face, printed) in def.faces.iter().enumerate() {
            let abilities = def.abilities_for_face(face);
            let any = !asked::as_it_enters(printed).is_empty()
                || abilities
                    .iter()
                    .any(|ability| !asked::as_it_resolves(ability).is_empty());
            if any && !baylee_cards::lines::face_modes(abilities).is_empty() {
                torn.push(format!("{name}: prints modes and asks another choice"));
            }
        }
    }
    assert!(torn.is_empty(), "{torn:#?}");
}

fn card(name: &str) -> CardIndex {
    baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("`{name}` is in the pool"))
}

/// `name` on the battlefield, showing its own rules.
fn permanent(slot: u32, name: &str) -> PublicObject {
    let mut object = printed(slot, 0, name, 0);
    let card = card(name);
    object.card.as_mut().expect("a card").index = card;
    object.rules = Some(RulesFace { card, face: 0 });
    object
}

/// Ability `index` of `printed_on` on the stack, from `source`.
fn ability(slot: u32, source: ObjectId, printed_on: &str, index: u32) -> PublicObject {
    let card = card(printed_on);
    let mut object = printed(slot, 0, printed_on, 0);
    object.card = None;
    object.stack_item = Some(StackItem::Ability {
        source,
        ability: Some(AbilityRef::new(card, index)),
        text: None,
        rules: Some(RulesFace { card, face: 0 }),
        token: None,
    });
    object
}

fn modes(of: impl IntoIterator<Item = usize>) -> Vec<CastModeDesc> {
    of.into_iter()
        .enumerate()
        .map(|(at, mode)| CastModeDesc {
            index: u32::try_from(at).expect("few options"),
            kind: CastModeKind::Mode(mode),
            cost: ManaCost::ZERO,
        })
        .collect()
}

fn table(battlefield: Vec<PublicObject>, stack: Vec<PublicObject>) -> PlayerView {
    ViewBuilder::new(2)
        .with_battlefield(0, battlefield)
        .with_stack(stack)
        .build()
}

/// The index of the one ability of `name` that asks a choice.
fn asking(name: &str) -> u32 {
    let at = baylee_cards::by_index(card(name))
        .expect("a card")
        .abilities_for_face(0)
        .iter()
        .position(|ability| !asked::as_it_resolves(ability).is_empty())
        .unwrap_or_else(|| panic!("{name} asks nothing"));
    u32::try_from(at).expect("few abilities")
}

fn said(name: &str, lang: Lang, of: impl IntoIterator<Item = usize>) -> Vec<String> {
    let source = permanent(1, name);
    let id = source.id;
    let view = table(vec![source], vec![ability(9, id, name, asking(name))]);
    option_words(lang, &view, id, &modes(of), None)
        .unwrap_or_else(|| panic!("{name}: no words in {lang:?}"))
}

#[test]
fn an_option_is_said_in_the_players_language() {
    assert_eq!(
        said("Emeria Shepherd", Lang::En, 0..2),
        [
            "Return it to the battlefield",
            "Return it to its owner's hand"
        ]
    );
    assert_eq!(
        said("Emeria Shepherd", Lang::De, 0..2),
        [
            "Ins Spiel zurückbringen",
            "Auf die Hand des Besitzers zurückbringen"
        ]
    );
    assert_eq!(
        said("Jodah's Avenger", Lang::En, 0..4),
        [
            "-1/-1, double strike",
            "-1/-1, protection from red",
            "-1/-1, vigilance",
            "-1/-1, shadow"
        ]
    );
    assert_eq!(
        said("Reckless Detective", Lang::En, 0..2),
        ["Sacrifice an artifact", "Discard a card"]
    );
    assert_eq!(
        said("Ballroom Brawlers", Lang::En, 0..2),
        ["First strike", "Lifelink"],
        "two instructions that give one keyword are read once"
    );
    assert_eq!(
        said("Mercurial Transformation", Lang::En, 0..2),
        [
            "Frog, blue, base power and toughness 1/1",
            "Octopus, blue, base power and toughness 4/4"
        ]
    );
    assert_eq!(said("Shaper Parasite", Lang::En, 0..2), ["+2/-2", "-2/+2"]);
}

/// The X of an option is the one its card counts. A size that counts two
/// things has no single X, and a row that said one would be wrong.
#[test]
fn a_counted_size_is_the_x_of_the_card() {
    use baylee_cards_dsl::{Amount, Duration, Effect, Filter, KeywordSet, ZoneSel};
    const fn count(filter: &'static Filter) -> Amount {
        Amount::CountOf {
            filter,
            zone: ZoneSel::Battlefield,
        }
    }
    static TORN: &[Effect] = &[Effect::PumpTarget {
        power: count(&Filter::CREATURE),
        toughness: count(&Filter::LAND),
        keywords: KeywordSet::EMPTY,
        duration: Duration::UntilEndOfTurn,
    }];
    for lang in Lang::SUPPORTED {
        assert_eq!(
            said("Liliana of the Dark Realms", lang, 0..2),
            ["+X/+X", "-X/-X"]
        );
    }
    let torn = Options::Effects(TORN, Onto::Target);
    assert_eq!(torn.words(Lang::En, &[0], None), None);
}

/// The words a card prints for an option are part of its sentence. Urborg
/// prints "loses first strike or swampwalk", and "first strike" alone reads
/// as the gift of what it takes away, so English says what the effect does
/// as every other language does.
#[test]
fn an_option_keeps_the_verb_and_the_sign_of_its_sentence() {
    assert_eq!(
        said("Urborg", Lang::En, 0..2),
        ["Loses first strike", "Loses swampwalk"]
    );
    assert_eq!(
        said("Urborg", Lang::De, 0..2),
        ["Verliert Erstschlag", "Verliert Sumpftarnung"]
    );
    // Urza's Avenger has shrunk by the time it asks: the -1/-1 is an
    // instruction of its own before the choice, and a row that named it
    // would announce a second one. Jodah's Avenger shrinks once per choice.
    assert_eq!(
        said("Urza's Avenger", Lang::En, 0..4),
        ["Banding", "Flying", "First strike", "Trample"]
    );
}

/// `AddCounter` goes on what the ability aims at, and on its own source when
/// it aims at nothing. "It" was the same word for both.
#[test]
fn a_counter_says_which_permanent_gets_it() {
    assert_eq!(
        said("Nature's Blessing", Lang::En, 0..4)[0],
        "Put 1 +1/+1 counter on the target"
    );
    assert_eq!(
        said("Jinxed Choker", Lang::En, 0..2),
        [
            "Put 1 charge counter on this permanent",
            "Remove 1 charge counter from this permanent"
        ]
    );
    assert_eq!(
        said("Jinxed Choker", Lang::De, 0..2),
        [
            "1 Ladungsmarke auf dieses Permanent legen",
            "1 Ladungsmarke von diesem Permanent entfernen"
        ]
    );
}

/// An ability that aims at a player and at nothing else puts its counters on
/// its source, and one that may aim at either is given no words rather than
/// the wrong ones. No card asks a choice in these shapes yet.
#[test]
fn a_counter_never_lands_on_a_player_in_words() {
    use baylee_cards_dsl::prelude::*;

    static CHOICE: &[Effect] = &[Effect::ChooseOne {
        choices: &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
    }];
    static AT_NOTHING: AbilityDef = activated!(Cost::TAP, CHOICE);
    static AT_A_PLAYER: AbilityDef = activated!(
        Cost::TAP,
        CHOICE,
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    );
    static AT_A_CREATURE: AbilityDef = activated!(
        Cost::TAP,
        CHOICE,
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    );
    static AT_EITHER: AbilityDef = activated!(
        Cost::TAP,
        CHOICE,
        targets = Some(TargetReq::one(TargetSpec::AnyTarget))
    );
    let words = |ability: &'static AbilityDef| {
        let choices = asked::as_it_resolves(ability);
        assert_eq!(choices.len(), 1);
        choices[0].words(Lang::En, &[0], None)
    };
    let here = Some(vec!["Put 1 +1/+1 counter on this permanent".to_owned()]);
    assert_eq!(words(&AT_NOTHING), here);
    assert_eq!(words(&AT_A_PLAYER), here);
    assert_eq!(
        words(&AT_A_CREATURE),
        Some(vec!["Put 1 +1/+1 counter on the target".to_owned()])
    );
    assert_eq!(words(&AT_EITHER), None);
}

/// A side is called by its name in the player's language, and one that has a
/// sentence instead says what it does. None of them is the definition's own
/// English.
#[test]
fn a_side_is_told_in_the_players_language() {
    assert_eq!(
        said("Seize the Spotlight", Lang::De, 0..2),
        ["Ruhm", "Reichtum"]
    );
    assert_eq!(
        said("Wheel of Potential", Lang::En, 0..2),
        [
            "Exile your hand, draw a card for each energy paid",
            "Do nothing"
        ]
    );
    assert_eq!(
        said("Wheel of Potential", Lang::De, 0..2),
        [
            "Deine Hand ins Exil schicken, eine Karte je bezahlter Energie ziehen",
            "Nichts tun"
        ]
    );
    assert_eq!(
        said("Step Between Worlds", Lang::En, 0..2),
        [
            "Shuffle your hand and graveyard into your library, draw 7 cards",
            "Do nothing"
        ]
    );
}

/// An option the engine leaves out renumbers the rest, so the words follow
/// what is offered and not the card's list.
#[test]
fn an_option_left_out_does_not_shift_the_others_words() {
    assert_eq!(
        said("Forsaken Crossroads", Lang::En, 0..2),
        ["Scry 1", "Untap it"]
    );
    assert_eq!(said("Forsaken Crossroads", Lang::En, 0..1), ["Scry 1"]);
    assert_eq!(
        said("Nicol Bolas, the Deceiver", Lang::En, 0..3),
        [
            "Sacrifice a nonland permanent",
            "Discard a card",
            "Lose 3 life"
        ]
    );
}

/// Of two costs the engine offers what can be paid and does not say which it
/// left out. The table mostly does: an empty hand has nothing to discard,
/// and lands alone are no nonland permanent.
#[test]
fn the_one_price_that_can_be_paid_is_the_one_named() {
    let asked = |hand: bool, others: &[&str]| {
        let source = {
            let mut planeswalker = permanent(1, "Nicol Bolas, the Deceiver");
            planeswalker.controller = PlayerId::new(1);
            planeswalker
        };
        let id = source.id;
        let name = "Nicol Bolas, the Deceiver";
        let row = ability(9, id, name, asking(name));
        let mine: Vec<PublicObject> = (10_u32..)
            .zip(others)
            .map(|(slot, name)| {
                let mut object = permanent(slot, name);
                object.types = baylee_cards::by_index(card(name)).expect("a card").faces[0].types;
                object
            })
            .collect();
        let mut table = ViewBuilder::new(2)
            .with_battlefield(1, vec![source])
            .with_battlefield(0, mine)
            .with_stack(vec![row])
            .with_awaiting(Some(0));
        if hand {
            table = table.with_hand(vec![("Grizzly Bears", 2, 30)]);
        }
        let words = option_words(Lang::En, &table.build(), id, &modes(0..2), None);
        words.expect("words")[0].clone()
    };
    assert_eq!(asked(true, &["Forest"]), "Discard a card");
    assert_eq!(asked(true, &[]), "Discard a card");
    assert_eq!(
        asked(false, &["Forest", "Grizzly Bears"]),
        "Sacrifice a nonland permanent"
    );
    // Both look payable, so one of them is not for a reason the table does
    // not show, and the row does not pick.
    assert_eq!(
        asked(true, &["Grizzly Bears"]),
        "Sacrifice a nonland permanent / Discard a card"
    );
}

/// Life is a price too, and what paying nothing costs is said: the
/// Tormentor's controller draws.
#[test]
fn paying_nothing_says_what_happens_then() {
    let name = "Indulgent Tormentor";
    assert_eq!(
        said(name, Lang::En, 0..3),
        [
            "Pay 3 life",
            "Sacrifice a creature",
            "Pay nothing: its controller draws a card"
        ]
    );
    let source = permanent(1, name);
    let id = source.id;
    let mut view = table(vec![source], vec![ability(9, id, name, asking(name))]);
    view.battlefield[0].types = baylee_core::types::TypeSet::CREATURE;
    view.seats[0].life = 2;
    let words = option_words(Lang::En, &view, id, &modes(0..2), None).expect("words");
    assert_eq!(words[0], "Sacrifice a creature");
}

/// The Toymaker's Trap offers the numbers themselves, and its option for 1
/// read "Mode 2".
#[test]
fn a_secret_number_is_called_by_its_number() {
    assert_eq!(
        said("The Toymaker's Trap", Lang::En, [1, 3, 5]),
        ["1", "3", "5"]
    );
}

/// Hunter's Axe gives its trigger to whatever carries it: the source is the
/// bearer, and the words are the Axe's.
#[test]
fn a_granted_abilitys_options_are_the_grantors() {
    let bearer = permanent(1, "Grizzly Bears");
    let id = bearer.id;
    let mut row = ability(9, id, "Hunter's Axe", 0);
    if let Some(StackItem::Ability { ability, .. }) = &mut row.stack_item {
        *ability = None;
    }
    let view = table(vec![bearer], vec![row]);
    assert_eq!(
        option_words(Lang::En, &view, id, &modes(0..2), None),
        Some(vec!["Trample".to_owned(), "Deathtouch".to_owned()])
    );
}

/// The bearer may have a modal trigger of its own, and both ask by number
/// about the bearer. Which one asks is not in the view, so nothing is said
/// unless the note beside the question tells.
#[test]
fn a_bearer_with_modes_of_its_own_is_not_guessed_at() {
    let bearer = permanent(1, "Inspirit, Flagship Vessel");
    let id = bearer.id;
    let mut row = ability(9, id, "Hunter's Axe", 0);
    if let Some(StackItem::Ability { ability, .. }) = &mut row.stack_item {
        *ability = None;
    }
    let view = table(vec![bearer], vec![row]);
    let asked = |note: Option<&DecisionNote>| option_words(Lang::En, &view, id, &modes(0..2), note);
    assert_eq!(asked(None), None);
    let gifts = Some(vec!["Trample".to_owned(), "Deathtouch".to_owned()]);
    let resolving = DecisionNote {
        source: Some(id),
        done: Some(0),
        ..DecisionNote::default()
    };
    assert_eq!(asked(Some(&resolving)), gifts, "the stack names the Axe");
    let announcing = DecisionNote {
        done: None,
        ..resolving
    };
    assert_eq!(asked(Some(&announcing)), None, "nothing resolves yet");
}

/// The note names the ability that asks, and it is believed over the view: a
/// permanent whose ability is not on the stack's top row (the row may be
/// another player's) is still read.
#[test]
fn the_note_names_the_ability_that_asks() {
    let bearer = permanent(1, "Grizzly Bears");
    let id = bearer.id;
    let view = table(vec![bearer], Vec::new());
    let axe = card("Hunter's Axe");
    let note = DecisionNote {
        source: Some(id),
        printed: Some((axe, 0)),
        ability: Some(asking("Hunter's Axe")),
        done: Some(0),
        ..DecisionNote::default()
    };
    let asked = |note: Option<&DecisionNote>| option_words(Lang::En, &view, id, &modes(0..2), note);
    assert_eq!(asked(None), None, "Grizzly Bears asks nothing");
    assert_eq!(
        asked(Some(&note)),
        Some(vec!["Trample".to_owned(), "Deathtouch".to_owned()])
    );
    // A note about something else says nothing about this object.
    let other = DecisionNote {
        source: Some(ObjectId::new(77, 0)),
        ..note
    };
    assert_eq!(asked(Some(&other)), None);
}

/// A spell still on the stack enters as one of its shapes, and a copy of the
/// card asks with the words of what it copied.
#[test]
fn a_permanent_enters_in_words() {
    let mut spell = permanent(1, "Corrupted Shapeshifter");
    spell.stack_item = Some(StackItem::Spell);
    let id = spell.id;
    let view = table(Vec::new(), vec![spell]);
    assert_eq!(
        option_words(Lang::En, &view, id, &modes(0..3), None),
        Some(vec![
            "3/3, flying".to_owned(),
            "2/5, vigilance".to_owned(),
            "0/12, defender".to_owned()
        ])
    );
    let siege = {
        let mut spell = permanent(1, "Frostcliff Siege");
        spell.stack_item = Some(StackItem::Spell);
        spell
    };
    let id = siege.id;
    let view = table(Vec::new(), vec![siege]);
    assert_eq!(
        option_words(Lang::De, &view, id, &modes(0..2), None),
        Some(vec!["Jeskai".to_owned(), "Temur".to_owned()])
    );
}

/// A modal spell's modes are sentences the card prints, and not this file's.
#[test]
fn a_printed_mode_is_left_to_its_sentence() {
    let charm = permanent(1, "Boros Charm");
    let id = charm.id;
    let view = table(vec![charm], Vec::new());
    assert_eq!(option_words(Lang::En, &view, id, &modes(0..3), None), None);
}

/// Shapes no card asks a choice in yet, or that only one card does: what is
/// said is what the instruction does and to how much.
#[test]
fn a_price_and_a_counter_are_said_with_their_number() {
    use baylee_cards_dsl::{
        Amount, ChooseMove, ChooseZone, CopyMod, CounterKind, Effect, Filter, PlayerRel, TargetSpec,
    };
    static PRICES: &[Effect] = &[
        Effect::DiscardForPlayers {
            who: PlayerRel::You,
            count: 2,
        },
        Effect::DiscardRandom {
            who: PlayerRel::You,
            count: Amount::Fixed(1),
        },
        Effect::SacrificeFilter {
            who: PlayerRel::You,
            filter: &Filter::This,
        },
        Effect::ReturnToHand {
            target: TargetSpec::ThisObject,
        },
        Effect::PutFromHandOnTop { count: 2 },
        Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Hand(PlayerRel::You),
            filter: &Filter::Any,
            min: 2,
            max: Amount::Fixed(2),
            reveal_chosen: false,
            movement: ChooseMove::BottomOfLibraryChosenOrder,
            not_chosen_movement: ChooseMove::None,
            then: &[],
            for_unchosen: &[],
        },
        Effect::SacrificeSelf,
    ];
    static THEIRS: &[Effect] = &[Effect::DiscardForPlayers {
        who: PlayerRel::EachOpponent,
        count: 1,
    }];
    static COUNTERS: &[&[CopyMod]] = &[
        &[
            CopyMod::AddCounter(CounterKind::Menace, 1),
            CopyMod::AddCounter(CounterKind::Deathtouch, 1),
        ],
        &[CopyMod::AddCounter(CounterKind::Lifelink, 1)],
    ];
    assert_eq!(
        Options::Effects(PRICES, Onto::Source).words(Lang::En, &[0, 1, 2, 3, 4, 5, 6], None),
        Some(
            [
                "Discard 2 cards",
                "Discard a card at random",
                "Sacrifice it",
                "Return it to its owner's hand",
                "Put 2 cards from your hand on top of your library",
                "Put 2 cards from your hand on the bottom of your library",
                "Sacrifice it",
            ]
            .map(str::to_owned)
            .to_vec()
        )
    );
    assert_eq!(
        Options::Shapes(COUNTERS).words(Lang::En, &[0, 1], None),
        Some(
            [
                "1 menace counter, 1 deathtouch counter",
                "1 lifelink counter"
            ]
            .map(str::to_owned)
            .to_vec()
        )
    );
    // A discard another player makes is not an option of the chooser's.
    let theirs = Options::Effects(THEIRS, Onto::Source);
    assert_eq!(theirs.words(Lang::En, &[0], None), None);
}
