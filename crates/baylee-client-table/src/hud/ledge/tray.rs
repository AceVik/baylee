//! The tray: the shelf's right-hand attachment, and the door the zone dialog
//! is put away behind.
//!
//! # The name, which collides
//!
//! `hud::tray` is **not** this. It is the zone dialog, and its name predates
//! the owner's word for the strip — *"Baue den Tray ein. Die Actions Bar ist
//! voll, aber an der Actions Bar hängt manchmal so ein Info text. Auf eine
//! ähnliche Art und Weise ist der Tray so ein Attachement an die Actions Bar
//! nur rechtsbündig und kleiner von der Höhe her"* (19.09.2026). The module
//! that draws the dialog should be `hud::zones`; renaming it is 409
//! occurrences across 26 source files and eight documents, it is nobody's
//! request, and it would bury this one. So the two words stand side by side
//! for now and this paragraph is the map: **`ledge::tray` is the strip,
//! `hud::tray` is the sheet it puts away.**
//!
//! # What it is
//!
//! The third retained attachment on this ledge, after [`super::drawer`] and
//! the old owed strip (`ledge::pool`, gone since 09.12.2026), and it is one for the same reason both of those are: it
//! outlives [`super::sync_ledge`]'s rebuild, which despawns every child of
//! the shelf on every sentence. A button that came and went with the
//! question above it could not be *always visible*, which is the one thing
//! the owner asked of it.
//!
//! # Where it stands: in the bar, beside the menu (#264)
//!
//! It was a strip hanging off the shelf's right end, the drawer's shorter
//! and right-aligned cousin. On 25.09.2026 the owner took the strips'
//! places for other things — *"On the right there are the log and zones
//! dialog buttons, put them left from the menu button at the right side
//! (sticked to right) into the actions bar"* — so the two buttons now stand
//! **on** the shelf, in its button row, directly left of the burger
//! ([`super::menu::burger`]) and the same size and ground as it: three doors
//! at the bar's right end that read as one set. The mana pool took the
//! right-hand strip (the old owed strip (`ledge::pool`, gone since 09.12.2026)) and the players the left.
//!
//! It is still its own retained node and not a child the shelf rebuilds, for
//! the reason above: an absolute node in the HUD root, laid over the shelf's
//! row, whose box is exactly its two buttons. The shelf keeps the room for
//! it free — [`Doors::reserved`] is the right column's reserve — so the
//! question in the middle cannot slide under it.
//!
//! Since 26.12.2026 the row's left half is the two standing orders
//! ([`super::switches`]), parted from the doors by a wider gap. They are a
//! node of their own in this one, which the doors' redraw leaves alone.
//!
//! It stands one rung up the z-ladder, at [`Z_TRAY`], over the sheet. As a
//! strip that was what kept it visible: a sheet is placed in a band that
//! stops [`EDGE`] above the hand zone, the strip stood seventeen pixels
//! taller than that gap, and *"Demnach ist der Button im Tray immer
//! sichtbar"* is the one thing the owner asked of it. In the bar no sheet
//! reaches it at all, so the rung is now a margin rather than the guard; it
//! stays, because a node over the sheet cannot be covered by one whatever
//! the band does next.
//!
//! **That sentence is about a sheet and about nothing else**, and it stood
//! here without its scope long enough to be read the other way: as a claim
//! that nothing may ever be drawn over this button. It cost a design decision
//! before the owner said what it meant — the game menu's panel was rejected
//! on it — so the clarification is recorded here and beside [`Z_TRAY`]:
//! *"Es bedeutet nicht, dass dieser immer im Viewport sein muss, sondern dass
//! er immer irgend wie erreichbar sein soll um den Zonen-Dialog jeder Zeit
//! öffnen zu können. Er ist ein ganz gewöhnlicher Button wo aus ausklapbares
//! Menü (Submenü vom Burger) durchaus drüber darf"* (19.09.2026).
//!
//! The rule is **reachable**, not visible. A panel the next press dismisses
//! may stand over this button; the sheet may not, because the sheet is the
//! thing the button is the way back from — a door covered by what is behind
//! it is not a door.
//!
//! # Why the button is a door and not a way out
//!
//! The zone dialog used to be *closed*. It is now *minimised*, and the
//! difference is not in [`Browser::close`] — which has always kept the ticks,
//! the filter and the placement — but in whether anything advertises that.
//! A window with an `✕` and no taskbar entry has been dismissed; the same
//! window with a button still standing on the shelf has been put down. So the
//! state is unchanged and the vocabulary around it is not, which is why
//! [`Browser::toggle_by_hand`] is one method and not two.
//!
//! The button is **held** while a question owns the sheet
//! ([`Browser::may_be_put_away`]). A question opens this dialog because one of
//! its answers is in a zone the table cannot show, so a tray button that put
//! it away would leave the player holding a question with no way to answer it.
//!
//! [`Browser::close`]: baylee_client_core::browser::Browser::close
//! [`Browser::toggle_by_hand`]: baylee_client_core::browser::Browser::toggle_by_hand
//! [`Browser::may_be_put_away`]: baylee_client_core::browser::Browser::may_be_put_away

#[allow(clippy::wildcard_imports)] // the HUD's own vocabulary
use super::*;
use crate::shellkit::phone;
use baylee_client_core::prefs::Action;

/// The gap between two buttons in the row, and between the row and the
/// burger to its right.
pub(super) const TRAY_GAP: f32 = icons::ICON_GAP;

/// What stands in the row beside the log and the zones, which always do: it
/// decides how much of the shelf the right end takes.
#[allow(clippy::struct_excessive_bools)] // independent doors, not states of one machine
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(in crate::hud) struct Doors {
    /// The two standing orders ([`super::switches`]).
    pub(super) switches: bool,
    /// The hidden Traitor has one more switch.
    pub(super) reveal: bool,
    /// The AI log's, once an AI seat's mind has said something, in a debug
    /// build ([`Duel::ai_log_heard`]).
    pub(super) ai_log: bool,
    /// The chat's, with a social session.
    pub(super) chat: bool,
    /// The Tower's gear, while a run has any.
    pub(super) tower: bool,
    /// Whose width the doors and the burger have ([`Self::sized`]).
    pub(super) built: Controls,
}

/// What a finger's question keeps between the two ends before the doors take
/// more than their squares: the widest pay row, with three lines of words
/// about life before it, at the size it has on a tablet.
const QUESTION_ROOM: f32 = 728.0;

impl Doors {
    pub(super) fn of(duel: &Duel, news: Option<&crate::outside::ChatNews>) -> Self {
        Self {
            switches: super::switches::stand(duel),
            reveal: duel.reveal_switch().is_some(),
            ai_log: duel.ai_log_heard,
            chat: news.is_some_and(|news| news.door),
            tower: crate::hud::tower::available(duel),
            built: Controls::default(),
        }
    }

    /// The doors in a window this wide. A pointer's are squares. A finger's
    /// share what the question leaves: they are as wide as the switches
    /// beside them where there is room for it, and each less, all alike,
    /// where there is not.
    #[allow(clippy::cast_precision_loss)] // logical window width
    pub(super) fn sized(self, controls: Controls, window_w: i32) -> Self {
        let faced = |face| Self {
            built: Controls {
                face: Some(face),
                ..controls
            },
            ..self
        };
        if !controls.gestures || controls.phone {
            return Self {
                built: controls,
                ..self
            };
        }
        let left = super::tools::reserved(1, controls);
        let right = faced(icons::ICON).reserved(controls);
        let room = super::controls::Room::between(left, right, window_w as f32).width();
        let spare = room - controls.size(QUESTION_ROOM);
        let share = (spare / (1 + self.count()) as f32).floor();
        faced((icons::ICON + share).clamp(icons::ICON, controls.icon()))
    }

    /// How many doors stand, the burger left out.
    fn count(self) -> usize {
        let doors = [true, true, self.ai_log, self.chat, self.tower];
        doors.into_iter().filter(|stands| *stands).count()
    }

    /// How much of the shelf the right end takes, the burger and the window's
    /// edge counted in. No button in it has a word, so this is arithmetic and
    /// the same in every language.
    #[allow(clippy::cast_precision_loss)] // five at most
    pub(super) fn reserved(self, controls: Controls) -> f32 {
        let doors = self.count() as f32 * (self.built.icon() + TRAY_GAP);
        let switches = if self.switches {
            super::switches::width(controls, self.reveal)
        } else {
            0.0
        };
        EDGE + self.built.icon() + doors + switches
    }
}

/// The retained strip.
#[derive(Component)]
pub struct TrayStrip;

/// The button that puts the zone dialog up, or puts it away.
#[derive(Component)]
pub struct TrayZones;

/// What the strip was last drawn from.
///
/// The fourth revision counter in this client and the second on this ledge,
/// for the old owed strip (`ledge::pool`, gone since 09.12.2026)'s reason: the strip changes on the browser's clock and
/// the shelf changes on the question's, and one counter would have to lie
/// about one of them.
#[allow(clippy::struct_excessive_bools)] // independent facts about five doors, not states of one machine
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct StripRevision {
    /// Whether the sheet is up. The button says which way it points.
    open: bool,
    /// Whether the button may be pressed at all.
    free: bool,
    /// Whether the game log's panel is up (#262). Its button says so the
    /// way the zones button does.
    log: bool,
    /// Tower gear uses the same tray, only while a run exposes equipment.
    tower: Option<bool>,
    /// Whether the AI log's door stands at all: only once an AI seat's mind
    /// has said something, in a debug build ([`Duel::ai_log_heard`]).
    ai_heard: bool,
    /// Whether the AI log's panel is up.
    ai_log: bool,
    /// The chat's door (the beta.8 chat window design §4.1), with a social
    /// session: lit while the panel stands on a chat tab, its unread count,
    /// and whether a whisper or a mention is among them.
    chat: Option<(bool, u32, bool)>,
    /// The view while a question holds the zones' door, whose tooltip repeats
    /// the question.
    held_at: Option<u64>,
    /// Whose width the doors have ([`Doors::sized`]).
    pub(in crate::hud) built: Controls,
    /// Whether a finger plays: it is told of no keys.
    finger: bool,
    /// The game menu's button where it stands with the doors, on a phone,
    /// and whether the menu is open.
    menu: Option<bool>,
    /// A phone's control for passing on, while there is something to skip.
    skips: bool,
    /// Active UI language for door tooltips.
    lang: Option<Lang>,
}

/// Where the row stands: in the shelf's button row, directly left of the
/// burger.
///
/// Its own function so a test can read it without an app, which is what
/// [`super::drawer::root_node`] has for the same reason.
///
/// On a phone it is a column down the window's right edge, over against the
/// players' chips, with the menu at its head: the bar under the table is the
/// question's.
pub(in crate::hud) fn root_node(controls: Controls) -> Node {
    if controls.phone {
        return Node {
            position_type: PositionType::Absolute,
            top: px(phone::TOP),
            right: px(phone::EDGE),
            flex_direction: FlexDirection::Column,
            row_gap: px(phone::GAP),
            ..default()
        };
    }
    Node {
        position_type: PositionType::Absolute,
        // The shelf's own row: its bottom padding up from the shelf's
        // bottom, which is the hand zone's height less the shelf's.
        bottom: px(hand::HAND_ZONE_H - hand::LEDGE_H + LEDGE_PAD_Y),
        right: px(EDGE + controls.icon() + TRAY_GAP),
        height: px(BUTTON_H),
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(TRAY_GAP),
        ..default()
    }
}

/// The middle of the zones button, in the coordinates a sheet is placed in.
///
/// This is where the dialog goes when it is put away and where it comes back
/// from — see `hud::tray::reveal_tray`. It is derived from [`root_node`]'s
/// own numbers rather than stated again, because the two have to agree about
/// one point on the screen and a second copy of the burger's width is
/// exactly how they would stop agreeing.
///
/// The band is the rectangle `hud::band_of` returns: the window, less
/// [`EDGE`] at the top and the hand zone at the bottom. So the button is
/// measured **down from the band's bottom edge**, which is the same edge the
/// shelf's lip stands on: the shelf's top padding (the lip in it) and half a
/// button. Horizontally the band *is* the window, so the button's centre is
/// its own inset from the right, past the burger.
///
/// It is the button's middle and not the row's, because the row holds two
/// buttons and the sheet belongs to this one. The zones are the row's right
/// end, which is what lets this count from the burger; the log's scroll
/// stands to their left for that reason.
///
/// The one place it is wrong is a window too short for `Placement::MIN_H`,
/// where `band_of` clamps the height it returns and the band no longer ends
/// where the shelf does. The endpoint is then a few pixels out — it is where
/// a movement *aims*, not where anything is drawn, so a short window costs a
/// slightly crooked flight and nothing else.
pub(in crate::hud) fn zones_button_centre(band: (f32, f32), controls: Controls) -> Vec2 {
    if controls.phone {
        // Second in the column, under the menu.
        return Vec2::new(
            band.0 - phone::EDGE - controls.hit / 2.0,
            phone::TOP - EDGE + 1.5 * controls.hit + phone::GAP,
        );
    }
    Vec2::new(
        band.0 - EDGE - TRAY_GAP - 1.5 * controls.icon(),
        band.1 + LEDGE_PAD_Y + BUTTON_H / 2.0,
    )
}

/// Spawns the strip, once, beside the shelf.
pub(in crate::hud) fn spawn_tray_strip(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            TrayStrip,
            root_node(Controls::default()),
            ZIndex(Z_TRAY),
            // Unlike the drawer's root this node is exactly as wide as what
            // is in it, so it could answer the pointer without stealing
            // anything — but it is still ignored, because the *button* is the
            // control and a press on the strip's padding is a press on
            // nothing. The button below is pickable in its own right.
            Pickable::IGNORE,
        ))
        .id()
}

/// Fills the strip, or redraws it when what its buttons say has changed.
///
/// Runs on [`StripRevision`] rather than on every frame for the reason every
/// retained node here does: the children are despawned and rebuilt, and
/// rebuilding them under the pointer would take the hover with it on each
/// frame.
#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::type_complexity
)] // door by door
pub fn sync_tray_strip(
    mut commands: Commands,
    duel: Res<Duel>,
    fonts: Res<UiFonts>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    mut revision: ResMut<StripRevision>,
    strip: Query<(Entity, Option<&Children>), With<TrayStrip>>,
    switches: Query<(), With<super::switches::SwitchPair>>,
    chat_news: Option<Res<crate::outside::ChatNews>>,
    texts: Option<Res<crate::cardtext::CardTexts>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    (windows, ui, input, layout): (
        Query<&Window>,
        Option<Res<UiScale>>,
        Option<Res<crate::shellkit::InputClass>>,
        Option<Res<LedgeLayout>>,
    ),
    mut keys: Local<Keys>,
) {
    let Ok((strip, kids)) = strip.single() else {
        // No strip yet — the overlay has not built its root. Nothing of ours
        // can be standing, so the gate is left untouched and the next frame
        // that has one builds on it.
        return;
    };
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let chat = chat_news
        .as_deref()
        .filter(|news| news.door)
        .map(|news| (news.lit, news.unread, news.urgent));
    let controls = Controls::of(&duel, input.as_deref(), ui.as_deref());
    let rebound = keys.read(prefs.as_ref(), controls);
    let window_w = super::sync::window_w(&windows, ui.as_deref());
    let built = Doors::of(&duel, chat_news.as_deref())
        .sized(controls, window_w)
        .built;
    let free = duel.browser.may_be_put_away();
    let next = StripRevision {
        open: duel.browser.is_open(),
        free,
        log: duel.log_open,
        tower: crate::hud::tower::available(&duel).then_some(duel.tower_inventory),
        ai_heard: duel.ai_log_heard,
        ai_log: duel.ai_log_open,
        chat,
        held_at: duel.board.as_ref().filter(|_| !free).map(|board| board.seq),
        built,
        finger: controls.gestures,
        menu: (built.phone && duel.ending().is_none()).then_some(duel.game_menu),
        skips: built.phone && layout.is_some_and(|layout| layout.skips),
        lang: Some(lang),
    };
    // The counter alone is not enough, and the reason is the same one
    // `sync_tray`'s `drawn` records: the overlay can take this node away and
    // spawn a fresh one — a game that ends, a root rebuilt — and a counter
    // that still described the old strip would leave the new one empty until
    // something about the browser happened to change. The world is asked
    // instead of a third field being kept in step with it.
    let doors = || {
        kids.into_iter()
            .flatten()
            .filter(|kid| !switches.contains(**kid))
    };
    if *revision == next && !rebound && doors().next().is_some() {
        return;
    }
    // Every time, and not only when the width changed: a new table's strip is
    // spawned for a pointer while the revision is still the last table's.
    commands
        .entity(strip)
        .entry::<Node>()
        .and_modify(move |mut node| {
            let want = root_node(built);
            if *node != want {
                *node = want;
            }
        });
    *revision = next;
    for door in doors() {
        commands.entity(*door).try_despawn();
    }
    // The log's scroll first, so the zones stay the strip's right end: the
    // sheet is put away into that button, and `zones_button_centre` counts
    // it from the right margin. The AI log's door, when it stands, goes
    // left of the scroll.
    let mut doors = Vec::with_capacity(6);
    // A phone keeps what a turn needs in sight; the rest is in its menu.
    let all = !built.phone;
    if next.skips {
        doors.push(super::skip::spawn(&mut commands, &fonts, lang, built));
    }
    if next.ai_heard && all {
        doors.push(ai_log_button(&mut commands, &fonts, next, lang));
    }
    if let Some(news) = next.chat.filter(|_| all) {
        let key = keys.chat.as_deref();
        doors.push(chat_button(&mut commands, &fonts, built, news, lang, key));
    }
    if let Some(open) = next.tower {
        let look = (built, open);
        let button = tower_button(&mut commands, &fonts, look, lang, keys.tower.as_deref());
        if let Some(object) = duel.ability_menu
            && crate::hud::tower::can_use(&duel, object)
        {
            commands
                .entity(button)
                .insert(crate::hud::sheet::AbilityAnchor(object));
        }
        doors.push(button);
    }
    if all {
        // Nothing a question asks lives in the log, so its door is never held.
        doors.push(panel_button(
            &mut commands,
            &fonts,
            (built, next.log),
            glyph::LOG,
            icons::tip(
                lang,
                Phrase::GameLogTitle.text(lang),
                keys.log.as_deref(),
                Phrase::ShelfTipLog.text(lang),
            ),
            MenuAction::ToggleLog,
        ));
    }
    let held_by = (!next.free).then(|| {
        let none = crate::cardtext::CardTexts::default();
        duel.headline(lang, texts.as_deref().unwrap_or(&none))
            .unwrap_or_default()
    });
    doors.push(zone_button(
        &mut commands,
        &fonts,
        (built, next.open),
        held_by.as_deref(),
        lang,
        keys.zones.as_deref(),
    ));
    if let Some(open) = next.menu {
        let burger = super::menu::burger(&mut commands, &fonts, lang, built, open);
        // The chat's door is in there, and says out here that it has news.
        if let Some((_, count @ 1.., urgent)) = next.chat {
            let badge = unread_badge(&mut commands, &fonts, count, urgent);
            commands.entity(burger).add_child(badge);
        }
        doors.push(burger);
        // From the head down: the menu, the zones, the log and the rest.
        doors.reverse();
    }
    if built.phone {
        // Over the standing orders, which stand on through this.
        commands.entity(strip).insert_children(0, &doors);
    } else {
        crate::hud::add_children_if_alive(&mut commands, strip, &doors);
    }
}

/// The keys of the doors that have one, as the player bound them.
#[derive(Default, PartialEq, Debug)]
pub struct Keys {
    finger: bool,
    log: Option<String>,
    zones: Option<String>,
    tower: Option<String>,
    chat: Option<String>,
}

impl Keys {
    fn of(prefs: Option<&crate::prefs::Prefs>, controls: Controls) -> Self {
        let key = |action| icons::key(prefs, controls, action);
        Self {
            finger: controls.gestures,
            log: key(Action::ToggleLog),
            zones: key(Action::ToggleBrowser),
            tower: key(Action::ToggleTowerItems),
            chat: key(Action::ChatOpen),
        }
    }

    /// Reads the keymap where it may have changed, and not on every frame.
    /// Says whether a door's key is another one now.
    fn read(&mut self, prefs: Option<&Res<crate::prefs::Prefs>>, controls: Controls) -> bool {
        if prefs.is_some_and(|prefs| !prefs.is_changed()) && self.finger == controls.gestures {
            return false;
        }
        let now = Self::of(prefs.map(|prefs| &**prefs), controls);
        let rebound = *self != now;
        *self = now;
        rebound
    }
}

/// The AI log's door: what an AI seat's mind said (debug builds only).
fn ai_log_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    next: StripRevision,
    lang: Lang,
) -> Entity {
    let name = format!(
        "{} · {}",
        Phrase::RoomAi.text(lang),
        Phrase::GameLogTitle.text(lang)
    );
    panel_button(
        commands,
        fonts,
        (next.built, next.ai_log),
        glyph::HOUSE,
        icons::tip(lang, &name, None, Phrase::ShelfTipAiLog.text(lang)),
        MenuAction::ToggleAiLog,
    )
}

/// The door to the gear of a Tower run.
fn tower_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    look: (Controls, bool),
    lang: Lang,
    key: Option<&str>,
) -> Entity {
    let name = Phrase::EchoesRunTableItems.text(lang);
    let says = Phrase::ActToggleTowerItems.text(lang);
    let words = icons::tip(lang, name, key, says);
    let action = MenuAction::ToggleTowerItems;
    panel_button(commands, fonts, look, glyph::DIAMOND, words, action)
}

/// The chat's door: whether its window is up, how much is unread, and whether
/// a whisper or a mention is among it. Never held.
fn chat_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    built: Controls,
    (open, count, urgent): (bool, u32, bool),
    lang: Lang,
    key: Option<&str>,
) -> Entity {
    let button = panel_button(
        commands,
        fonts,
        (built, open),
        glyph::CHAT,
        chat_words(lang, count, key),
        MenuAction::ToggleChat,
    );
    if count > 0 {
        let badge = unread_badge(commands, fonts, count, urgent);
        commands.entity(button).add_child(badge);
    }
    button
}

/// What the chat's door is called: with its unread count while it has one.
fn chat_words(
    lang: Lang,
    count: u32,
    key: Option<&str>,
) -> (crate::hud::Hint, bevy::a11y::AccessibilityNode) {
    use baylee_client_core::social::ChatPhrase;
    let name = if count > 0 {
        ChatPhrase::ChatDoor.fill(lang, &[&count.to_string()])
    } else {
        ChatPhrase::ChatTitle.text(lang).to_string()
    };
    icons::tip(lang, &name, key, Phrase::ShelfTipChat.text(lang))
}

/// The unread count at the top-right corner of the chat's door (the beta.8
/// chat window design §4.1), outside it, as the card's count badge stands;
/// rose while a whisper or a mention is among them.
fn unread_badge(commands: &mut Commands, fonts: &UiFonts, count: u32, urgent: bool) -> Entity {
    let text = if count > 99 {
        "99+".to_string()
    } else {
        count.to_string()
    };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(-7),
                right: px(-7),
                min_width: px(14),
                height: px(14),
                padding: UiRect::horizontal(px(3)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(7)),
                ..default()
            },
            BackgroundColor(if urgent {
                crate::chatglass::WHISPER_INK
            } else {
                palette::CANDLE
            }),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.42),
                px(0.0),
                px(1.5),
                px(0.0),
                px(4.0),
            ),
            Pickable::IGNORE,
            children![(
                Text::new(text),
                tf(fonts, 8.5),
                TextColor(palette::DIALOG),
                Pickable::IGNORE,
            )],
        ))
        .id()
}

/// A door to a panel: the game log's scroll (#262), the Tower's gear, the AI
/// log, the chat's two speech bubbles. `open` lights its ground the way the
/// zones button's is lit while the sheet is up.
fn panel_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    (controls, open): (Controls, bool),
    mark: char,
    words: (crate::hud::Hint, bevy::a11y::AccessibilityNode),
    action: MenuAction,
) -> Entity {
    let button = icons::icon_button(commands, fonts, controls, mark, Look::door(open));
    commands
        .entity(button)
        .insert((words, MenuButton { action }));
    button
}

/// The zone dialog's door, at the strip's right end.
///
/// Its icon is an archive box rather than the layer-group the seat bars draw
/// for a library, which would be the obvious picture of "the piles" and is
/// taken. What the dialog shows is the cards a game has put *away* —
/// graveyards, exile, the command zone, the stack — so the box is not a
/// second-best: it is the more exact of the two.
///
/// `open` turns it, a question that needs the dialog holds it. A held button
/// loses its [`Feel`] and its `Button`, which is the same answer the unlit
/// Confirm on the shelf gives: it is visibly there, visibly not now, and it
/// does not light under the pointer to promise otherwise. Its tooltip says
/// which question that is.
fn zone_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    (controls, open): (Controls, bool),
    held_by: Option<&str>,
    lang: Lang,
    key: Option<&str>,
) -> Entity {
    let look = if held_by.is_some() {
        Look::Held
    } else {
        Look::door(open)
    };
    let button = icons::icon_button(commands, fonts, controls, glyph::ZONES, look);
    let name = Phrase::ShelfZones.text(lang);
    if let Some(question) = held_by {
        let says = Phrase::ShelfTipZonesHeld.fill(lang, &[question]);
        let (hint, mut spoken) = icons::tip(lang, name, None, &says);
        spoken.set_disabled();
        commands.entity(button).insert((hint, spoken));
    } else {
        let says = Phrase::ShelfTipZones.text(lang);
        commands
            .entity(button)
            .insert((TrayZones, icons::tip(lang, name, key, says)));
    }
    button
}

/// On a phone the open hand lifts the bar over the lowest of the doors, and
/// the sender stands there: a door the bar reaches is put away until the hand
/// sinks.
pub fn doors_clear_the_bar(
    duel: Res<Duel>,
    (input, ui): (
        Option<Res<crate::shellkit::InputClass>>,
        Option<Res<UiScale>>,
    ),
    windows: Query<&Window>,
    strip: Query<Entity, With<TrayStrip>>,
    inside: Query<&Children>,
    mut doors: Query<
        (&ComputedNode, &UiGlobalTransform, &mut Visibility),
        With<crate::ui_button::UiButton>,
    >,
) {
    let phone = Controls::of(&duel, input.as_deref(), ui.as_deref()).phone;
    let Some(space) = crate::hud::scale::window_space(&windows, ui.as_deref()) else {
        return;
    };
    let line = crate::hud::hand_drawer::bar_top(space.y, &duel);
    for door in strip
        .iter()
        .flat_map(|strip| inside.iter_descendants(strip))
    {
        let Ok((node, place, mut shown)) = doors.get_mut(door) else {
            continue;
        };
        let low = (place.translation.y + node.size().y * 0.5) * node.inverse_scale_factor;
        shown.set_if_neq(if phone && low > line + 1.0 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The strip is over the sheet and under the preview, and both halves
    /// are the assertion.
    ///
    /// A bound on one side only would pass with the strip at `Z_PREVIEW` and
    /// standing over a card's own description, which is the drawing this
    /// ladder exists to order.
    #[test]
    fn the_tray_stands_over_the_sheet_it_puts_away_and_under_the_preview() {
        const {
            assert!(
                Z_TRAY > Z_SHEET,
                "a maximised sheet covers the button the owner asked to always see"
            );
            assert!(
                Z_TRAY < Z_PREVIEW,
                "the strip stands over the description of whatever is under the pointer"
            );
        }
    }

    /// *"put them left from the menu button at the right side (sticked to
    /// right) into the actions bar"* (the owner, 25.09.2026), as the three
    /// things it says: in the bar's own row, against the burger, and the
    /// burger's size.
    #[test]
    fn the_doors_stand_in_the_bar_directly_left_of_the_burger() {
        let node = root_node(Controls::default());
        let (Val::Px(bottom), Val::Px(h)) = (node.bottom, node.height) else {
            panic!("the row is placed in pixels or this test reads nothing");
        };
        // Inside the shelf: its bottom over the shelf's bottom and its top
        // under the shelf's lip, which is where every answer on it stands.
        let shelf_bottom = hand::HAND_ZONE_H - hand::LEDGE_H;
        assert!(
            bottom >= shelf_bottom && bottom + h <= hand::HAND_ZONE_H - LIP,
            "the row runs {bottom}..{} against a shelf of {shelf_bottom}..{}",
            bottom + h,
            hand::HAND_ZONE_H
        );
        assert_eq!(
            node.bottom,
            px(hand::HAND_ZONE_H - hand::LEDGE_H + LEDGE_PAD_Y),
            "the doors are not on the shelf's own row"
        );
        // Against the burger, one gap from it, and not against the margin
        // where the burger is.
        assert_eq!(
            node.right,
            px(EDGE + menu::BURGER + TRAY_GAP),
            "the doors are not beside the burger"
        );
        assert_eq!(node.left, Val::Auto, "a left edge would stretch it wide");
        assert_eq!(
            px(icons::ICON),
            px(menu::BURGER),
            "three doors of two sizes are not a set"
        );
        assert_eq!(
            node.height,
            px(icons::ICON),
            "the row is its buttons and nothing round them"
        );
    }

    /// A held button is quieter than a free one, in that direction.
    ///
    /// The bound is one-sided on purpose and the side is the whole point: two
    /// inks that merely *differ* is what shipped, with the held one brighter.
    /// Relative luminance rather than the sRGB triple, because that is what
    /// "quieter" means to an eye and the three channels do not move together.
    #[test]
    fn a_held_button_is_quieter_than_one_that_can_be_pressed() {
        fn luminance(color: Color) -> f32 {
            let c = color.to_linear();
            0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue
        }
        let free = luminance(Look::Quiet.ink());
        let held = luminance(Look::Held.ink());
        assert!(
            held < free,
            "the button a question is holding draws at {held} against {free} \
             for one that can be pressed, so the dead control is the louder"
        );
    }

    /// A question owning the sheet holds the button, and a held button is not
    /// a `Button` at all — so a click cannot reach the handler that would
    /// have to refuse it.
    #[test]
    fn a_held_button_is_not_a_control() {
        let mut app = App::new();
        let fonts = UiFonts {
            text: Handle::default(),
            medium: Handle::default(),
            bold: Handle::default(),
            italic: Handle::default(),
            medium_italic: Handle::default(),
            serif: Handle::default(),
            serif_italic: Handle::default(),
            icons: Handle::default(),
            mana: Handle::default(),
            signs: Handle::default(),
        };
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let (held, free) = {
            let mut commands = Commands::new(&mut queue, app.world());
            (
                zone_button(
                    &mut commands,
                    &fonts,
                    (Controls::default(), true),
                    Some("Choose a card"),
                    Lang::En,
                    Some("G"),
                ),
                zone_button(
                    &mut commands,
                    &fonts,
                    (Controls::default(), true),
                    None,
                    Lang::En,
                    Some("G"),
                ),
            )
        };
        queue.apply(app.world_mut());
        let says = |button| {
            let hint = app.world().get::<crate::hud::Hint>(button);
            hint.expect("every door says what it is").0.clone()
        };
        assert!(
            says(held).contains("Choose a card"),
            "a held door says which question holds it: {}",
            says(held)
        );
        let first = |button| says(button).lines().next().map(str::to_owned);
        assert_eq!(first(free).as_deref(), Some("Zones (G)"));
        assert_eq!(
            first(held).as_deref(),
            Some("Zones"),
            "a key that does nothing now is not named"
        );
        assert!(
            app.world()
                .get::<crate::ui_button::UiButton>(held)
                .is_none(),
            "a held tray button still answers the pointer"
        );
        assert!(
            app.world()
                .get::<crate::ui_button::UiButton>(free)
                .is_some(),
            "a free tray button answers nothing"
        );
        assert!(
            app.world().get::<TrayZones>(held).is_none(),
            "a held button carries the marker the click handler looks for"
        );
    }

    /// The log's scroll stands left of the zones (#262), so the zones stay
    /// the strip's right end: that is the button the sheet is put away into,
    /// and [`zones_button_centre`] counts it from the right margin.
    #[test]
    fn the_log_s_door_stands_left_of_the_zones() {
        let mut app = App::new();
        app.insert_resource(Duel::default())
            .insert_resource(UiFonts {
                text: Handle::default(),
                medium: Handle::default(),
                bold: Handle::default(),
                italic: Handle::default(),
                medium_italic: Handle::default(),
                serif: Handle::default(),
                serif_italic: Handle::default(),
                icons: Handle::default(),
                mana: Handle::default(),
                signs: Handle::default(),
            })
            .init_resource::<StripRevision>()
            .add_systems(Update, sync_tray_strip);
        let strip = app
            .world_mut()
            .spawn((TrayStrip, root_node(Controls::default())))
            .id();
        app.update();
        let kids: Vec<Entity> = app
            .world()
            .get::<Children>(strip)
            .expect("the strip was filled")
            .iter()
            .collect();
        assert_eq!(
            kids.len(),
            2,
            "the strip holds the log's door and the zones"
        );
        assert!(
            app.world()
                .get::<MenuButton>(kids[0])
                .is_some_and(|b| b.action == MenuAction::ToggleLog),
            "the first button is not the log's"
        );
        assert!(
            app.world().get::<TrayZones>(kids[1]).is_some(),
            "the zones are not the strip's right end"
        );

        // An AI seat's mind has spoken: its door stands left of the
        // scroll, and the zones are still the right end.
        app.world_mut().resource_mut::<Duel>().ai_log_heard = true;
        app.update();
        let kids: Vec<Entity> = app
            .world()
            .get::<Children>(strip)
            .expect("the strip was filled")
            .iter()
            .collect();
        let actions: Vec<Option<MenuAction>> = kids
            .iter()
            .map(|kid| app.world().get::<MenuButton>(*kid).map(|b| b.action))
            .collect();
        assert_eq!(
            actions[..2],
            [Some(MenuAction::ToggleAiLog), Some(MenuAction::ToggleLog)],
            "the AI log's door, then the log's"
        );
        assert!(
            app.world().get::<TrayZones>(kids[2]).is_some(),
            "the zones are not the strip's right end"
        );
    }

    /// The point the sheet flies to is the point the button is drawn at.
    ///
    /// Two numbers agreeing about one place on the screen, arrived at from
    /// two directions: [`root_node`] lays the strip out for `bevy_ui` and
    /// [`zones_button_centre`] computes where that puts the button, and
    /// nothing in a running client would ever notice them disagreeing — a
    /// sheet aimed twenty pixels past the button still reads as a sheet going
    /// away. So the layout is read back out of the `Node` rather than
    /// restated, which is what makes this a measurement and not a copy.
    #[test]
    fn the_sheet_is_aimed_at_the_button_the_layout_actually_draws() {
        /// The band a `1200 x 800` window leaves, which is `hud::band_of`'s
        /// own arithmetic and is written out here rather than called: the
        /// function takes a `Query<&Window>` and this test has no world.
        const BAND: (f32, f32) = (1200.0, 800.0 - EDGE - hand::HAND_ZONE_H);

        let node = root_node(Controls::default());
        let Val::Px(right) = node.right else {
            panic!("the strip is placed in pixels or this test reads nothing");
        };
        let Val::Px(bottom) = node.bottom else {
            panic!("the strip is placed in pixels or this test reads nothing");
        };
        let Val::Px(height) = node.height else {
            panic!("the strip is placed in pixels or this test reads nothing");
        };

        // Where the layout puts the button, from the window's own edges: the
        // zones are the row's right end.
        let want_x = BAND.0 - right - icons::ICON / 2.0;
        // `bottom` is measured up from the window's bottom edge and the band
        // stops `hand::HAND_ZONE_H` above it, so the row's own top is this
        // far below the band's bottom, down in the shelf.
        let row_top = BAND.1 + (hand::HAND_ZONE_H - bottom) - height;
        let want_y = row_top + height / 2.0;

        let got = zones_button_centre(BAND, Controls::default());
        assert!(
            (got.x - want_x).abs() < 0.01 && (got.y - want_y).abs() < 0.01,
            "the flight is aimed at {got:?}, the button is drawn at \
             ({want_x}, {want_y})"
        );

        // And the counter-test, which is what says the agreement above is
        // about this row and not about two constants that happen to be
        // zero: the button is on the shelf, under the band's bottom-right
        // corner, and not at the origin a defaulted `Vec2` would give.
        assert!(
            got.x > BAND.0 * 0.9 && got.y > BAND.1 && got.y < BAND.1 + hand::LEDGE_H,
            "the doors are on the shelf's right end and this is {got:?} under a {BAND:?} band"
        );
    }
}
