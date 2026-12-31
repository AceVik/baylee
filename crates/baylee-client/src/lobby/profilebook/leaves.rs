//! The leaves of the book: which groups stand on which of them.
//!
//! Most chapters are poured onto their leaves as they are written. A chapter
//! with a list is read differently: the list goes on from leaf to leaf, and
//! beside each of its leaves stands what is pointed at there. Where only one
//! page lies open that stands on leaves of its own behind the list.

use super::facts::{Facts, Whose};
use super::pen::{Group, HEAD, Pen};
use super::{Kind, Mount, games, ladder, medals, overview, shelf};
use baylee_client_core::lobby::profilebook::{self as core, Block, Chapter, Flow, Leaf};

/// One leaf of one chapter.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Place {
    pub chapter: Chapter,
    pub leaf: usize,
    /// How many leaves its chapter has.
    pub leaves: usize,
    pub lines: Leaf,
    /// The headings on it, for the foot of the page before.
    pub heads: Vec<String>,
    /// Which entry of its chapter's list is pointed at on it.
    pub on: Option<usize>,
    /// Whether it only tells of that entry, behind the list.
    pub about: bool,
}

/// What a leaf keeps free under a list that goes on, for the line that says
/// how far it is.
pub(super) const TURNS: f32 = 34.0;

/// The bookmarks of this book, in their order. A guest has decks and games
/// without an account. A visitor sees what Central shows, and of a profile
/// that is shown to nobody the first page alone, which says so.
pub(super) fn marks(facts: &Facts) -> Vec<Chapter> {
    match facts.whose {
        Whose::Own => Chapter::tabs(true).to_vec(),
        Whose::Nobody => vec![Chapter::Overview, Chapter::Decks, Chapter::Games],
        Whose::Other if facts.person.closed => vec![Chapter::Overview],
        Whose::Other => Chapter::tabs(false).to_vec(),
    }
}

/// The chapters that are written in it.
fn chapters(facts: &Facts) -> impl Iterator<Item = Chapter> {
    marks(facts).into_iter().filter(|chapter| chapter.written())
}

/// Whether the chapter is a list with what is pointed at beside it.
pub(super) const fn listed(chapter: Chapter, whose: Whose) -> bool {
    matches!(chapter, Chapter::Decks)
        || matches!(chapter, Chapter::Games) && !matches!(whose, Whose::Other)
}

/// The groups of one chapter, and how many of them are its list.
pub(super) fn chapter<'a>(
    which: Chapter,
    facts: &'a Facts,
    on: Option<usize>,
    pen: &Pen,
) -> (Vec<Group<'a>>, usize) {
    let all = |groups: Vec<Group<'a>>| (groups, 0);
    match which {
        Chapter::Ranked if facts.whose == Whose::Other => all(super::visitor::rankings(facts, pen)),
        Chapter::Ranked => all(ladder::groups(facts, pen)),
        Chapter::Decks => shelf::groups(facts, on, pen),
        Chapter::Awards => all(medals::groups(facts, pen)),
        Chapter::Games if facts.whose == Whose::Other => all(super::visitor::games(facts, pen)),
        Chapter::Games => games::groups(facts, on, pen),
        Chapter::Overview | Chapter::Look => all(overview::groups(facts, pen)),
    }
}

fn blocks(groups: &[Group]) -> Vec<Block> {
    groups
        .iter()
        .map(|group| Block {
            side: group.side,
            head: if group.head.is_some() { HEAD } else { 0.0 },
            rows: group.rows.iter().map(|row| row.h).collect(),
            gap: group.gap,
        })
        .collect()
}

/// The entries of a chapter's list that stand on a leaf.
fn entries<'a>(groups: &'a [Group], lines: &'a Leaf) -> impl Iterator<Item = usize> + 'a {
    lines
        .iter()
        .filter_map(|line| groups[line.block].rows[line.row?].item)
}

/// Every leaf of the book, chapter after chapter. `pointed` says which entry
/// of a chapter's list is pointed at.
pub(super) fn places(
    facts: &Facts,
    pointed: &dyn Fn(Chapter) -> Option<usize>,
    pen: &Pen,
    mount: &Mount,
) -> Vec<Place> {
    let mut all = Vec::new();
    for which in chapters(facts) {
        let on = pointed(which);
        let mut leaves = if listed(which, facts.whose) {
            list(which, facts, on, pen, mount)
        } else {
            let (groups, _) = chapter(which, facts, on, pen);
            let run = facts.whose == Whose::Other && which == Chapter::Games;
            let how = match mount.flow() {
                // Nothing stands beside a visitor's games: they run on.
                Flow::Spread(high) if run => Flow::Pages(2, high),
                how => how,
            };
            let mut leaves = if facts.whose == Whose::Other
                && which == Chapter::Ranked
                && !facts.person.public.seasons.is_empty()
            {
                blocks(&groups)
                    .chunks(2)
                    .enumerate()
                    .flat_map(|(i, pair)| {
                        let mut leaves = core::flow(pair, how);
                        for line in leaves.iter_mut().flatten() {
                            line.block += i * 2;
                        }
                        leaves
                    })
                    .collect()
            } else {
                core::flow(&blocks(&groups), how)
            };
            breathe(&mut leaves, how);
            leaves
                .into_iter()
                .map(|lines| (heads(&groups, &lines), lines, on, false))
                .collect()
        };
        let count = leaves.len();
        for (leaf, (heads, lines, on, about)) in leaves.drain(..).enumerate() {
            all.push(Place {
                chapter: which,
                leaf,
                leaves: count,
                lines,
                heads,
                on,
                about,
            });
        }
    }
    all
}

/// The most a group is moved down for air, at a master 1080 high.
pub(super) const AIR: f32 = 30.0;

/// Lets the groups of a column breathe over its height: what the page has
/// left under its last row is shared out before the groups after the first,
/// and under the last one, never more than [`AIR`] each. Nothing changes its
/// leaf, its column or its order.
pub(super) fn breathe(leaves: &mut [Leaf], flow: Flow) {
    let (columns, high) = match flow {
        Flow::Spread(high) => (2, high),
        Flow::Pages(columns, high) => (columns, high),
    };
    for leaf in leaves {
        for column in 0..columns {
            let mut blocks: Vec<usize> = Vec::new();
            let mut foot = 0.0_f32;
            for line in leaf.iter().filter(|line| line.column == column) {
                if !blocks.contains(&line.block) {
                    blocks.push(line.block);
                }
                foot = foot.max(line.y + line.h);
            }
            if blocks.len() < 2 || foot >= high {
                continue;
            }
            #[allow(clippy::cast_precision_loss)] // a handful of groups
            let air = ((high - foot) / blocks.len() as f32).min(AIR);
            for line in leaf.iter_mut().filter(|line| line.column == column) {
                let nth = blocks.iter().position(|b| *b == line.block).unwrap_or(0);
                #[allow(clippy::cast_precision_loss)] // a handful of groups
                let down = air * nth as f32;
                line.y += down;
            }
        }
    }
}

type Laid = (Vec<String>, Leaf, Option<usize>, bool);

fn heads(groups: &[Group], lines: &Leaf) -> Vec<String> {
    let mut titles: Vec<_> = lines
        .iter()
        .filter(|line| line.row.is_none())
        .filter_map(|line| groups[line.block].head.clone())
        .collect();
    // Both columns can begin with a continuation of the same month.
    titles.dedup();
    titles
}

/// The leaves of a chapter with a list.
fn list(
    which: Chapter,
    facts: &Facts,
    pointed: Option<usize>,
    pen: &Pen,
    mount: &Mount,
) -> Vec<Laid> {
    let (groups, split) = chapter(which, facts, pointed, pen);
    let column = |groups: &[Group], high: f32| core::flow(&blocks(groups), Flow::Pages(1, high));
    let high = mount.high();
    let mut leaves = column(&groups[..split], high);
    if leaves.len() > 1 && mount.kind != Kind::Page {
        leaves = column(&groups[..split], high - TURNS);
    }
    let first = pointed.or_else(|| leaves.iter().find_map(|leaf| entries(&groups, leaf).next()));
    // What stands beside a leaf, in columns of its own.
    let beside = |on: Option<usize>| -> (Vec<String>, Vec<Leaf>) {
        let (groups, split) = chapter(which, facts, on, pen);
        let mut columns = column(&groups[split..], high);
        for line in columns.iter_mut().flatten() {
            line.block += split;
        }
        columns.retain(|column| !column.is_empty());
        let names = columns.first().map(|lines| heads(&groups, lines));
        (names.unwrap_or_default(), columns)
    };
    let mut all: Vec<Laid> = Vec::new();
    let open = mount.columns.len() > 1;
    for mut lines in leaves {
        let here: Vec<usize> = entries(&groups, &lines).collect();
        let on = pointed
            .filter(|at| here.contains(at))
            .or(here.first().copied())
            .or(first);
        if open && let Some(mut right) = beside(on).1.into_iter().next() {
            for line in &mut right {
                line.column = 1;
            }
            lines.append(&mut right);
        }
        all.push((
            heads(&groups[..split], &list_only(&lines, split)),
            lines,
            on,
            false,
        ));
    }
    // What found no room beside the list, or has no place there at all.
    let (_, columns) = beside(first);
    let rest: Vec<Leaf> = columns.into_iter().skip(usize::from(open)).collect();
    let (groups, _) = chapter(which, facts, first, pen);
    for pair in rest.chunks(mount.columns.len().max(1)) {
        let mut lines = Leaf::new();
        for (at, column) in pair.iter().enumerate() {
            lines.extend(column.iter().map(|line| core::Placed {
                column: at,
                ..*line
            }));
        }
        all.push((heads(&groups, &lines), lines, first, true));
    }
    all
}

/// The lines of a leaf that belong to its list.
fn list_only(lines: &Leaf, split: usize) -> Leaf {
    lines
        .iter()
        .filter(|line| line.block < split)
        .copied()
        .collect()
}

/// The leaf of a book laid out anew that shows what this one showed.
pub(super) fn same(all: &[Place], was: &Place) -> usize {
    let kin = |p: &Place| p.chapter == was.chapter && p.about == was.about;
    all.iter()
        .rposition(|p| kin(p) && p.leaf <= was.leaf)
        .or_else(|| all.iter().position(kin))
        .unwrap_or_else(|| nearest(all, (was.chapter, was.leaf)))
}

/// A leaf of a chapter, or the last it has before that one.
pub(super) fn nearest(all: &[Place], (chapter, leaf): (Chapter, usize)) -> usize {
    all.iter()
        .rposition(|p| p.chapter == chapter && !p.about && p.leaf <= leaf)
        .unwrap_or(0)
}
