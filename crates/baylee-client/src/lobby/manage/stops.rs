//! Where the page's controls stand in the order of the Tab key: the list of
//! sections, the controls over the page, and for each part of it what heads
//! it, its rows and what is under it. Within one of them the arrows walk.

use crate::shellkit::focus::{Stop, TabOrder};

/// An administrator's page.
pub(crate) const PAGE: TabOrder = TabOrder {
    name: "manage",
    stops: &[
        "close", "refresh", "rail", "switch", "tool0", "tool1", "tool2", "tool3", "tool4", "tool5",
        "tool6", "tool7", "find", "head0", "rows0", "foot0", "head1", "rows1", "foot1", "head2",
        "rows2", "foot2", "head3", "rows3", "foot3", "head4", "rows4", "foot4", "head5", "rows5",
        "foot5", "head6", "rows6", "foot6", "head7", "rows7", "foot7", "head8", "rows8", "foot8",
        "head9", "rows9", "foot9", "head10", "rows10", "foot10", "head11", "rows11", "foot11",
        "head12", "rows12", "foot12", "head13", "rows13", "foot13", "head14", "rows14", "foot14",
        "head15", "rows15", "foot15", "head16", "rows16", "foot16", "head17", "rows17", "foot17",
        "head18", "rows18", "foot18", "head19", "rows19", "foot19", "head20", "rows20", "foot20",
        "head21", "rows21", "foot21", "head22", "rows22", "foot22", "head23", "rows23", "foot23",
    ],
    modal: true,
};

/// Its question before something is done.
pub(crate) const QUESTION: TabOrder = TabOrder {
    name: "manage-ask",
    stops: &[
        "pick0", "pick1", "pick2", "line0", "offer0", "line1", "offer1", "line2", "offer2",
        "line3", "offer3", "line4", "offer4", "line5", "offer5", "line6", "offer6", "line7",
        "offer7", "line8", "offer8", "line9", "offer9", "line10", "offer10", "line11", "offer11",
        "line12", "offer12", "line13", "offer13", "line14", "offer14", "line15", "offer15",
        "line16", "offer16", "line17", "offer17", "line18", "offer18", "line19", "offer19",
        "sign-in", "cancel", "go",
    ],
    modal: true,
};

const TOOLS: [&str; 8] = [
    "tool0", "tool1", "tool2", "tool3", "tool4", "tool5", "tool6", "tool7",
];
const HEADS: [&str; 24] = [
    "head0", "head1", "head2", "head3", "head4", "head5", "head6", "head7", "head8", "head9",
    "head10", "head11", "head12", "head13", "head14", "head15", "head16", "head17", "head18",
    "head19", "head20", "head21", "head22", "head23",
];
const ROWS: [&str; 24] = [
    "rows0", "rows1", "rows2", "rows3", "rows4", "rows5", "rows6", "rows7", "rows8", "rows9",
    "rows10", "rows11", "rows12", "rows13", "rows14", "rows15", "rows16", "rows17", "rows18",
    "rows19", "rows20", "rows21", "rows22", "rows23",
];
const FEET: [&str; 24] = [
    "foot0", "foot1", "foot2", "foot3", "foot4", "foot5", "foot6", "foot7", "foot8", "foot9",
    "foot10", "foot11", "foot12", "foot13", "foot14", "foot15", "foot16", "foot17", "foot18",
    "foot19", "foot20", "foot21", "foot22", "foot23",
];
const PICKS: [&str; 3] = ["pick0", "pick1", "pick2"];
const LINES: [&str; 20] = [
    "line0", "line1", "line2", "line3", "line4", "line5", "line6", "line7", "line8", "line9",
    "line10", "line11", "line12", "line13", "line14", "line15", "line16", "line17", "line18",
    "line19",
];
const OFFERS: [&str; 20] = [
    "offer0", "offer1", "offer2", "offer3", "offer4", "offer5", "offer6", "offer7", "offer8",
    "offer9", "offer10", "offer11", "offer12", "offer13", "offer14", "offer15", "offer16",
    "offer17", "offer18", "offer19",
];

/// The page controls belonging to a table's focused control.
pub(super) fn footer(id: &str) -> Option<&'static str> {
    FEET.iter()
        .enumerate()
        .find_map(|(i, foot)| [HEADS[i], ROWS[i], *foot].contains(&id).then_some(*foot))
}

/// A control of the page.
pub(super) const fn on_page(id: &'static str) -> Stop {
    Stop::new(PAGE.name, id)
}

/// The `item`th of the page's controls under one name.
pub(super) fn nth(id: &'static str, item: usize) -> Stop {
    Stop::nth(PAGE.name, id, u16::try_from(item).unwrap_or(u16::MAX))
}

/// The names of the controls over the page.
pub(super) fn tool(at: usize) -> &'static str {
    TOOLS[at.min(TOOLS.len() - 1)]
}

/// The names of the choices of a question.
pub(super) fn pick(at: usize) -> &'static str {
    PICKS[at.min(PICKS.len() - 1)]
}

/// A line of a question: its field, or its choices.
pub(super) fn line(at: usize) -> &'static str {
    LINES[at.min(LINES.len() - 1)]
}

/// What a line of a question can be filled with at a press.
pub(super) fn offer(at: usize) -> &'static str {
    OFFERS[at.min(OFFERS.len() - 1)]
}

/// The names within one part of the page. Those of a part so far down that no
/// page has it share the last ones.
#[derive(Clone, Copy, Debug)]
pub(super) struct Names {
    pub(super) head: &'static str,
    pub(super) rows: &'static str,
    pub(super) foot: &'static str,
}

/// The names in the `at`th part.
pub(super) fn part(at: usize) -> Names {
    let at = at.min(ROWS.len() - 1);
    Names {
        head: HEADS[at],
        rows: ROWS[at],
        foot: FEET[at],
    }
}
