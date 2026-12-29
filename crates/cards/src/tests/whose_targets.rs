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
//! the target after it.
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
const MEANT: &[(&str, &str)] = &[
    ("earthbend", "CR 701.66a: target land you control"),
    ("equip", "CR 702.6a: to target creature you control"),
    (
        "map token",
        "CR 111.10s: target creature you control explores",
    ),
    (
        "map tokens",
        "CR 111.10s: target creature you control explores",
    ),
    // Its own abilities are printed on the backs of the two cards.
    ("meld them into", "CR 701.42a: the melded permanent"),
    (
        "reconfigure",
        "CR 702.151a: to another target creature you control",
    ),
    (
        "soulshift",
        "CR 702.46a: target Spirit card from your graveyard",
    ),
];

/// Keywords that speak of the abilities printed below them: a backup ability
/// gives them away (CR 702.165a), and a haunting card has one that triggers for
/// the creature it haunts (CR 702.55b).
const SPEAKS_OF_THE_LINES_BELOW: &[&str] = &["backup ", "haunt"];

impl Whose {
    /// Whether what may be targeted has to be this player's.
    fn asked_by(self, target: &TargetSpec) -> bool {
        let graveyard = match (self, target) {
            (Self::Yours, TargetSpec::CardInGraveyard(_, whose)) => {
                matches!(whose, PlayerRel::You)
            }
            (Self::Theirs, TargetSpec::CardInGraveyard(_, whose)) => {
                matches!(whose, PlayerRel::Opponent | PlayerRel::EachOpponent)
            }
            _ => false,
        };
        graveyard
            || target.any_part(&mut |part| match self {
                Self::Yours => matches!(part, Part::Filter(Filter::ControlledByYou)),
                Self::Theirs => matches!(part, Part::Filter(Filter::ControlledByOpponent)),
            })
    }

    /// Whether an ability has such a target.
    fn asked_in(self, definition: &impl Parts) -> bool {
        definition
            .any_part(&mut |part| matches!(part, Part::Target(target) if self.asked_by(target)))
    }

    /// Whether `printed`, as [`said`] leaves it, says that the target is.
    fn said_in(self, printed: &str) -> bool {
        let words: &[&str] = match self {
            Self::Yours => &[
                "you control",
                "you don't control",
                "you own or control",
                "you both own and control",
                "you neither own nor control",
            ],
            Self::Theirs => &[
                "opponent",
                "you don't control",
                "defending player",
                "that player",
            ],
        };
        about_the_target(printed)
            .iter()
            .any(|part| words.iter().any(|said| part.contains(said)))
            || self == Self::Yours
                // "Return from your graveyard to your hand any number of target …".
                && (printed.contains("your graveyard")
                    || MEANT.iter().any(|(word, _)| says(printed, word)))
    }
}

/// Whether `word` stands in `printed`, and not only as the start of another:
/// "equipped creature" says nothing of what "equip" means.
fn says(printed: &str, word: &str) -> bool {
    printed.match_indices(word).any(|(at, _)| {
        let next = printed[at + word.len()..].chars().next();
        !next.is_some_and(char::is_alphabetic)
    })
}

/// The parts of a printed text that say what may be targeted: of each sentence
/// what stands behind its first "target", and what an Aura enchants (CR 115.1a,
/// 702.5a). All of it where there is no such part: the definition then calls a
/// target what the card does not. "Any target" is no word about whose.
fn about_the_target(printed: &str) -> Vec<&str> {
    let parts: Vec<&str> = printed
        .split(['.', ':', ';', '\n'])
        .filter_map(|sentence| {
            let sentence = sentence.trim_start();
            if sentence.starts_with("enchant ") {
                return Some(sentence);
            }
            sentence
                .match_indices("target ")
                .find(|(at, _)| !sentence[..*at].ends_with("any "))
                .map(|(at, _)| &sentence[at..])
        })
        .collect();
    if parts.is_empty() {
        vec![printed]
    } else {
        parts
    }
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

/// Whose targets `definition` asks for although `printed` does not say so.
fn unsaid(definition: &impl Parts, printed: &str) -> Vec<Whose> {
    let printed = said(printed);
    [Whose::Yours, Whose::Theirs]
        .into_iter()
        .filter(|whose| whose.asked_in(definition) && !whose.said_in(&printed))
        .collect()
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
        Some(format!("{}\n{own}", head.unwrap_or(&"")))
    }
}

/// "Target creature", and the target its controller's or an opponent's.
#[test]
fn a_target_the_card_calls_nobodys_is_found() {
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
    for printed in [
        "Target creature gets +2/+0 until end of turn.",
        "Whenever a creature you control attacks, untap target creature.",
        "Destroy target creature. (It leaves a creature you control alone.)",
        "Target creature gains flying. Creatures you control get +1/+1.",
        "Whenever equipped creature attacks, untap target creature.",
    ] {
        assert_eq!(unsaid(&yours, printed), [Whose::Yours], "{printed}");
        assert_eq!(unsaid(&theirs, printed), [Whose::Theirs], "{printed}");
        assert_eq!(unsaid(&anybodys, printed), [], "{printed}");
    }
    for printed in [
        "Target creature you control gets +2/+0 until end of turn.",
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
    for def in all().filter(|def| def.is_fully_read()) {
        for face in 0..def.faces.len() {
            let printed = Printed::of(def.index, face);
            let abilities = def.abilities_for_face(face);
            for (at, ability) in abilities.iter().enumerate() {
                let whole = printed.ability(at, abilities.len());
                let mut judge = |asked: [bool; 2], found: Vec<Whose>, line: &str| {
                    somebodys += usize::from(asked.contains(&true));
                    for whose in found {
                        wrong.push(format!("{}: {whose:?}, printed {line:?}", def.name()));
                    }
                };
                let asked = |mode: &SpellMode| {
                    [Whose::Yours, Whose::Theirs].map(|whose| whose.asked_in(mode))
                };
                let modes = modes(ability);
                for (at, mode) in modes.iter().enumerate() {
                    let line = printed.mode(at).unwrap_or_else(|| whole.clone());
                    judge(asked(mode), unsaid(mode, &line), &line);
                }
                if modes.is_empty() {
                    let asked = [Whose::Yours, Whose::Theirs].map(|whose| whose.asked_in(ability));
                    judge(asked, unsaid(ability, &whole), &whole);
                }
            }
        }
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
