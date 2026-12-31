//! The game menu: one button on the shelf's right end, and the panel it opens.
//!
//! The owner asked for it on 19.09.2026 — *"Aus den zwei Buttons rechts wird
//! ein Burger Menü. Es geht auf und dort ist ein schönes Menü (animationen zum
//! auf und zu gehen etc.), hier kommen noch mehr Buttons rein, aber erst Mal
//! die Zwei nur und eine Versionsanzeige+build des aktuellen Clients."* So
//! [`super::ways_out`]'s pair — offer a draw, concede — is now two rows in
//! here, the button that opens them is a burger, and under them stands the
//! one line that says which baylee this is.
//!
//! # Why the panel is retained and the button is not
//!
//! The button is drawn by [`super::sync_ledge`] like every other control on
//! the shelf, because it carries no state: it is a door, and a door looks the
//! same whichever side of it you are on. The **panel** cannot be, and the
//! reason is the same one the old owed strip (`ledge::pool`, gone since 09.12.2026) gives one door along: the shelf's
//! columns are despawned and rebuilt whenever [`super::LedgeRevision`]
//! changes, and `concede_armed` is one of that revision's fields. A panel
//! living in the right column would therefore be despawned by the very click
//! that arms the concession — and respawned at `t = 0`, replaying its own
//! arrival, in the half-second the player has to find the second press in.
//! So it is a child of `HudRoot` that `sync_overlay`'s sweep passes over by
//! marker, the fourth of those after the drawer, the tray's strip and the
//! mana pool.
//!
//! # Where it stands, and what it is allowed to cover
//!
//! Hard against the window's right margin, growing **up** out of the shelf
//! with its bottom-right corner pinned — [`motion::from_bottom_right`], the
//! function `motion.rs` predicted would be wanted one day. Its bottom edge is
//! the strip's bottom edge, so an open menu covered [`super::tray`]'s archive
//! box entirely while the tray was a strip. Since #264 the box stands in the
//! bar beside the burger, under the panel's edge, and what an open menu
//! covers is the mana pool's strip.
//!
//! That is allowed, and it is worth writing down why, because the sentence
//! next to `Z_TRAY` reads the other way at a glance. *"Demnach ist der Button
//! im Tray immer sichtbar"* was asked about a **maximised sheet** — a panel
//! that stands for as long as the player leaves it there, with no gesture of
//! their own holding it up. The owner's own gloss, 19.09.2026: *"Es bedeutet
//! nicht, dass dieser immer im Viewport sein muss, sondern dass er immer
//! irgend wie erreichbar sein soll … Er ist ein ganz gewöhnlicher Button wo
//! ein ausklapbares Menü (Submenü vom Burger) durchaus drüber darf."* A menu
//! the player is holding open, and closes with `Esc` or a second press of the
//! button that opened it, does not take the zones away; it stands in front of
//! them for as long as somebody is looking at it.
//!
//! # What the shelf gets back
//!
//! The right end took 222 px — the widest the pair ever gets — and took a
//! burger and the margin then. The width goes to the question in the
//! middle, which is the same trade the hand's tools made on the left when the
//! mana pool left that column.
//!
//! It also dissolves a workaround rather than merely shrinking one. The armed
//! concession used to be drawn **alone**, with the draw offer removed from
//! beside it, because the confirm wording is wider than both buttons together
//! and a grown button would have taken the press meant for the right end of
//! the question's last answer. In a column of fixed-width rows there is
//! nothing to overlap: the draw row stays where it is and goes
//! [`Weight::Dead`], which is also what makes the confirm row stay under the
//! pointer between the two presses instead of jumping 35 px up to fill the
//! gap.

#[allow(clippy::wildcard_imports)] // the HUD's own vocabulary
use super::*;
use crate::ui_button::UiButton;
mod parts;
mod phone;
mod priority;
pub(in crate::hud) mod remembered;
mod sharing;

/// How wide the panel is.
///
/// **Fixed**, and that is the decision rather than the number: a panel as wide
/// as its widest row would grow on the arming click, which moves the confirm
/// row out from under the pointer between press one and press two — the one
/// moment in this client where that matters most.
///
/// The number is a bound over two populations and is checked by
/// `the_panel_is_wide_enough_for_everything_it_can_ever_say`. The armed
/// concession is the widest label any *row* can show — `Aufgeben? Nochmal
/// drücken`, 174.9 px at [`LABEL_PT`] and 196.9 as a button — but it is not
/// what decides this number. The **version line** is: it is the one thing in
/// here that grows on its own, because the build number counts up with every
/// build made, and the worst shape it can take is this version as Cargo
/// stamps it, six digits of build, a ten-character commit and `-dirty`:
/// `0.1.0-beta.1+build.999999 (0123456789-dirty)`, 44 characters at
/// [`VERSION_PT`], which is 251.7. Plus [`MENU_PAD_X`] either side and the
/// border, 285.7 at the former text scale. The larger readability scale
/// needs 314.7; the constant retains seven pixels of spare width.
///
/// Every bound here was wrong once and the test said so, which is the
/// argument for bounding it there rather than measuring once by hand: the
/// first draft sized the panel against the armed label alone and was six
/// pixels too narrow for a version string nobody in this repository had seen
/// yet, and the second typed its worst version as `10.20.30`, which the
/// first beta's `0.1.0-beta.1` outgrew, so every dirty working copy drew a
/// version wider than the panel. The worst
/// shape is now built from the real version, so a bump that lengthens it is
/// measured by the same test.
const MENU_W: f32 = 322.0;

/// The least width of a table that has room for the list beside the stack.
const BESIDE: f32 = 900.0;

/// The air either side of a row. The drawer's number, because this is the
/// drawer's shape one level smaller.
const MENU_PAD_X: f32 = 16.0;

/// And above the first row and below the last line.
const MENU_PAD_Y: f32 = 8.0;

/// Between two rows.
const MENU_ROW_GAP: f32 = 5.0;

/// The row the music's controls stand in. The music stands above the table
/// (it follows the lobby's screens too), so the menu draws the row and the
/// music fills it the moment it is drawn (`music::fill_the_menu`), at the
/// menu's own sizes ([`menu_sizes`]).
#[derive(Component, Debug, Default)]
pub struct MusicSlot;

/// The row the updater's line stands in (#326), hidden until the updater has
/// something to say and fills it (`update::keep_the_menu_line`).
#[derive(Component, Debug, Default)]
pub struct UpdateSlot;

/// The sizes of what stands embedded in the game menu, its own
/// [`BUTTON_H`] and [`LABEL_PT`] rather than [`MENU_W`] read as a 322-pixel
/// phone window: text, small text, the tap height, the padding and the gap.
#[must_use]
pub const fn menu_sizes() -> (f32, f32, f32, f32, f32) {
    (LABEL_PT, VERSION_PT, BUTTON_H, BUTTON_PAD_X, MENU_ROW_GAP)
}

/// One of the menu's own buttons, for what is embedded in it.
pub fn menu_key(commands: &mut Commands, fonts: &UiFonts, label: &str) -> Entity {
    answer(commands, fonts, label, Weight::Secondary, None)
}

/// Between the last row and the rule, and between the rule and the version.
///
/// Wider than [`MENU_ROW_GAP`] on purpose: the rule is what says the line
/// under it is not a third button, and a rule crowded against a row reads as
/// that row's underline.
const MENU_RULE_GAP: f32 = 8.0;

/// The version line's size.
///
/// [`POOL_LABEL_PT`], which is the size this shelf already uses for the one
/// piece of text that never changes and is read once. Not bold, and not the
/// rows' [`LABEL_PT`]: it is the only thing in the panel that is not an
/// answer to anything.
const VERSION_PT: f32 = POOL_LABEL_PT;

/// The burger, in the shelf's row.
///
/// Square and a row button's own height, so it stands in the row rather than
/// beside it. [`super::tray`]'s two doors stand in the same row since #264
/// and take this size, so the three at the bar's right end are one set.
pub(super) const BURGER: f32 = icons::ICON;

/// The retained panel.
#[derive(Component)]
pub struct MenuPanel;

/// How far the panel's own arrival or departure has run.
///
/// the old owed strip's `StripZoom`'s twin, and separate from it for the reason
/// `motion.rs` gives about every `t` in this HUD: the two are shown and
/// hidden by different systems reading different conditions, and one
/// component would have to be told which of them it belonged to.
///
/// It starts **closed and finished** — `t` at the end of a fold — so a panel
/// that has never been opened is hidden without anything having to run.
#[derive(Component)]
pub struct MenuZoom {
    t: f32,
    closing: bool,
    stops: bool,
}

impl Default for MenuZoom {
    fn default() -> Self {
        Self {
            t: 1.0,
            closing: true,
            stops: false,
        }
    }
}

/// What the panel was last drawn from.
///
/// The fifth revision counter in this client, on the same argument as the
/// fourth: the panel changes when the menu is opened, when the concession is
/// armed and when this seat gains or loses priority, and the shelf changes
/// when the question does. One counter would have to lie about one of them.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
// Five bools, and they are five independent questions about one panel rather
// than a state that wants an enum: the menu can be open while the game is
// over, armed while a draw cannot be offered, and every pair of them occurs.
// Collapsing them would make the gate `==` compare something other than what
// the panel was built from, which is the one thing a revision counter must
// not do.
#[allow(clippy::struct_excessive_bools)]
pub struct MenuRevision {
    /// Whether a finger or a mouse presses its rows, and a phone's bar.
    controls: super::Controls,
    /// Where a phone's bar ends, which the panel stands on.
    floor: f32,
    guidance: Option<priority::Page>,
    /// The list of everything remembered, while it is open.
    remembered: Option<remembered::Page>,
    /// It stands beside the stack's column and not over it.
    beside: bool,
    /// How long that list is, for its row.
    remembers: usize,
    /// What a phone has in here and not beside the table.
    tools: Option<phone::Tools>,
    sharing: Vec<(String, Option<baylee_view::SeatSetting>)>,
    /// Whether the player has it open.
    open: bool,
    /// Whether the game has ended, which empties it of both ways out.
    over: bool,
    /// Whether the concession is waiting for its second press.
    armed: bool,
    /// Whether a draw may be offered at all (CR 104.4i).
    can_offer_draw: bool,
    /// The interface language, which is every label in here.
    lang: Option<Lang>,
    /// The arrangement in effect, from three seats: its row (DESIGN-v8
    /// §2.4).
    arrangement: Option<baylee_client_core::tableview::Arrangement>,
    /// Whether this client hosts the game (a house game).
    house: bool,
    /// Whether this table is a Tower Mode duel (leaving pauses for rejoin).
    tower: bool,
    /// Whether a lobby stands behind the table to draw the settings over
    /// it: a client seated straight into its game has none.
    settings: bool,
    /// Whether this client only watches: its way out is *Stop watching*.
    watching: bool,
    /// Whether the table is a replay: its way out is Leave replay.
    replay: bool,
    /// Whether *Leave the table* is waiting for its second press.
    leaving: bool,
    /// Whether this seat has already been eliminated in a multi-seat game.
    eliminated: bool,
    /// Whether this seat is making another player's decision (CR 724.5):
    /// the concession then says it is this seat's own (CR 724.6).
    controlling: bool,
}

/// Where the panel stands.
///
/// Its own function so a test can read it without an app, which is what
/// [`super::drawer::root_node`] and [`super::tray::root_node`] both have for
/// the same reason.
///
/// The bottom is the **strip's** bottom and not the strip's top: the panel
/// covers the strip rather than standing on it, so the two share an edge with
/// the shelf's lip and the join at the bottom is the one the strips already
/// make.
pub(in crate::hud) fn root_node() -> Node {
    Node {
        position_type: PositionType::Absolute,
        bottom: px(hand::HAND_ZONE_H - STRIP_LIP),
        right: px(EDGE),
        width: px(MENU_W),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Stretch,
        row_gap: px(MENU_ROW_GAP),
        padding: UiRect::axes(px(MENU_PAD_X), px(MENU_PAD_Y)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(STRIP_R)),
        ..default()
    }
}

/// The panel's frame for what presses it. On a phone it is three columns of
/// rows between the window's top and the bar with the question, beside the
/// doors, so that the button that opened it stays free to close it; what does
/// not fit there scrolls. On a tablet the same three columns stand on the
/// shelf: one column of a finger's rows is higher than its table.
fn frame(controls: super::Controls, (right, floor): (f32, f32), page: bool) -> Node {
    let desk = Node {
        right: px(right),
        ..root_node()
    };
    if controls.phone {
        phone::frame(floor, page)
    } else if controls.gestures && !page {
        Node {
            top: Val::Auto,
            right: desk.right,
            // Over the question, which a finger's answers raise.
            bottom: px(hand::HAND_ZONE_H + controls.rise() + crate::shellkit::phone::GAP),
            max_height: Val::Auto,
            ..phone::frame(floor, page)
        }
    } else {
        desk
    }
}

/// Gives every control of the panel a finger's height as it is drawn.
#[allow(clippy::type_complexity)] // a Bevy query
pub fn roomy_rows(
    revision: Res<MenuRevision>,
    panels: Query<(), With<MenuPanel>>,
    parents: Query<&ChildOf>,
    mut drawn: Query<
        (Entity, &mut Node),
        Or<(
            Added<crate::ui_button::UiButton>,
            Added<MenuButton>,
            Added<Feel>,
        )>,
    >,
) {
    if !revision.controls.gestures {
        return;
    }
    let hit = revision.controls.hit;
    for (button, mut node) in &mut drawn {
        if parents.iter_ancestors(button).any(|e| panels.contains(e)) {
            node.height = Val::Auto;
            node.min_height = px(hit);
            node.min_width = px(hit);
            node.flex_shrink = 0.0;
            node.align_items = AlignItems::Center;
            node.justify_content = JustifyContent::Center;
        }
    }
}

/// Spawns the panel, once, beside the shelf.
///
/// It is **pickable**, which is the one place it differs from both strips and
/// is not an oversight. A strip is exactly as wide as what is in it, so a
/// press on its padding is a press on nothing; this panel floats over the
/// table, so a press on its padding that fell through would reach whatever
/// card happens to be under it. The rows inside are pickable in their own
/// right.
pub(in crate::hud) fn spawn_menu_panel(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            MenuPanel,
            MenuZoom::default(),
            root_node(),
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            palette::elevation_upward(),
            ZIndex(Z_MENU),
            Visibility::Hidden,
            crate::hud::Scrolls,
            ScrollPosition::default(),
        ))
        .id()
}

/// The burger itself, in the shelf's right column.
///
/// Three bars and they stay three bars. The obvious mark is the right one
/// here, which is not the answer this HUD usually gives — the zone browser's
/// archive box beat the layer-group because the layer-group was *taken* and
/// the box was the more exact of the two. Neither applies: nothing else on
/// this screen is three bars, a list of ways out of a game is a list, and the
/// owner said "Burger Menü".
///
/// **Not** an ✕ while it is open. [`glyph::CLOSE`] is the sheet head's cross
/// and means "this dialog's `Esc`" everywhere it is drawn; a burger that
/// turns into one is a glyph swap with no counterpart anywhere in this
/// interface, and it changes the mark a player has just aimed at. What says
/// the menu is open is the panel standing on the button, and the button's own
/// ground going to [`palette::DIALOG_LIT`] — which is exactly how
/// [`super::tray`]'s button says the same thing about the zone dialog.
pub(super) fn burger(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    built: Controls,
    open: bool,
) -> Entity {
    let button = icons::icon_button(commands, fonts, built, glyph::BARS, Look::door(open));
    commands.entity(button).insert((
        MenuButton {
            action: MenuAction::ToggleGameMenu,
        },
        icons::tip(
            lang,
            Phrase::WorldMenu.text(lang),
            None,
            Phrase::ShelfTipMenu.text(lang),
        ),
    ));
    button
}

/// Fills the panel, or redraws it when what its rows say has changed.
///
/// Nothing here shows or hides the panel — [`grow_the_menu`] does both, at
/// the ends of the movement, for the old owed strip's `sync_pool`'s reason: a panel
/// taken off the screen on the frame it was dismissed never folds.
#[allow(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::type_complexity
)] // one panel, row by row
pub fn sync_menu(
    mut commands: Commands,
    duel: Res<Duel>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    texts: Option<Res<crate::cardtext::CardTexts>>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    mut revision: ResMut<MenuRevision>,
    mut panel: Query<(Entity, Option<&Children>, &Visibility, &mut MenuZoom), With<MenuPanel>>,
    host: Option<Res<crate::InstalledHost>>,
    behind: Option<Res<crate::outside::Behind>>,
    pointers: Option<Res<bevy::picking::events::PointerState>>,
    (parents, windows, ui, input, news): (
        Query<&ChildOf>,
        Query<&Window>,
        Option<Res<UiScale>>,
        Option<Res<crate::shellkit::InputClass>>,
        Option<Res<crate::outside::ChatNews>>,
    ),
) {
    let Ok((panel, standing, seen, mut fold)) = panel.single_mut() else {
        // No panel yet: the overlay has not built its root. The gate is left
        // untouched, so the next frame that has one builds on it.
        return;
    };
    let lang = Lang::of(&settings.lang);
    // A finished game empties it of both ways out, and since the version line
    // is all that would be left, it closes altogether. That is not tidiness:
    // `DuelSet::Input` does not run in `Finished`, so a menu left standing
    // under the end screen would be a panel that warms under the pointer and
    // answers nothing — the exact fault the pair in the corner had before
    // they came down to the shelf.
    let over = duel.ending().is_some();
    if fold.stops && (!duel.game_menu || !priority::available(&duel)) {
        fold.stops = false;
    }
    let listed = duel.recall.list.is_some() && duel.game_menu && priority::available(&duel);
    let controls = super::Controls::of(&duel, input.as_deref(), ui.as_deref());
    let next = MenuRevision {
        controls,
        floor: crate::hud::hand_drawer::floor(&duel),
        beside: listed
            && windows
                .iter()
                .any(|w| scale::space(w, ui.as_deref()).x >= BESIDE)
            && stack::holds_its_column(&duel, settings.stack_panel_at),
        guidance: fold.stops.then(|| priority::Page::read(&duel)),
        remembered: duel
            .recall
            .list
            .filter(|_| duel.game_menu && priority::available(&duel))
            .map(|at| remembered::Page::read(&duel, prefs.as_deref(), at, lang, texts.as_deref())),
        remembers: if duel.game_menu {
            remembered::count(&duel, prefs.as_deref())
        } else {
            0
        },
        tools: controls
            .phone
            .then(|| phone::Tools::read(&duel, prefs.as_deref(), news.as_deref())),
        sharing: if duel.game_menu && !over {
            duel.sharing_rows(lang)
        } else {
            Vec::new()
        },
        open: duel.game_menu && !over,
        over,
        armed: duel.concede_armed,
        can_offer_draw: duel.can_offer_draw(),
        lang: Some(lang),
        arrangement: (crate::arrangement::seat_count(&duel) >= 3).then_some(duel.arrangement),
        house: host
            .as_deref()
            .is_some_and(|h| h.0.link() == crate::host::LinkState::Local),
        tower: behind.as_deref().is_some_and(|b| b.tower_run)
            || crate::hud::tower::available(&duel),
        settings: behind.as_deref().is_some_and(|b| b.lobby),
        watching: duel.watching,
        replay: duel.replay.is_some(),
        leaving: duel.leave_armed,
        eliminated: duel.my_seat_eliminated(),
        controlling: duel.deciding_for().is_some(),
    };
    // Whether the panel is *showing*, which is not whether it is visible: one
    // in the middle of folding away is still on the screen and is already
    // answered for. Reading `Visibility` alone would start the same close on
    // every frame until it finished, which is a fold that never gets past its
    // first frame. `sync_tray` keeps the same pair.
    let showing = *seen != Visibility::Hidden && !fold.closing;
    // And the tree beside the counter, for the reason `sync_tray_strip`
    // records: the overlay can take this node away and spawn a fresh one, and
    // a counter that still described the old panel would leave the new one
    // empty until something happened to change.
    let drawn = standing.is_some_and(|kids| !kids.is_empty());
    if *revision == next && showing == next.open && (drawn || !next.open) {
        return;
    }
    // A row under a pointer that is down stays until it is up: a press whose
    // row was drawn anew in between is no click, and priority passes from
    // seat to seat, which changes the draw offer, just while somebody means
    // to concede. What changed is drawn after the release.
    let on_a_row = |hit: &Entity| parents.iter_ancestors(*hit).any(|above| above == panel);
    let held = pointers.is_some_and(|state| {
        let mut buttons = state.pointer_buttons.values();
        buttons.any(|button| button.pressing.keys().any(on_a_row))
    });
    if next.open && showing && drawn && held {
        return;
    }
    // Which way the panel is going. A change of direction restarts the
    // movement; a redraw in the same direction leaves it where it is, so a
    // concession armed inside an open panel does not reopen it.
    let page = |of: &MenuRevision| (of.guidance.is_some(), of.remembered.is_some());
    let turned = page(&next) != page(&revision);
    if next.open == fold.closing {
        fold.closing = !next.open;
        fold.t = 0.0;
        // It opens at its head, wherever it was left the last time.
        if next.open {
            commands.entity(panel).insert(ScrollPosition::default());
        }
    } else if turned {
        commands.entity(panel).insert(ScrollPosition::default());
    }
    (*revision).clone_from(&next);

    if let Some(kids) = standing {
        for kid in kids {
            commands.entity(*kid).try_despawn();
        }
    }
    if !next.open {
        return;
    }
    // The list is read against the table, so nothing shows through it, and
    // the stack, which it may speak of, stays to be seen beside it.
    let right = if next.beside {
        2.0 * EDGE + stack::STACK_PANEL_W
    } else {
        EDGE
    };
    commands
        .entity(panel)
        .insert(if next.remembered.is_some() {
            (
                BackgroundColor(palette::DOCK_GROUND.with_alpha(1.0)),
                BorderColor::all(palette::DOCK_EDGE),
            )
        } else {
            (
                BackgroundColor(palette::DIALOG),
                BorderColor::all(palette::DIALOG_LINE),
            )
        })
        .insert(frame(
            next.controls,
            (right, next.floor),
            next.remembered.is_some() || next.guidance.is_some(),
        ));
    if let Some(page) = &next.remembered {
        remembered::show(&mut commands, panel, &fonts, lang, page, texts.as_deref());
        return;
    }
    if let Some(page) = &next.guidance {
        priority::show(&mut commands, panel, &fonts, lang, page);
        return;
    }

    let mut rows: Vec<(Place, Entity)> = Vec::with_capacity(24);
    // The draw offer keeps its place while the concession is armed rather
    // than being taken out of the column, which is what `ways_out` did with
    // it on the shelf. Two reasons and the second is the one that matters: a
    // draw cannot be offered in the middle of conceding, so `Dead` is what is
    // true; and a row that vanished would let the confirm row slide up under
    // a pointer that is about to press it.
    let offer_weight = if next.can_offer_draw && !next.armed && !next.watching {
        Weight::Secondary
    } else {
        Weight::Dead
    };
    let offer = answer(
        &mut commands,
        &fonts,
        Phrase::OfferADraw.text(lang),
        offer_weight,
        None,
    );
    if offer_weight == Weight::Dead {
        let why = if next.watching {
            Phrase::YouAreWatching
        } else if next.eliminated {
            Phrase::SeatEliminated
        } else if next.armed {
            Phrase::ConcedeConfirm
        } else {
            Phrase::HoldingPriority
        };
        commands.entity(offer).insert((
            crate::hud::Hint(why.text(lang).to_string()),
            Pickable::default(),
        ));
    } else {
        commands.entity(offer).insert(MenuButton {
            action: MenuAction::OfferDraw,
        });
    }
    rows.push((Place::WayOut, offer));
    for (label, setting) in &next.sharing {
        let weight = if setting.is_some() {
            Weight::Secondary
        } else {
            Weight::Dead
        };
        let row = answer(&mut commands, &fonts, label, weight, None);
        if let Some(setting) = setting {
            commands.entity(row).insert(MenuButton {
                action: MenuAction::ShareHand(*setting),
            });
        }
        rows.push((Place::Everyday, row));
    }

    let leave_replay = baylee_client_core::replay::words::ReplayPhrase::LeaveReplay.text(lang);
    let (words, weight) = if next.replay {
        (leave_replay, Weight::Secondary)
    } else if next.watching {
        (Phrase::StopWatching.text(lang), Weight::Secondary)
    } else if next.eliminated {
        (Phrase::Concede.text(lang), Weight::Dead)
    } else {
        // The engine hears a concession as its sender's own, so while this
        // seat decides for another player the row is still this seat's, and
        // it says so: nothing here concedes for the controlled player
        // (CR 724.6), and a bare "Concede" beside "You decide for …" read as
        // if it did.
        let (row, confirm) = if next.controlling {
            (Phrase::ConcedeYourself, Phrase::ConcedeYourselfConfirm)
        } else {
            (Phrase::Concede, Phrase::ConcedeConfirm)
        };
        if next.armed {
            (confirm.text(lang), Weight::Danger)
        } else {
            (row.text(lang), Weight::Secondary)
        }
    };
    let concede = answer(&mut commands, &fonts, words, weight, None);
    if weight == Weight::Dead {
        commands.entity(concede).insert((
            crate::hud::Hint(Phrase::SeatEliminated.text(lang).to_string()),
            Pickable::default(),
        ));
    } else {
        commands.entity(concede).insert(MenuButton {
            action: MenuAction::Concede,
        });
    }
    rows.push((Place::WayOut, concede));

    // Getting up without conceding (report 33): a spectator's *Stop
    // watching* above already is that, so a player's chair only.
    if !next.watching {
        let (words, weight) = if next.leaving {
            (Phrase::LeaveTableConfirm, Weight::Danger)
        } else {
            (Phrase::LeaveTable, Weight::Secondary)
        };
        let leave = answer(&mut commands, &fonts, words.text(lang), weight, None);
        commands.entity(leave).insert(MenuButton {
            action: MenuAction::LeaveGame,
        });
        rows.push((Place::WayOut, leave));
        // What leaving costs stands under the row, as the host's Leave says
        // it under its question (DESIGN-v5 §5): the armed row itself is as
        // short as the concession's (owner, 22.10.2026: the armed words were
        // too long for it). Armed or not, so arming moves nothing: the panel
        // stands on the burger and grows upward, and a line that came with
        // the arming slid the row out from under the pointer about to press
        // it again (found on the live check).
        let cost = if next.tower {
            Phrase::LeaveTableCostTower
        } else if next.house {
            Phrase::LeaveTableCostOffline
        } else {
            Phrase::LeaveTableCost
        };
        let line = commands
            .spawn((
                Text::new(cost.text(lang)),
                tf(&fonts, VERSION_PT),
                TextColor(palette::DIALOG_SOFT),
                Node {
                    width: percent(100),
                    // Under the whole row where the rows stand side by side.
                    grid_column: GridPlacement::start_end(1, -1),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        // Where the rows stand side by side the line comes with the question
        // it belongs to: under them all it would speak of none.
        if next.controls.gestures && !next.leaving {
            commands.entity(line).despawn();
        } else {
            rows.push((Place::WayOut, line));
        }
    }

    // The arrangement, on every frame (DESIGN-v8 §2.4); on a phone this is
    // the switcher's only door, the pill standing nowhere there.
    if let Some(arrangement) = next.arrangement {
        let row = answer(
            &mut commands,
            &fonts,
            &Phrase::ArrGameMenuRow.fill(lang, &[arrangement.name().text(lang)]),
            Weight::Secondary,
            None,
        );
        commands.entity(row).insert(MenuButton {
            action: MenuAction::ArrangementMenu,
        });
        rows.push((Place::Everyday, row));
    }
    let report = answer(
        &mut commands,
        &fonts,
        Phrase::ReportButton.text(lang),
        Weight::Secondary,
        None,
    );
    commands.entity(report).insert(MenuButton {
        action: MenuAction::Report,
    });
    rows.push((Place::Seldom, report));
    // Every setting, over the table (`lobby::table_settings`): dead where
    // no lobby stands behind it, and saying so.
    let (words, weight) = if next.settings {
        (Phrase::SettingsMenuRow, Weight::Secondary)
    } else {
        (Phrase::SettingsMenuRowAway, Weight::Dead)
    };
    let settings_row = answer(&mut commands, &fonts, words.text(lang), weight, None);
    if next.settings {
        commands.entity(settings_row).insert(MenuButton {
            action: MenuAction::Settings,
        });
    } else {
        commands.entity(settings_row).insert((
            crate::hud::Hint(Phrase::SettingsMenuRowAway.text(lang).to_string()),
            Pickable::default(),
        ));
    }
    rows.push((Place::Everyday, settings_row));
    let finger = next.controls.gestures;
    if priority::available(&duel) {
        let stops = duel.priority_stops.count();
        for entry in [
            priority::entry(&mut commands, &fonts, lang, stops, finger),
            remembered::entry(&mut commands, &fonts, lang, next.remembers, finger),
        ] {
            rows.push((Place::Orders, entry));
        }
    }
    if finger {
        phone::rows(&mut commands, &fonts, lang, &next, &mut rows);
    }

    let music = commands.spawn((MusicSlot, Node::default())).id();
    let music = if finger {
        phone::in_a_cell(&mut commands, music)
    } else {
        music
    };
    rows.push((Place::Orders, music));
    let switches = priority_switches(&mut commands, &fonts);
    if finger {
        rows.extend(switches.map(|switch| (Place::Orders, switch)));
    } else {
        rows.push((Place::Orders, in_a_column(&mut commands, &switches)));
    }
    let line = commands
        .spawn((
            UpdateSlot,
            Node {
                display: Display::None,
                ..default()
            },
        ))
        .id();
    rows.push((Place::Foot, line));
    let [rule, version, credit] = version_block(&mut commands, &fonts, lang);
    if finger {
        phone::foot(&mut commands, rule, [version, credit]);
    }
    rows.extend([rule, version, credit].map(|part| (Place::Foot, part)));
    // A desk reads them as they were written above. A finger has what is
    // wanted during a turn first and the ways out last.
    if finger {
        rows.sort_by_key(|(place, _)| *place);
    }
    let rows: Vec<Entity> = rows.into_iter().map(|(_, row)| row).collect();
    crate::hud::add_children_if_alive(&mut commands, panel, &rows);
}

/// Where a finger's menu has a row.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Place {
    Everyday,
    Orders,
    Seldom,
    WayOut,
    Foot,
}

/// The rule and the line under it: which baylee this is.
///
/// `baylee_build::short()`, the same string the lobby's header draws — and it
/// is the same string on purpose. What a bug report is worthless without is
/// one version, not two that were assembled separately and can disagree.
///
/// Three things set it apart from the rows above and no more: a rule, a
/// quieter ink, and no box at all. It is not pressable and does not warm.
///
/// Under it, Scryfall's attribution (`docs/legal/images.md` §3, #325): a
/// client seated straight into a game never shows the front door that
/// carries it too, and shows Scryfall's images all the same.
fn version_block(commands: &mut Commands, fonts: &UiFonts, lang: Lang) -> [Entity; 3] {
    let rule = commands
        .spawn((
            Node {
                height: px(1),
                margin: UiRect::top(px(MENU_RULE_GAP - MENU_ROW_GAP)),
                ..default()
            },
            BackgroundColor(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    let line = commands
        .spawn((
            Text::new(baylee_build::short()),
            tf(fonts, VERSION_PT),
            TextColor(palette::DIALOG_SOFT),
            Node {
                margin: UiRect::top(px(MENU_RULE_GAP - MENU_ROW_GAP)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let credit = commands
        .spawn((
            Text::new(Phrase::ScryfallCredit.text(lang)),
            tf(fonts, VERSION_PT),
            TextColor(palette::DIALOG_SOFT),
            Node {
                width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    [rule, line, credit]
}

/// Opens the panel and shuts it, and is the only thing that shows or hides it.
///
/// the old owed strip's `grow_the_pool` with one corner changed, and the same three
/// claims: it is shown on the **first** frame of an arrival, so a panel is
/// never drawn full size before it has arrived; it is hidden on the **last**
/// frame of a fold, so it is never taken off the screen in the middle of its
/// own movement; and the corner that stays still is the one the button that
/// opened it is under.
pub fn grow_the_menu(
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    mut panels: Query<(&mut MenuZoom, &mut UiTransform, &mut Visibility), With<MenuPanel>>,
) {
    let still = prefs.all().reduce_motion;
    for (mut fold, mut transform, mut seen) in &mut panels {
        // At rest, either way, and an early continue rather than arithmetic
        // over the top of it: `Mut` writes on every deref, so a panel simply
        // standing there would mark itself changed on every frame.
        if fold.t >= 1.0 {
            continue;
        }
        let span = if fold.closing {
            motion::ZOOM_OUT
        } else {
            motion::ZOOM_IN
        };
        fold.t = motion::step(fold.t, span, time.delta_secs(), still);
        if fold.closing {
            if fold.t >= 1.0 {
                *seen = Visibility::Hidden;
                continue;
            }
        } else if *seen != Visibility::Inherited {
            *seen = Visibility::Inherited;
        }
        let scale = if fold.closing {
            motion::shutting(fold.t)
        } else {
            motion::opening(fold.t)
        };
        transform.scale = Vec2::splat(scale);
        transform.translation = motion::from_bottom_right(scale);
    }
}

mod switches;
#[cfg(test)]
use switches::PrioritySwitch;
pub use switches::show_priority_switch;
use switches::{in_a_column, priority_switches};

#[cfg(test)]
mod tests {
    /// The game menu's priority-sound switch says the device's state, and
    /// follows it when it changes (DESIGN-v7 §4.5).
    #[test]
    fn the_priority_switch_says_its_state() {
        let mut app = App::new();
        app.insert_resource(crate::settings::ClientSettings::default())
            .add_systems(Update, show_priority_switch);
        let label = app.world_mut().spawn((Text::new(""), PrioritySwitch)).id();
        app.update();
        let said = |app: &App| app.world().get::<Text>(label).expect("a text").0.clone();
        assert_eq!(said(&app), "Priority sound: on");
        app.world_mut()
            .resource_mut::<crate::settings::ClientSettings>()
            .audio
            .priority_cue = false;
        app.update();
        assert_eq!(said(&app), "Priority sound: off");
    }

    use super::*;

    /// The panel is wide enough for everything it can ever say.
    ///
    /// Two populations and the second is the one that moves on its own: every
    /// row label in every language, and the version line, whose build number
    /// grows with every build made. So the version is bounded at a shape
    /// rather than at today's string — six digits of build number, a ten
    /// character commit and the `-dirty` suffix — and the real
    /// `baylee_build::short()` is held against that shape, which is what
    /// makes the bound a measurement instead of a guess.
    ///
    /// Every row `sync_menu` can draw is in the first population, the leave
    /// rows of report 33 too: they were not, and the armed one ran out of the
    /// panel (owner, 22.10.2026, "the confirmation button text is too long").
    #[test]
    fn the_panel_is_wide_enough_for_everything_it_can_ever_say() {
        use baylee_client_core::layout::Arrangement;
        use baylee_client_core::replay::words::ReplayPhrase;
        let inside = MENU_W - 2.0 * MENU_PAD_X - 2.0;
        for lang in [Lang::En, Lang::De] {
            let mut rows: Vec<String> = [
                Phrase::OfferADraw,
                Phrase::Concede,
                Phrase::ConcedeConfirm,
                Phrase::ConcedeYourself,
                Phrase::ConcedeYourselfConfirm,
                Phrase::StopWatching,
                Phrase::LeaveTable,
                Phrase::LeaveTableConfirm,
                Phrase::ReportButton,
                Phrase::SettingsMenuRow,
                Phrase::SettingsMenuRowAway,
            ]
            .iter()
            .map(|phrase| phrase.text(lang).to_string())
            .collect();
            rows.push(ReplayPhrase::LeaveReplay.text(lang).to_string());
            rows.extend(
                Arrangement::ALL
                    .iter()
                    .map(|a| Phrase::ArrGameMenuRow.fill(lang, &[a.name().text(lang)])),
            );
            for label in &rows {
                let row = crate::hud::text_width(label, LABEL_PT, true) + 2.0 * BUTTON_PAD_X + 2.0;
                assert!(
                    row <= inside,
                    "{lang:?} {label:?} sets {row:.1} and the panel holds {inside:.1}"
                );
            }
        }
        let worst = widest_version();
        let line = crate::hud::text_width(&worst, VERSION_PT, false);
        assert!(
            line <= inside,
            "{worst:?} sets {line:.1} and the panel holds {inside:.1}"
        );
        let real = baylee_build::short();
        assert!(
            real.chars().count() <= worst.chars().count(),
            "this build's version is longer than the shape it was bounded at: {real:?}"
        );
    }

    /// The widest version line a build of this version can draw.
    ///
    /// Built from the real pieces rather than typed as a literal, which is
    /// what the first bound got wrong: it was a three-part version with no
    /// pre-release tag, `10.20.30+build.999999 (0123456789-dirty)`, and the
    /// first beta, `0.1.0-beta.1`, is two characters longer than `10.20.30`,
    /// so a dirty tree's version outgrew the shape and the test failed on
    /// every working copy with an edit in it. So: the version exactly as
    /// Cargo stamps it (a bump that lengthens it re-measures here), the
    /// build number at the six digits CI's run number will not pass for
    /// years, the commit at the ten characters `COMMIT_SHORT` always has,
    /// and the dirty marker.
    fn widest_version() -> String {
        let build = baylee_build::BUILD_NUMBER;
        assert!(
            build.len() <= 6,
            "the build number {build} passed the six digits the menu is bounded at"
        );
        let commit = baylee_build::COMMIT_SHORT;
        assert!(
            commit.len() <= 10,
            "the commit {commit} is longer than the ten characters it is cut to"
        );
        format!("{}+build.999999 (0123456789-dirty)", baylee_build::VERSION)
    }

    /// The bound is the dirty shape of *this* version, so it holds for the
    /// string a dirty working copy draws, whatever its commit count: a
    /// clean build and a dirty one of the same commit both fit.
    #[test]
    fn the_widest_version_is_this_version_dirty() {
        let worst = widest_version();
        assert!(worst.starts_with(baylee_build::VERSION));
        assert!(worst.ends_with("-dirty)"));
        for shape in [
            format!("{}+build.1 (abcdef1234)", baylee_build::VERSION),
            format!("{}+build.4242 (abcdef1234-dirty)", baylee_build::VERSION),
        ] {
            assert!(shape.chars().count() <= worst.chars().count(), "{shape}");
        }
    }

    /// The panel covers the right strip rather than standing on it. That
    /// strip was the tray's and is the mana pool's since #264; the tray's
    /// doors are in the bar, under the panel's bottom edge.
    ///
    /// Both are read out of the two nodes rather than out of the constants,
    /// because what the claim is about is where two nodes are drawn: the
    /// strip and the panel share a bottom edge, and the panel is the taller
    /// of the two at every size it is ever drawn.
    #[test]
    fn the_panel_and_the_strip_stand_on_one_edge() {
        let strip = super::super::strip_node(super::super::StripSide::Right);
        let menu = root_node();
        assert_eq!(
            strip.bottom, menu.bottom,
            "the panel comes out of the shelf where the strip does"
        );
        assert_eq!(strip.right, menu.right, "and against the same margin");
        // That it stands *over* the strip is two constants compared, so it is
        // a `const _` beside `Z_MENU` itself rather than an assertion here
        // that could never fail at run time.
    }
}

#[cfg(test)]
mod pointer_tests;
