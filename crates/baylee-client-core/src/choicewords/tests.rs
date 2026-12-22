use super::asked::{self, Options};
use super::option_words;
use crate::i18n::Lang;
use crate::test_support::{ViewBuilder, printed};
use baylee_cards_dsl::{AbilityDef, CardDef};
use baylee_core::ids::{AbilityRef, CardIndex, ObjectId};
use baylee_core::mana::ManaCost;
use baylee_engine::choice::{CastModeDesc, CastModeKind};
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
        Options::Effects(options) => {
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
        Options::Kept(options) => vec![first(options.len()), vec![options.len() - 1]],
        Options::Shapes(shapes) => vec![first(shapes.len())],
        Options::Labels(labels) => vec![first(labels.len())],
        // Any one of two costs may be out of reach.
        Options::Costs(costs, _) => vec![first(costs.len() + 1), first(costs.len())],
        Options::Numbers { min, max } => vec![(usize::from(min)..=usize::from(max)).collect()],
    }
}

/// The brief's own claim: no option of the pool is a bare number. Walked over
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
                found(|c| matches!(c, Options::Effects(_) | Options::Kept(_))),
            ),
            (
                "ChooseShape",
                said("ChooseShape("),
                found(|c| matches!(c, Options::Shapes(_))),
            ),
            (
                "labels",
                said("ChooseMode("),
                found(|c| matches!(c, Options::Labels(_))),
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
        made += resolving.len();
        entered += entering.len();
        for choice in resolving.into_iter().chain(entering) {
            for offered in offers(choice) {
                for lang in Lang::SUPPORTED {
                    let Some(words) = choice.words(lang, &offered) else {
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
                    let own = choice.words(Lang::En, &offered);
                    choices.iter().any(|other| {
                        let said = other.words(Lang::En, &offered);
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
    option_words(lang, &view, id, &modes(of), false)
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
}

/// Where the card's own words are on record English shows those, and another
/// language its own words for the effect rather than an English fragment.
#[test]
fn the_cards_own_words_come_first_in_english() {
    assert_eq!(
        said("Urborg", Lang::En, 0..2),
        ["first strike", "swampwalk"]
    );
    assert_eq!(
        said("Urborg", Lang::De, 0..2),
        ["Verliert Erstschlag", "Verliert Sumpftarnung"]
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
    // Nothing on the wire says which of the two costs is out of reach.
    assert_eq!(
        said("Nicol Bolas, the Deceiver", Lang::En, 0..2),
        [
            "Sacrifice a nonland permanent / Discard a card",
            "Lose 3 life"
        ]
    );
    assert_eq!(
        said("Nicol Bolas, the Deceiver", Lang::En, 0..3),
        [
            "Sacrifice a nonland permanent",
            "Discard a card",
            "Lose 3 life"
        ]
    );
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
        option_words(Lang::En, &view, id, &modes(0..2), false),
        Some(vec!["Trample".to_owned(), "Deathtouch".to_owned()])
    );
}

/// The bearer may have a modal trigger of its own, and both ask by number
/// about the bearer. Which one asks is not in the view, so nothing is said
/// unless the asker knows.
#[test]
fn a_bearer_with_modes_of_its_own_is_not_guessed_at() {
    let bearer = permanent(1, "Inspirit, Flagship Vessel");
    let id = bearer.id;
    let mut row = ability(9, id, "Hunter's Axe", 0);
    if let Some(StackItem::Ability { ability, .. }) = &mut row.stack_item {
        *ability = None;
    }
    let view = table(vec![bearer], vec![row]);
    let asked = |resolving| option_words(Lang::En, &view, id, &modes(0..2), resolving);
    assert_eq!(asked(false), None);
    assert_eq!(
        asked(true),
        Some(vec!["Trample".to_owned(), "Deathtouch".to_owned()])
    );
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
        option_words(Lang::En, &view, id, &modes(0..3), false),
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
        option_words(Lang::De, &view, id, &modes(0..2), false),
        Some(vec!["Jeskai".to_owned(), "Temur".to_owned()])
    );
}

/// A modal spell's modes are sentences the card prints, and not this file's.
#[test]
fn a_printed_mode_is_left_to_its_sentence() {
    let charm = permanent(1, "Boros Charm");
    let id = charm.id;
    let view = table(vec![charm], Vec::new());
    assert_eq!(option_words(Lang::En, &view, id, &modes(0..3), false), None);
}

/// Shapes no card asks a choice in yet, or that only one card does: what is
/// said is what the instruction does and to how much.
#[test]
fn a_price_and_a_counter_are_said_with_their_number() {
    use baylee_cards_dsl::{Amount, CopyMod, CounterKind, Effect, Filter, PlayerRel, TargetSpec};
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
        Options::Effects(PRICES).words(Lang::En, &[0, 1, 2, 3, 4]),
        Some(
            [
                "Discard 2 cards",
                "Discard a card at random",
                "Sacrifice it",
                "Return it to its owner's hand",
                "Put 2 cards from your hand on top of your library",
            ]
            .map(str::to_owned)
            .to_vec()
        )
    );
    assert_eq!(
        Options::Shapes(COUNTERS).words(Lang::En, &[0, 1]),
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
    assert_eq!(Options::Effects(THEIRS).words(Lang::En, &[0]), None);
}
