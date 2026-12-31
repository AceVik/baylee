//! A later wake of a turn tells the board as what changed since the last
//! whole board the conversation was told
//! (`docs/protocol/llm-protocol.md` §"Delta wakes").
//!
//! The difference is always from one whole board, never from another
//! difference, so the model reads two boards at most and never a chain of
//! them; it is told whole again when too much changed, when the other side
//! has something on the stack, at a new turn, in a new conversation, and
//! when the model asked for it. A section of the board ("Your
//! battlefield", "Stack", a seat's line) is told as its changed lines and
//! the objects no longer in it when every line it lost names an object;
//! otherwise, and whenever its heading changed, it is told whole. The question's own lines name every object an answer may use,
//! so no id has to be recovered from an older board.

use super::{Table, tag};
use baylee_core::ids::ObjectId;
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// Past this share of the board's lines changed (four in ten), the board
/// is told whole: a short difference is cheaper than the board, and a long
/// one is the board told twice over.
const WHOLE_PAST: (usize, usize) = (4, 10);

/// A whole board the conversation was told.
#[derive(Clone, Debug)]
pub(super) struct Told {
    /// The question it was told with.
    question: u64,
    /// The turn it was told in.
    pub(super) turn: u32,
    /// Its lines, without the empty ones.
    lines: Vec<String>,
    /// The objects it named on the battlefield, on the stack and in the
    /// seat's hand, named as it named them.
    names: Vec<(ObjectId, String)>,
}

impl Told {
    /// `state`, the board as told with `question` in `table`.
    pub(super) fn new(question: u64, table: &Table<'_>, state: &str) -> Self {
        let view = table.view;
        let names = view
            .battlefield
            .iter()
            .chain(&view.stack)
            .map(|object| object.id)
            .chain(view.hand.iter().map(|card| card.id))
            .map(|id| (id, table.named(id)))
            .collect();
        Self {
            question,
            turn: view.turn,
            lines: lines(state),
            names,
        }
    }
}

/// The non-empty lines of `state`.
fn lines(state: &str) -> Vec<String> {
    state
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(str::to_owned)
        .collect()
}

/// One part of the board: a line of its own ("You (P1): 17 life …"), or a
/// heading and the indented lines under it ("Your battlefield:").
struct Section<'a> {
    /// What names it across two boards: its heading up to the colon,
    /// without a trailing count ("Your graveyard").
    key: &'a str,
    heading: &'a str,
    lines: Vec<&'a str>,
}

/// The sections of `lines`, or `None` when two share a key and could not
/// be told apart.
fn sections(lines: &[String]) -> Option<Vec<Section<'_>>> {
    let mut out: Vec<Section<'_>> = Vec::new();
    for line in lines {
        if line.starts_with(' ') {
            out.last_mut()?.lines.push(line);
            continue;
        }
        let head = line.split_once(':').map_or(line.as_str(), |(head, _)| head);
        let key = match head.rfind(" (") {
            Some(at) if head.ends_with(')') => &head[..at],
            _ => head,
        };
        if out.iter().any(|section| section.key == key) {
            return None;
        }
        out.push(Section {
            key,
            heading: line,
            lines: Vec::new(),
        });
    }
    Some(out)
}

/// The ids a line names: "#45", each whole.
fn tags(line: &str) -> BTreeSet<&str> {
    in_order(line).collect()
}

/// The ids a line names, each whole, in the order it names them.
fn in_order(line: &str) -> impl Iterator<Item = &str> {
    let bytes = line.as_bytes();
    let mut at = 0;
    std::iter::from_fn(move || {
        while let Some(found) = line[at..].find('#') {
            let start = at + found;
            let mut end = start + 1;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            at = end;
            if end > start + 1 {
                return Some(&line[start..end]);
            }
        }
        None
    })
}

/// The objects a line of the board is about, which leave with it: a line of
/// one object ("#45 Serra Angel · …", a card, a spell, an ability) is its
/// first id, whatever else it names (an Aura's host, a spell's targets, a
/// blocker's attacker); a list ("lands: Forest #21, Forest #22") is every id
/// it names.
fn own(line: &str) -> Vec<&str> {
    if line.trim_start().starts_with('#') {
        in_order(line).take(1).collect()
    } else {
        in_order(line).collect()
    }
}

/// `state` told as what changed since `told`, or `None` when it is to be
/// told whole: too much changed, or the board could not be split into
/// sections that match.
pub(super) fn difference(told: &Told, state: &str) -> Option<String> {
    let now = lines(state);
    let before: BTreeSet<&str> = told.lines.iter().map(String::as_str).collect();
    let after: BTreeSet<&str> = now.iter().map(String::as_str).collect();
    let changed = after
        .difference(&before)
        .count()
        .max(before.difference(&after).count());
    if changed * WHOLE_PAST.1 > after.len() * WHOLE_PAST.0 {
        return None;
    }
    let old = sections(&told.lines)?;
    let new = sections(&now)?;
    let mut out = String::new();
    for section in &new {
        let Some(was) = old.iter().find(|was| was.key == section.key) else {
            whole(section, &mut out);
            continue;
        };
        if was.heading != section.heading {
            whole(section, &mut out);
            continue;
        }
        let appeared: Vec<&str> = section
            .lines
            .iter()
            .filter(|line| !was.lines.contains(line))
            .copied()
            .collect();
        let vanished: Vec<&str> = was
            .lines
            .iter()
            .filter(|line| !section.lines.contains(line))
            .copied()
            .collect();
        if appeared.is_empty() && vanished.is_empty() {
            continue;
        }
        // A lost line that names nothing cannot be said as an object
        // that left: the section is told whole.
        if vanished.iter().any(|line| tags(line).is_empty()) {
            whole(section, &mut out);
            continue;
        }
        // Every object the section still names stays, not only those in a
        // changed line: an Equipment moved off Captain Storm loses the line
        // that named him as its host, and he is still on his own line.
        let still: BTreeSet<&str> = section.lines.iter().flat_map(|line| tags(line)).collect();
        // A lost line took only its own objects with it ([`own`]): a stack
        // line names its targets as well (Short Circuit resolved, Bishop's
        // Soldier did not go), an Aura's line its host, which may stand in
        // another player's section (Pacifism destroyed, the Guardian it was
        // on told as gone under P2's battlefield: Carbon self-play b1-4).
        let left: Vec<String> = vanished
            .iter()
            .flat_map(|line| own(line))
            .filter(|t| !still.contains(t))
            .collect::<BTreeSet<&str>>()
            .into_iter()
            .map(|t| {
                told.names
                    .iter()
                    .find(|(id, _)| tag(*id) == t)
                    .map_or_else(|| t.to_string(), |(_, name)| name.clone())
            })
            .collect();
        let heading = section.heading.trim_end_matches(':');
        let _ = writeln!(out, "{heading}, changed lines (the rest as before):");
        for line in appeared {
            let _ = writeln!(out, "{line}");
        }
        if !left.is_empty() {
            let _ = writeln!(out, "  no longer here: {}", left.join(", "));
        }
    }
    for was in &old {
        if was.heading.contains(':') && !new.iter().any(|section| section.key == was.key) {
            let _ = writeln!(out, "{}: none now.", was.key);
        }
    }
    let head = if out.is_empty() {
        format!("Board as at q{}, unchanged.\n", told.question)
    } else {
        format!("Board as at q{}, except:\n", told.question)
    };
    Some(head + &out)
}

/// A section told whole.
fn whole(section: &Section<'_>, out: &mut String) {
    let _ = writeln!(out, "{}", section.heading);
    for line in &section.lines {
        let _ = writeln!(out, "{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A board of twelve lines, `changed` of its creatures' lines changed.
    fn board(changed: usize) -> String {
        let mut out =
            String::from("You (P1): 20 life\nP2 (opponent): 20 life\nYour battlefield:\n");
        for n in 0..9 {
            let state = if n < changed { "tapped" } else { "untapped" };
            let _ = writeln!(out, "  #{} Llanowar Elves · {state}", 30 + n);
        }
        out
    }

    #[test]
    fn five_of_twelve_lines_changed_is_told_whole_and_four_is_not() {
        let told = Told {
            question: 12,
            turn: 7,
            lines: lines(&board(0)),
            names: Vec::new(),
        };
        assert_eq!(told.lines.len(), 12);
        let four = difference(&told, &board(4)).expect("four lines in twelve is a difference");
        assert!(
            four.starts_with("Board as at q12, except:\nYour battlefield, changed lines"),
            "{four}"
        );
        assert_eq!(four.lines().count(), 2 + 4, "{four}");
        assert_eq!(difference(&told, &board(5)), None);
    }

    /// An Equipment moved off a creature loses the line that named the
    /// creature as its host; the creature, still on its own line, is not
    /// told as gone (Argon v Astra: Mask of Memory off Captain Storm).
    #[test]
    fn a_host_still_on_its_own_line_is_not_told_as_gone() {
        let at = |host: u32| {
            let mut out = board(0);
            out.push_str("  #50 Captain Storm · tapped\n  #51 Gildweaver\n");
            let _ = writeln!(out, "  #60 Mask of Memory · attached to #{host}");
            out
        };
        let told = Told {
            question: 12,
            turn: 7,
            lines: lines(&at(50)),
            names: Vec::new(),
        };
        let moved = difference(&told, &at(51)).expect("one line changed");
        assert!(moved.contains("attached to #51"), "{moved}");
        assert!(!moved.contains("no longer here"), "{moved}");
        // A creature that did go is still told as gone.
        let gone = at(51).replace("  #50 Captain Storm · tapped\n", "");
        let gone = difference(&told, &gone).expect("two lines changed");
        assert!(gone.contains("no longer here: #50"), "{gone}");
    }

    /// A spell that left the stack named its target; the target, still on
    /// the battlefield, is not told as gone (Short Circuit resolved on
    /// Bishop's Soldier, and a model reported the Soldier as dead).
    #[test]
    fn a_target_still_on_the_battlefield_is_not_told_as_gone() {
        let at = |stack: bool| {
            let mut out = board(0);
            out.push_str(
                "  #6 Bishop's Soldier · 2/2\nStack (top first; the top resolves next):\n",
            );
            if stack {
                out.push_str("  #104 Short Circuit · targets Bishop's Soldier #6\n");
            } else {
                out.push_str("  #135 ability of Blinkmoth Nexus\n");
            }
            out
        };
        let told = Told {
            question: 12,
            turn: 7,
            lines: lines(&at(true)),
            names: Vec::new(),
        };
        let after = difference(&told, &at(false)).expect("two lines changed");
        assert!(after.contains("no longer here: #104\n"), "{after}");
    }

    /// Pacifism, P2's Aura on P1's Serra's Guardian, destroyed: only the
    /// Aura left P2's battlefield. The Guardian its line named as its host is
    /// on P1's, a section the old reading never looked in, and was told as
    /// gone (Carbon self-play b1-4, b1-5: an Aura is in its controller's
    /// section, CR 303.4e, whoever controls what it enchants).
    #[test]
    fn an_aura_that_left_takes_no_host_from_another_section_with_it() {
        let at = |aura: bool| {
            let mut out = String::from(
                "You (P1): 20 life\nP2 (opponent): 20 life\nYour battlefield:\n  lands: \
                 Plains #1, Plains #2\n  #56 Serra's Guardian · Creature — Angel · 5/5 · \
                 flying\nP2's battlefield:\n  lands: Swamp #90, Swamp #91\n  #87 Grizzly \
                 Bears · Creature — Bear · 2/2\n",
            );
            if aura {
                out.push_str(
                    "  #86 Pacifism · Enchantment — Aura · attached to Serra's Guardian #56\n",
                );
            }
            out
        };
        let told = Told {
            question: 12,
            turn: 7,
            lines: lines(&at(true)),
            names: vec![
                (ObjectId::new(56, 0), "Serra's Guardian #56".into()),
                (ObjectId::new(86, 0), "Pacifism #86".into()),
            ],
        };
        let after = difference(&told, &at(false)).expect("one line changed");
        assert!(after.contains("no longer here: Pacifism #86\n"), "{after}");
        assert!(!after.contains("Serra's Guardian"), "{after}");
        // A land gone from the lands line is still told: a list line holds
        // every object it names.
        let swamp = at(false).replace("Swamp #90, Swamp #91", "Swamp #90");
        let after = difference(&told, &swamp).expect("two lines changed");
        assert!(after.contains("#91"), "{after}");
    }

    #[test]
    fn an_id_is_read_whole() {
        let named: Vec<&str> = tags("lands: Forest #21 (tapped), #210, {2}#3x, # 4")
            .into_iter()
            .collect();
        assert_eq!(named, ["#21", "#210", "#3"]);
    }
}
