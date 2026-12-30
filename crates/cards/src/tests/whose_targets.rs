//! A target is "yours" or "an opponent's" only where the card says so.
//!
//! A definition that narrows "target creature" to its controller's own creatures
//! plays, passes every check of its shape, and takes the opponent's creature out
//! of the player's reach without a word. Eleven cards had come in like that from
//! card scripts with the same mistake (29.12.2026). So every target in the pool
//! is held against the printed line of the ability it stands in: whose permanent
//! or whose graveyard it asks for has to be in that line, or in what the rules
//! say a word of the line means ([`MEANT`]).
//!
//! The line, and not the card: a card that says "you control" of something else
//! would hide the fault. And of the line what stands behind "target" in the same
//! sentence, since "whenever a creature you control attacks" says nothing about
//! the target after it. Each target needs a word of its own: one that says whose it
//! is does not speak for another in the same line. Cards that are read in part are
//! held to it as well.
//!
//! The other direction, a text that says "you control" and a definition that does
//! not, is `cargo xtask validate`'s (`check_scope_matches_the_text`).

use super::*;
use crate::dsl::parts::{Part, Parts};
use crate::dsl::{AbilityDef, Filter, PlayerRel, SpellMode, TargetReq, TargetSpec};
use crate::lines::{ability_line, mode_line};
use baylee_core::oracle::sentences;

/// Whose a target has to be.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Whose {
    /// The ability's controller's.
    Yours,
    /// An opponent's.
    Theirs,
}

/// Words whose rules, and not the card, say "target … you control" or "… from
/// your graveyard". A card prints the word, and at most a reminder of the rest.
const MEANT: &[(&str, Whose, Place, &str)] = &[
    (
        "earthbend",
        Whose::Yours,
        Place::Play,
        "CR 701.66a: target land you control",
    ),
    (
        "equip",
        Whose::Yours,
        Place::Play,
        "CR 702.6a: to target creature you control",
    ),
    (
        "map token",
        Whose::Yours,
        Place::Play,
        "CR 111.10s: target creature you control explores",
    ),
    (
        "map tokens",
        Whose::Yours,
        Place::Play,
        "CR 111.10s: target creature you control explores",
    ),
    (
        "reconfigure",
        Whose::Yours,
        Place::Play,
        "CR 702.151a: to another target creature you control",
    ),
    (
        "soulshift",
        Whose::Yours,
        Place::Graveyard,
        "CR 702.46a: target Spirit card from your graveyard",
    ),
];

/// The melded permanent's abilities are printed on the backs of the two cards that
/// meld (CR 701.42a), and the ability that melds them holds them all.
const PRINTED_ELSEWHERE: &str = "meld them into";

/// Finds that are known, and what of.
const KNOWN: &[(&str, &str)] = &[
    (
        "Lodestone Bauble",
        "partial, and its reason says that only the controller's own graveyard is offered",
    ),
    (
        "Zoraline, Cosmos Caller",
        "the table of lines gives its attack trigger the sentence of its Bats \
         (docs/observed-faults.md, entry 98)",
    ),
];

/// Keywords that speak of the abilities printed below them: a backup ability
/// gives them away (CR 702.165a), and a haunting card has one that triggers for
/// the creature it haunts (CR 702.55b).
const SPEAKS_OF_THE_LINES_BELOW: &[&str] = &["backup ", "haunt"];

/// Where a target is chosen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Place {
    /// A permanent or a spell: "you control".
    Play,
    /// A card in a graveyard: "from your graveyard".
    Graveyard,
}

impl Whose {
    /// Only follow tests of the target itself. In "power X or less, where
    /// X is the number of lands you control" the filter inside the amount
    /// tests a land, not the target.
    fn asked_of(self, filter: &Filter) -> bool {
        match filter {
            Filter::And(parts) | Filter::Or(parts) => parts.iter().any(|part| self.asked_of(part)),
            Filter::Not(part) => self.asked_of(part),
            Filter::ByGift {
                ordinary,
                promised: other,
            }
            | Filter::ByOptionalCost {
                ordinary,
                paid: other,
            } => self.asked_of(ordinary) || self.asked_of(other),
            Filter::ControlledByYou => self == Self::Yours,
            Filter::ControlledByOpponent => self == Self::Theirs,
            _ => false,
        }
    }

    /// Where `target` asks for something of this player's.
    fn asked_by(self, target: &TargetSpec) -> Option<Place> {
        let graveyard = match (self, target) {
            (Self::Yours, TargetSpec::CardInGraveyard(_, whose)) => {
                matches!(whose, PlayerRel::You)
            }
            (Self::Theirs, TargetSpec::CardInGraveyard(_, whose)) => {
                matches!(whose, PlayerRel::Opponent | PlayerRel::EachOpponent)
            }
            _ => false,
        };
        if graveyard {
            return Some(Place::Graveyard);
        }
        // A target has at most one outer filter. Stop the walk there.
        let mut asked = None;
        target.any_part(&mut |part| {
            let Part::Filter(filter) = part else {
                return false;
            };
            asked = self.asked_of(filter).then_some(Place::Play);
            true
        });
        asked
    }

    /// The targets of an ability that have to be this player's, each once: an
    /// effect names again what the ability has chosen.
    fn asked_in(self, definition: &impl Parts, place: Place) -> usize {
        let mut asked: Vec<TargetSpec> = Vec::new();
        definition.any_part(&mut |part| {
            if let Part::Target(target) = part
                && self.asked_by(target) == Some(place)
                && !asked.iter().any(|known| match place {
                    // "Target creature you control fights another target creature."
                    Place::Play => known == target,
                    // "Exile target creature card with mana value X from your
                    // graveyard. Create a token that's a copy of it."
                    Place::Graveyard => is_the_same(known, target),
                })
            {
                asked.push(*target);
            }
            false
        });
        asked.len()
    }

    /// How many targets `printed`, as [`said`] leaves it, says are this
    /// player's.
    fn said_in(self, printed: &str, place: Place) -> usize {
        let words: &[&str] = match (self, place) {
            (Self::Yours, Place::Play) => &[
                "you control",
                "you don't control",
                "you own or control",
                "you both own and control",
                "you neither own nor control",
            ],
            (Self::Yours, Place::Graveyard) => &["your graveyard"],
            (Self::Theirs, _) => &[
                "opponent",
                "you don't control",
                "defending player",
                "that player",
            ],
        };
        let meant = MEANT
            .iter()
            .filter(|(_, whose, at, _)| (*whose, *at) == (self, place))
            .map(|(word, ..)| says(printed, word))
            .sum::<usize>();
        let says_so = |part: &str| words.iter().any(|said| part.contains(said));
        let parts = about_the_targets(printed, place);
        if parts.is_empty() && says_so(printed) {
            // The definition calls a target what the card does not.
            return usize::MAX;
        }
        parts.into_iter().filter(|part| says_so(part)).count() + meant
    }
}

/// Whether one of the two only leaves out words of the other, as an effect may
/// that acts on "those cards".
fn is_the_same(one: &TargetSpec, other: &TargetSpec) -> bool {
    fn words(spec: &TargetSpec) -> Option<Vec<&Filter>> {
        match spec {
            TargetSpec::Object(filter) | TargetSpec::CardInGraveyard(filter, _) => {
                Some(match filter {
                    Filter::Any => Vec::new(),
                    Filter::And(parts) => parts.iter().collect(),
                    one => vec![*one],
                })
            }
            _ => None,
        }
    }
    let leaves_out = |some: &[&Filter], all: &[&Filter]| some.iter().all(|word| all.contains(word));
    one == other
        || words(one)
            .zip(words(other))
            .is_some_and(|(one, other)| leaves_out(&one, &other) || leaves_out(&other, &one))
}

/// How often `word` stands in `printed`, and not only as the start of another:
/// "equipped creature" says nothing of what "equip" means.
fn says(printed: &str, word: &str) -> usize {
    printed
        .match_indices(word)
        .filter(|(at, _)| {
            let next = printed[at + word.len()..].chars().next();
            !next.is_some_and(char::is_alphabetic)
        })
        .count()
}

/// The parts of a printed text that say what may be targeted: from each "target"
/// up to the effect or the next target, and what an Aura enchants (CR
/// 115.1a, 702.5a). For a card in a graveyard the whole sentence: "return up to one
/// target instant card and up to one target sorcery card from your graveyard" says
/// of both where they are. "Any target" is no word about whose.
fn about_the_targets(printed: &str, place: Place) -> Vec<&str> {
    let mut parts = Vec::new();
    for sentence in printed.split(['.', ':', ';', '\n']) {
        let sentence = sentence.trim_start();
        if sentence.starts_with("enchant ") {
            parts.push(sentence);
            continue;
        }
        let starts: Vec<usize> = sentence
            .match_indices("target ")
            .filter(|(at, _)| !sentence[..*at].ends_with("any "))
            .map(|(at, _)| at)
            .collect();
        for (n, &start) in starts.iter().enumerate() {
            let next = starts.get(n + 1).copied().unwrap_or(sentence.len());
            parts.push(match place {
                Place::Play => {
                    // Whose creatures get the bonus and whose permanents
                    // count towards it are separate questions.
                    let target = &sentence[start..next];
                    let end = [
                        " gets ",
                        " get ",
                        " gains ",
                        " gain ",
                        " for each ",
                        " where ",
                    ]
                    .iter()
                    .filter_map(|word| target.find(word))
                    .min()
                    .unwrap_or(target.len());
                    &target[..end]
                }
                Place::Graveyard => sentence,
            });
        }
    }
    parts
}

/// What a card prints, in lower case and without its reminder texts: they explain
/// a word, and [`MEANT`] names the words that are about whose a target is.
fn said(printed: &str) -> String {
    let mut depth = 0_u8;
    let mut out = String::with_capacity(printed.len());
    for c in printed.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.extend(c.to_lowercase()),
            _ => {}
        }
    }
    out
}

/// Whose targets `definition` asks for more often than `printed` says so.
fn unsaid(definition: &impl Parts, printed: &str) -> Vec<Whose> {
    let printed = said(printed);
    if printed.contains(PRINTED_ELSEWHERE) {
        return Vec::new();
    }
    [Whose::Yours, Whose::Theirs]
        .into_iter()
        .filter(|whose| {
            [Place::Play, Place::Graveyard]
                .into_iter()
                .any(|place| whose.asked_in(definition, place) > whose.said_in(&printed, place))
        })
        .collect()
}

fn asks_whose(definition: &impl Parts) -> bool {
    [Whose::Yours, Whose::Theirs].into_iter().any(|whose| {
        [Place::Play, Place::Graveyard]
            .into_iter()
            .any(|place| whose.asked_in(definition, place) > 0)
    })
}

/// The modes of a modal ability; none for any other.
fn modes(ability: &AbilityDef) -> &'static [SpellMode] {
    match ability {
        AbilityDef::ModalSpell { modes, .. }
        | AbilityDef::Modal { modes, .. }
        | AbilityDef::ModalTriggered { modes, .. }
        | AbilityDef::ModalActivated { modes, .. } => modes,
        _ => &[],
    }
}

/// One face's printed lines and what they were printed for.
struct Printed {
    card: CardIndex,
    face: usize,
    lines: Vec<&'static str>,
}

impl Printed {
    fn of(card: CardIndex, face: usize) -> Self {
        let text = crate::oracle::face(card, face).unwrap_or_default();
        Self {
            card,
            face,
            lines: sentences(text).collect(),
        }
    }

    /// The lines an ability is printed as: its own with the bullets under it. An
    /// ability no line is known for, a spell's or a static one, is printed in
    /// what the others leave over. A keyword that speaks of the abilities below
    /// it is printed in all of those too.
    fn ability(&self, at: usize, abilities: usize) -> String {
        let own = |at: usize| {
            let at = u32::try_from(at).expect("a card has few abilities");
            ability_line(self.card, self.face, at).map(|at| usize::from(at.line))
        };
        let mut lines: Vec<usize> = if let Some(line) = own(at) {
            let bullets = self.lines[line + 1..]
                .iter()
                .take_while(|line| line.starts_with('•'));
            (line..=line + bullets.count()).collect()
        } else {
            let claimed: Vec<usize> = (0..abilities).filter_map(own).collect();
            (0..self.lines.len())
                .filter(|line| !claimed.contains(line))
                .collect()
        };
        let speaks = |line: &&usize| {
            let printed = self.lines[**line].to_lowercase();
            SPEAKS_OF_THE_LINES_BELOW
                .iter()
                .any(|word| printed.starts_with(word))
        };
        if let Some(first) = lines.iter().find(speaks).copied() {
            lines.retain(|line| *line < first);
            lines.extend(first..self.lines.len());
        }
        lines
            .into_iter()
            .map(|line| self.lines[line])
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The line a mode is printed as, with the one above the modes: "Until end of
    /// turn, target creature you control becomes a —" is about each of them.
    fn mode(&self, at: usize) -> Option<String> {
        let line = usize::from(mode_line(self.card, self.face, at)?.line);
        let own = self.lines[line];
        let head = self.lines[..line]
            .iter()
            .rfind(|line| line.chars().next() != own.chars().next());
        let head = head.copied().unwrap_or_default();
        // "Return those cards from your graveyard to your hand." and the modes name
        // the cards: one sentence. A head with a target of its own is another.
        Some(if said(head).contains("target ") {
            format!("{head}\n{own}")
        } else {
            format!("{} {own}", head.replace('.', ","))
        })
    }
}

/// A word that means "target … you control" says it of its own target only.
#[test]
fn a_word_says_whose_of_one_target() {
    let earthbend = AbilityDef::Spell {
        effects: &[],
        targets: Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_LAND))),
        second_targets: Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
        third_targets: None,
        condition: None,
    };
    for (printed, wrong) in [
        ("Earthbend 2. Untap target creature.", true),
        ("Earthbend 2. Untap target creature you control.", false),
        ("Untap target land you control and target creature.", true),
        (
            "Untap target land you control and target creature you control.",
            false,
        ),
    ] {
        assert_eq!(!unsaid(&earthbend, printed).is_empty(), wrong, "{printed}");
    }
    let two_creatures = AbilityDef::Spell {
        effects: &[],
        targets: Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
        second_targets: Some(TargetReq::one(TargetSpec::Object(&Filter::And(&[
            Filter::CREATURE,
            Filter::ControlledByYou,
            Filter::Another,
        ])))),
        third_targets: None,
        condition: None,
    };
    let fight = "Target creature you control fights another target creature.";
    assert_eq!(unsaid(&two_creatures, fight), [Whose::Yours]);
    let from = |whose| AbilityDef::Spell {
        effects: &[],
        targets: Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::Any,
            whose,
        ))),
        second_targets: None,
        third_targets: None,
        condition: None,
    };
    let mine = from(PlayerRel::You);
    let said = "Return from your graveyard to your hand any number of target cards.";
    assert_eq!(unsaid(&mine, said), []);
    let unsaid_of_it =
        "Exile target card from a graveyard. Shuffle your graveyard into your library.";
    assert_eq!(unsaid(&mine, unsaid_of_it), [Whose::Yours]);
}

/// "Target creature", and the target its controller's or an opponent's.
#[test]
fn a_target_the_card_calls_nobodys_is_found() {
    const LIMIT: Filter = Filter::PowerAtMostAmount(&crate::dsl::Amount::CountOf {
        filter: &Filter::YOUR_LAND,
        zone: crate::dsl::ZoneSel::Battlefield,
    });
    let aimed = |filter| AbilityDef::Spell {
        effects: &[],
        targets: Some(TargetReq::one(TargetSpec::Object(filter))),
        second_targets: None,
        third_targets: None,
        condition: None,
    };
    let yours = aimed(&Filter::YOUR_CREATURE);
    let theirs = aimed(&Filter::OPPONENT_CREATURE);
    let anybodys = aimed(&Filter::CREATURE);
    let printed =
        "Destroy target creature with power X or less, where X is the number of lands you control.";
    assert_eq!(
        unsaid(&aimed(&Filter::And(&[Filter::CREATURE, LIMIT])), printed),
        []
    );
    assert_eq!(
        unsaid(
            &aimed(&Filter::And(&[LIMIT, Filter::YOUR_CREATURE])),
            printed
        ),
        [Whose::Yours]
    );
    for printed in [
        "Target creature gets +2/+0 until end of turn.",
        "Target creature gets +1/+1 until end of turn for each Forest you control.",
        "Whenever a creature you control attacks, untap target creature.",
        "Destroy target creature. (It leaves a creature you control alone.)",
        "Target creature gains flying. Creatures you control get +1/+1.",
        "Whenever equipped creature attacks, untap target creature.",
        "Return a card from your graveyard to your hand. Untap target creature.",
        "Untap target creature. Return target card from your graveyard to your hand.",
    ] {
        assert_eq!(unsaid(&yours, printed), [Whose::Yours], "{printed}");
        assert_eq!(unsaid(&theirs, printed), [Whose::Theirs], "{printed}");
        assert_eq!(unsaid(&anybodys, printed), [], "{printed}");
    }
    for printed in [
        "Target creature you control gets +2/+0 until end of turn.",
        "Target creature you control gets +1/+1 until end of turn for each Forest you control.",
        "Untap up to two target creatures you control.",
        "Enchant creature you control\nEnchanted creature has \"{T}: Tap target land.\"",
        "Equip {2}",
        "Create a Map token.",
        // The definition's word for it is "target", the card's is not.
        "Each creature you control becomes a Goblin.",
    ] {
        assert_eq!(unsaid(&yours, printed), [], "{printed}");
        assert_eq!(unsaid(&theirs, printed), [Whose::Theirs], "{printed}");
    }
    for printed in [
        "Destroy target creature an opponent controls.",
        "Target creature you control fights target creature you don't control.",
        "For each opponent, tap up to one target creature that player controls.",
    ] {
        assert_eq!(unsaid(&theirs, printed), [], "{printed}");
    }
}

#[test]
fn no_target_is_somebodys_where_the_card_does_not_say_whose() {
    let (mut somebodys, mut wrong) = (0_usize, Vec::new());
    let mut known: Vec<&str> = Vec::new();
    for def in all() {
        for face in 0..def.faces.len() {
            let printed = Printed::of(def.index, face);
            let abilities = def.abilities_for_face(face);
            for (at, ability) in abilities.iter().enumerate() {
                let whole = printed.ability(at, abilities.len());
                let mut judge = |asked: bool, found: Vec<Whose>, line: &str| {
                    somebodys += usize::from(asked);
                    let name = def.name();
                    if !found.is_empty() && KNOWN.iter().any(|(card, _)| *card == name) {
                        known.push(name);
                        return;
                    }
                    for whose in found {
                        let read = def.coverage;
                        wrong.push(format!("{name} ({read:?}): {whose:?}, printed {line:?}"));
                    }
                };
                let modes = modes(ability);
                for (at, mode) in modes.iter().enumerate() {
                    let line = printed.mode(at).unwrap_or_else(|| whole.clone());
                    judge(asks_whose(mode), unsaid(mode, &line), &line);
                }
                if modes.is_empty() {
                    judge(asks_whose(ability), unsaid(ability, &whole), &whole);
                }
            }
        }
    }
    for (card, what) in KNOWN {
        assert!(
            known.contains(card),
            "{card} is right now; not any more: {what}"
        );
    }
    wrong.sort();
    assert!(
        wrong.is_empty(),
        "{} target(s) are somebody's of whom the printed line says nothing. If the card is \
         right and the word means it by its own rules, name the word and the rule in `MEANT`; \
         otherwise the definition is wrong, or the script it was read from \
         (`scriptgen::as_printed`).\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    // A walk that meets no target finds no fault either: 3699 abilities and modes
    // had such a target on 29.12.2026.
    assert!(
        somebodys >= 3_500,
        "only {somebodys} abilities have such a target"
    );
}
