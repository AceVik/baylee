//! The Tab orders of Play, Decks, the room and their sheets
//! (`docs/client/shell.md`): one [`TabOrder`] per screen and sheet. The
//! screens put a [`Stop`] naming these on every focusable control they draw,
//! and the kit's walker and its tests read the same tables (§9.5).
//!
//! The header's own stops are the shell kit's (`WP0b`); these are the body's.

use crate::shellkit::focus::spatial::{Along, Keeps, Walked};
use crate::shellkit::focus::{Stop, TabOrder};
use bevy::prelude::*;

/// The home (§1.3 "Home"): what waits for the player, the six things on the
/// table, then the top line from left to right.
pub(crate) const HOME: TabOrder = TabOrder {
    name: "home",
    stops: &[
        "return",
        "play",
        "ranked",
        "adventure",
        "profile",
        "tower",
        "tasks",
        "baylee",
        "lobby",
        "decks",
        "replays",
        "advent",
        "gateway",
        "chat",
        "friends",
        "bell",
        "settings",
        "quit",
    ],
    modal: false,
};

/// Play's step (§1.3 "Play's step"): what waits for the player, the three
/// things, the tables on the sheet, then the top line from left to right.
pub(crate) const STEP: TabOrder = TabOrder {
    name: "step",
    stops: &[
        "return", "table", "draft", "house", "find", "sort", "chips", "open", "pages", "all",
        "baylee", "back", "advent", "gateway", "chat", "friends", "bell", "settings", "quit",
    ],
    modal: false,
};

/// The player's book in the home's picture (§1.3 "The book"): the bookmarks,
/// the left page, the right one, then the top line from left to right.
pub(crate) const BOOK: TabOrder = TabOrder {
    name: "book",
    stops: &super::profilebook::keys::IN_THE_LOBBY,
    modal: false,
};

/// Play (§1.3 "Play"), in the order its lane and its tables are read: what
/// the lane is there for first (the offline start, or finding and opening a
/// table), then the other ways to play, then the tables beside or under it.
pub(crate) const PLAY: TabOrder = TabOrder {
    name: "play",
    stops: &[
        "minis",
        "return",
        "change-deck",
        "edit",
        "more",
        "play-house",
        "difficulty",
        "create",
        "refresh",
        "ranked-board",
        "advent",
        "ranked",
        "tower",
        "daily",
        "weekly",
        "adventure",
        "draft",
        "recent",
        "search",
        "chips",
        "sort",
        "tables",
        "pager",
        "baylee",
        "donate",
        "quit",
    ],
    modal: false,
};

/// Play where the tables stand over the lane: the row that finds and opens
/// one is the head of their list, and the list follows it. `play::home` says
/// which of the two is walked (`TabTables::walk`).
pub(crate) const PLAY_TABLES_FIRST: TabOrder = TabOrder {
    name: PLAY.name,
    stops: &[
        "search",
        "refresh",
        "create",
        "chips",
        "sort",
        "tables",
        "pager",
        "minis",
        "return",
        "change-deck",
        "edit",
        "more",
        "play-house",
        "difficulty",
        "ranked-board",
        "advent",
        "ranked",
        "tower",
        "daily",
        "weekly",
        "adventure",
        "draft",
        "recent",
        "baylee",
        "donate",
        "quit",
    ],
    modal: false,
};

/// Global tasks: the task and ranking rows are arrow-walked composites.
pub(crate) const CHALLENGES: TabOrder = TabOrder {
    name: "challenges",
    stops: &[
        "refresh",
        "back",
        "active",
        "tasks",
        "echoes",
        "tower",
        "upgrades",
        "cancel-choice",
        "choose",
        "tower-badges",
        "badges",
        "older",
        "play",
        "hint",
        "abandon",
        "visibility",
        "deck",
        "rules",
        "boards",
        "pager",
        "multiplayer",
        "baylee",
        "donate",
        "quit",
    ],
    modal: false,
};

/// The booster draft: its door, then a running draft from its head down to
/// the button that takes the chosen card. A pack, the sets, the open pods and
/// the pool are walked with the arrows.
pub(crate) const DRAFT: TabOrder = TabOrder {
    name: "draft",
    stops: &[
        "back",
        "leave",
        "refresh",
        "retry",
        "away",
        "segments",
        "search",
        "year",
        "way-out",
        "paste",
        "sets",
        "start",
        "build",
        "play",
        "save",
        "pack",
        "pick",
        "pool-sheet",
        "last",
        "order",
        "pool",
        "fan",
        "product",
        "mix",
        "random",
        "seats",
        "password",
        "create",
        "decks",
        "pods",
        "friends",
        "baylee",
        "donate",
        "quit",
    ],
    modal: false,
};

/// A sheet of the draft: the chosen set, the pool where it has no room
/// beside the pack, or the question for a locked pod's password.
pub(crate) const DRAFT_SHEET: TabOrder = TabOrder {
    name: "draft-sheet",
    stops: &[
        "fan", "product", "mix", "random", "seats", "password", "create", "last", "order", "pool",
        "cancel", "open", "close",
    ],
    modal: true,
};

/// Assistance and abandonment require an explicit, keyboard-accessible answer.
pub(crate) const CHALLENGE_CONFIRM: TabOrder = TabOrder {
    name: "challenge-confirm",
    stops: &["cancel", "confirm"],
    modal: true,
};

/// The room (§1.3 "Room"): breadcrumb, Copy invite, Leave, Start, the rail,
/// the seats.
pub(crate) const ROOM: TabOrder = TabOrder {
    name: "room",
    stops: &[
        "back",
        "copy-invite",
        "leave",
        "start",
        "edit-rules",
        "host-assistant",
        "starts",
        "save-start",
        "set-teams",
        "places",
        "place-options",
        "place-answers",
        "balance",
        "team-targets",
        "team-name",
        "team-actions",
        "assist-lines",
        "assist-decide",
        "start-options",
        "start-prompt",
        "start-actions",
        "start-tiers",
        "seats",
        "board",
        "counter",
        "baylee",
        "donate",
        "quit",
    ],
    modal: false,
};

/// The Create-table sheet (§1.3 "Create-table sheet").
pub(crate) const CREATE: TabOrder = TabOrder {
    name: "create-table",
    stops: &[
        "again",
        "assist-open",
        "naming",
        "name",
        "password",
        "players",
        "assist",
        "assist-tiers",
        "assist-cancel",
        "assist-undo",
        "kinds",
        "own",
        "own-2",
        "own-3",
        "divisions",
        "packs",
        "chairs",
        "decks-more",
        "decks",
        "modes",
        "details",
        "life-presets",
        "life-less",
        "life-value",
        "life-more",
        "mulligan-presets",
        "clock-presets",
        "clock-less",
        "clock-value",
        "clock-more",
        "loops",
        "spectators",
        "rules",
        "cancel",
        "open",
    ],
    modal: true,
};

/// The history sheet (§1.3 "History sheet").
pub(crate) const HISTORY: TabOrder = TabOrder {
    name: "history",
    stops: &[
        "versions", "compare", "show-all", "diff", "export", "close", "restore",
    ],
    modal: true,
};

/// A house deck's preview sheet (§1.3 "Preview sheet (house)").
pub(crate) const PREVIEW: TabOrder = TabOrder {
    name: "preview",
    stops: &["close", "add-and-use", "add"],
    modal: true,
};

/// The deck picker (§1.3 "Deck picker sheet (Change deck)").
pub(crate) const PICKER: TabOrder = TabOrder {
    name: "picker",
    stops: &[
        "mode", "own", "remember", "rating", "groups", "query", "sort", "colors", "fitting",
        "legal", "clear", "tiles", "pages", "chosen", "use", "cancel",
    ],
    modal: true,
};

/// The chair sheet (§1.3 "Chair sheet (LLM seat)").
pub(crate) const CHAIR: TabOrder = TabOrder {
    name: "chair",
    stops: &[
        "controls",
        "adapter",
        "add",
        "key",
        "key-keep",
        "key-forget",
        "model",
        "effort",
        "keep",
        "deck",
        "recheck",
        "remove",
        "cancel",
        "seat",
    ],
    modal: true,
};

/// A menu from a `⋯` or a caret: one composite (§1.4 "Menu").
pub(crate) const MENU: TabOrder = TabOrder {
    name: "menu",
    stops: &["items"],
    modal: true,
};

/// Every table this module holds ([`register`] adds them to the walker's).
pub(crate) const ALL: [&TabOrder; 15] = [
    &HOME,
    &STEP,
    &BOOK,
    &PLAY,
    &CHALLENGES,
    &CHALLENGE_CONFIRM,
    &ROOM,
    &CREATE,
    &HISTORY,
    &PREVIEW,
    &PICKER,
    &CHAIR,
    &MENU,
    &DRAFT,
    &DRAFT_SHEET,
];

/// The places that read the arrows themselves, and which of them.
const WALKED: [Walked; 11] = [
    Walked {
        table: HOME.name,
        ids: &[],
        along: Along::Both,
        keeps: Keeps::Focus,
    },
    Walked {
        table: STEP.name,
        ids: &[],
        along: Along::Both,
        keeps: Keeps::Focus,
    },
    // The book looks around itself; its top line is the header's.
    Walked {
        table: BOOK.name,
        ids: &super::profilebook::keys::STOPS,
        along: Along::Both,
        keeps: Keeps::Focus,
    },
    Walked {
        table: super::profilebook::ORDER.name,
        ids: &[],
        along: Along::Both,
        keeps: Keeps::Focus,
    },
    Walked {
        table: DRAFT.name,
        ids: &["pack", "sets"],
        along: Along::Both,
        keeps: Keeps::Focus,
    },
    // The rows are one stop, and the cursor in them is the builder's.
    Walked {
        table: crate::buildui::BUILDER,
        ids: &["pool", "deck"],
        along: Along::Down,
        keeps: Keeps::Cursor,
    },
    Walked {
        table: crate::buildui::BUILDER,
        ids: &["tray-cards", "board-cards"],
        along: Along::Both,
        keeps: Keeps::Cursor,
    },
    Walked {
        table: crate::buildui::BUILDER,
        ids: &["board-size"],
        along: Along::Across,
        keeps: Keeps::Cursor,
    },
    Walked {
        table: HISTORY.name,
        ids: &["versions"],
        along: Along::Down,
        keeps: Keeps::Value,
    },
    Walked {
        table: HISTORY.name,
        ids: &["compare"],
        along: Along::Across,
        keeps: Keeps::Value,
    },
    // The picture under the square is dragged by them.
    Walked {
        table: crate::settingsui::keys::SETTINGS.name,
        ids: &["picture-crop"],
        along: Along::Both,
        keeps: Keeps::Value,
    },
];

/// Adds every table the lobby, its settings, the builder and the report form
/// draw to the ones the shell's walker knows (`shellkit::focus::TabTables`).
pub(crate) fn register(app: &mut App) {
    crate::shellkit::focus::register(app, &ALL);
    crate::shellkit::focus::spatial::walked(app, &WALKED);
    // Past "Back", which is a button of the controller, and the search.
    crate::shellkit::focus::spatial::begins(app, crate::settingsui::keys::SETTINGS.name, "nav");
    crate::shellkit::focus::register(
        app,
        &[
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            &super::room::api::ORDER,
            &super::deck_appearance::ORDER,
            &super::advent::ORDER,
            &super::profilebook::ORDER,
            &super::ranked_profile::ORDER,
            &super::invites::ORDER,
            &super::invites::CONFIRM,
            #[cfg(not(target_arch = "wasm32"))]
            &super::manage::stops::PAGE,
            #[cfg(not(target_arch = "wasm32"))]
            &super::manage::stops::QUESTION,
            &super::lan::ORDER,
            &super::front::keys::GATEWAY,
            &super::front::keys::SIGN_IN,
            &super::front::keys::CREATE,
            &super::front::keys::GUEST,
            &super::front::keys::NEW_PASSWORD,
            &super::front::keys::TERMS,
            &super::front::keys::ABOUT,
            &super::memorial::ALBUM_ORDER,
            &super::bans::ORDER,
            &crate::settingsui::keys::SETTINGS,
            &crate::settingsui::keys::PROFILE_SHEET,
            &super::ranked::ORDER,
            &super::echoes::keys::ORDER,
            &super::echoes::keys::CONFIRM,
            &super::echoes::keys::INSPECT,
            &super::echoes::keys::REWARD,
            &crate::buildui::BUILDER_ORDER,
            &crate::buildui::BUILDER_SHEET_ORDER,
            // The report sheet, over the lobby or the table (window B).
            &crate::report::REPORT,
            &crate::report::REPORT_CONFIRM,
            &crate::buildui::cardwindow::CARD_ORDER,
        ],
    );
}

/// Puts a stop of `order` on a control (its hit wrapper, which carries its
/// press).
pub(crate) fn stop(commands: &mut Commands, control: Entity, order: &TabOrder, id: &'static str) {
    commands.entity(control).insert(Stop::new(order.name, id));
}

/// Puts item `item` of the composite `id` of `order` on a control.
pub(crate) fn item(
    commands: &mut Commands,
    control: Entity,
    order: &TabOrder,
    id: &'static str,
    item: usize,
) {
    commands.entity(control).insert(Stop::nth(
        order.name,
        id,
        u16::try_from(item).unwrap_or(u16::MAX),
    ));
}

/// Puts a stop on a lobby text field's box (`text_field` answers the
/// column around it; the box, which carries the field's press, is its last
/// child).
pub(crate) fn field(commands: &mut Commands, column: Entity, order: &TabOrder, id: &'static str) {
    let stop = Stop::new(order.name, id);
    commands.queue(move |world: &mut World| {
        let boxed = world
            .get::<Children>(column)
            .and_then(|children| children.last().copied());
        if let Some(boxed) = boxed
            && let Ok(mut entity) = world.get_entity_mut(boxed)
        {
            entity.insert(stop);
        }
    });
}

/// Makes every child of `parent` that carries a press an item of the
/// composite `id`, in order: a kit tab bar, a segmented control, a stepper,
/// a menu's rows.
pub(crate) fn items_of(
    commands: &mut Commands,
    parent: Entity,
    order: &TabOrder,
    id: &'static str,
) {
    let table = order.name;
    commands.queue(move |world: &mut World| {
        let children: Vec<Entity> = world
            .get::<Children>(parent)
            .map_or_default(|c| c.iter().collect());
        let mut n = 0u8;
        for child in children {
            // A disabled stepper button is its column's first child under
            // Touch; the press stands on the hit wrapper either way.
            let target = if world.get::<super::Press>(child).is_some() {
                Some(child)
            } else {
                world
                    .get::<Children>(child)
                    .and_then(|c| c.iter().find(|e| world.get::<super::Press>(*e).is_some()))
            };
            if let Some(target) = target
                && let Ok(mut entity) = world.get_entity_mut(target)
            {
                entity.insert(Stop::item(table, id, n));
                n = n.saturating_add(1);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every order is one the walker knows once the lobby registered them,
    /// so its stops are walked at all.
    #[test]
    fn every_order_is_one_the_walker_knows() {
        let mut app = App::new();
        register(&mut app);
        let known = app.world().resource::<crate::shellkit::focus::TabTables>();
        for order in ALL {
            assert!(
                known.table(order.name).is_some(),
                "{} is not registered",
                order.name
            );
        }
    }
}
