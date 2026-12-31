# Moving between screens

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The frame, focus and space shared by the lobby screens. **Normative.** **For** players and interface developers.

**In short.** Use the header to move between pages. Opening a sheet keeps the controls underneath out of reach until you return.

### The shell's own keys

The table's keymap (`Preferences.keymap`) holds `C`, `Tab` and most letters,
so the screens outside a game have a second one, `ShellAction` in
`Preferences.shell_keys` (`client-core/src/shellkeys.rs`). It differs from the table's in three ways: a
chord is bound by the **character** a key produces (`/` is `Shift+7` on a
German keyboard) or by the physical code (digits, arrows, F-keys); `command`
stands for ⌘ on macOS and Ctrl elsewhere, so one account-wide map is right on
both; and a rebind onto a held chord is refused, naming the holder, until a
second request takes it. The map is always written to `/settings`, as the
table's is: the gateway merges per top-level key, so a key left out would
keep a rebind the player has since reset.

`shellkit::keys` resolves every key event against a context stack — text
field, menu, sheet, screen, global, innermost first — that the screen on show
writes (`ShellStack`; the lobby's in `lobby/shortcuts.rs`) and the kit
narrows (a focused kit field, the `?` overlay). A focused field owns every
printable key: only chords that edit no text pass it (`Ctrl/Cmd + = − 0`,
`Ctrl/Cmd+/`, `Ctrl/Cmd+,`, `Ctrl/Cmd+R`, F-keys). At a table the resolver
does not run at all, so the table's keymap is alone. What resolves is a
`ShellFired` message: the kit answers the text size and the overlay, the
lobby the screen moves it has doors for (`1 2 3`, `Ctrl/Cmd+,`, `/`, Refresh,
New deck); the rest resolve and are logged for the packages that build their
screens. Where the lobby types into a field today (the sign-in form, Play's
search box once it has the caret, the builder), bare keys stay text.

Focus is `bevy_input_focus`'s `InputFocus`, moved by the kit's own walker
(`shellkit::focus`), not by `TabNavigationPlugin`, whose window-wide Tab would
fight the table's next-phase key. Every focusable kit control carries a
`Stop` naming its `TabOrder` table and its place there; Tab walks the active
table in that order (a modal table — a sheet, the overlay — while any of its
stops is drawn), arrows walk a composite's items, a pointer press focuses
without the ring, a key shows it (an `Outline` in `ACCENT`, 2 px out, toggled
by colour). The tests walk the same tables the walker does, and fail on a
drawn stop the table does not name or a name nothing draws. `?` or
`Ctrl/Cmd+/` opens the overlay: every shell shortcut with its current key,
searchable, Enter runs the highlighted one, focus goes back to its opener.
`/state.shell` reports the focus, the stack, the overlay, the resolver's
count and the actions it fired; `/key` takes a `"char"` to play a layout.

### One glass for every container

Use the same glass on every container. The Tower keeps its gilded frames.
`shellkit::glass` is
the one place it is decided: smoked glass in three stops lit from the head
(`glass::ground`) and a cut-glass rim, lightest on its upper edge and a shade
darker at its foot (`glass::rim`); `glass::pane` is both
over a transparent fill (a second quad would darken it) with the card's
shadow. The material comes in three densities of the same hues
(`every_density_is_one_glass`):

- **Clear** (α .60 / .54 / .64): a tray over the lobby's painting whose words
  stand on plates of their own (the row of activities, the list of tables).
- **Reading** (α .93 / .90 / .93): every panel, sheet, dialog and window over
  a painting or a scrim: the front door's cards (over its brightest sky), the
  activity tiles, the tables, the hero, the recent games, decks, room, builder,
  replays, settings, the Daily and Weekly and Tower expedition panels, the chat
  window, the chat's sheets. Measured, not chosen: `muted` and the chat's
  soft ink keep 4.5 : 1 over the tavern fire blended in linear light at
  every stop (`the_reading_glass_keeps_quiet_ink_over_the_fire`).
- **Solid** (opaque at all three stops) for menus, popovers, the header's popovers,
  the contacts drawer, the bell's list, the donation sheet and the chat window while it floats,
  where the glass stands over words with nothing dimming them. Sheets and
  dialogs too in a window narrower than the painted lobby (Phone, Compact
  and Narrow): they lie over panels full of words there, and dimmed words
  still shone through (`surfaces::over_a_page`).

**It is glass of two families** (`shellkit::look`; one
look, and the painted tavern wins over the navy panels, the teal and the cool
blue that stood on it). *Tavern* is the shell: walnut grounds, worn brass
edges, a brass primary, a candle's gold for focus and selection, the
parchment's cream for ink (`shellkit::tokens`). *Dusk* is the blue hour of
the advent calendar and of everything over the game table (the hand ledge's drawer, the tower's panel, the chat while it floats
there), which keep the colours they were tuned in (`tokens::dusk`). What
is written on a sheet of the tavern's paper takes `look::PAPER`, dark ink in a
thin frame. A builder asks its kit, `kit.look()`; a screen of the blue hour is given a kit made
`ShellMetrics::at_dusk`, and the systems that repaint a control later (sheen,
focus ring, field edge) read the family off its `look::Kept`. A file that is
always blue imports `tokens::dusk as tokens`. The front door is the
shell's as well, all of it: Baylee's own sign-in, the choice of a gateway and
what is asked at one (sign-in, account, guest, the way in, the terms, its
refusals). `tests/front_warm.rs` walks its states and finds
no colour of the blue hour there, and every word on a card readable over the
brightest stone of the gate behind it.
What stands on its painting (tools, pills, boxes, rows, links) is in
`Look::plate`; the walnut plates hold their floors over white sky
(`the_plates_hold_the_floors`), for which the card there wears the denser
reading glass. Colours that say something are
no family's: danger, gain, mana, rank and `tokens::READY`, the one teal left
in the shell (online, ready, legal, a free seat, won, done), which must be
told from the gold (`ready_is_told_from_gold_and_from_the_accent`). The
contrast floors hold in both, blended in linear light over white: 7 for ink,
4.5 for muted (`the_walnut_holds_the_floors_over_white`).

A surface whose `BackgroundColor` is animated (a hover's `Feel`: tiles,
rows, pills, toasts) keeps a flat fill, since the gradient lies over the
fill and would hide its hover; a card inside a pane stays a flat inset, not
glass on glass. A dialog keeps its own accent rim where it has one (the
donation sheet's rose, the memorial's brass).

A container's head reads the same way too: the glyph on a glowing emblem, the
title bold beside it and a short accent bar under it, as the sign-in and
gateway cards wear it (`parts::title_lockup`), on the tables, the replays and
the ranked page; a head that rewrites its words in place (the ranked page's,
as the account signs in or out) writes the title's own text, which the
lockup returns.

### The shell's header and strips

The lobby, multiplayer list, deck shelf and editor mark their padded
content with `PageBody`. Only this area slides on navigation, within its
gutter, over 160 ms. A rebuilt page continues the current transition.
Headers and modal surfaces keep their own positions. Reduced motion
places the page at its destination immediately.

Every signed-in lobby screen and the builder use the shell's shared header
frame and status controls (`shellkit::header`). The builder replaces the
navigation with its breadcrumb, editable deck name, compact icon actions
(Import, Export, History, Save), save state and overflow menu; the existing
unsaved-draft confirmation and shortcuts still apply. Both headers and the
seated strip use the same subtly translucent animated surface, with no opaque
backing behind it. The lobby adds Play · Decks · Replays. The right end
carries the gateway pill with the gateway name, online players, waiting
tables and running games. The narrow layout keeps the online count. Its
popover separates gateway totals from seats on the current page. Unknown
counts stay distinct from zero. For an administrator of the gateway the
pill opens their page instead (`docs/client-lobby/admin.md`
§"Administration"). In a page it never does, and the popover says that a
gateway is administered from the desktop app.
The other controls are the settings gear, the
bell, and the account pill (`GET /me`'s handle; offline, no account: the
gateway pill's menu is the way back to the gateways). `/me` and the stats
are side questions off the lobby's one-request chain (`http::ask_aside`,
dropped by the gateway epoch, a `401` ends the session). The lobby feed
includes the three totals with its table page. `GET /lobby/stats` supplies
the fallback when the feed is down. The client checks `/info` every five
minutes so an upgrade under a running
client turns into the "Update required" strip. Only the side behind is
named (`gateway_info::Warning::behind`): a client newer than its gateway
is told that its games open once the gateway is updated, never to update
itself. Each answer is written only
when it changes, since a write is a rebuild.

Below it, the seated strip ("Seated at … · 3 of 4 seated · 1 ready",
Return, Leave at a waiting table; "Playing at …", Return alone) stands on
every screen but the room itself (`strips::in_the_room`); on a Phone it
folds into the header as the gold Return pill in the gateway dot's place.
`r` is its Return. What can lie over the room or over the
lobby's first page is one list (`lobby/over.rs`, `OVER`): the key stack reads
from it what takes the keys, the header's tabs put away what the player leaves
behind, and every way back to the table puts away all of it. A new page or
sheet is entered there first; `tests/way_back.rs` goes to every entry and back.
Return is never a dead press: while the lobby waits for an answer it is kept
and carried out right after (`over::go_on`), the builder's question about
unsaved changes is asked on the way, doing something else takes it off again,
and a table that is gone by then is said to be in a passing notice. A chair
this client holds no ticket for is asked for again, and one kept for the next
game (somebody else pressed *Play again* first) is claimed: the button says
*Play again* there. A search or one page
of several keeps the player's own table (`Lobby::narrowed`), and with
it the strip. A waiting room does not outlive a restart of its gateway, and only
its absence from the list tells: missing twice, the second time asked for on
purpose, the ticket goes, whoever sat there is back in the lobby and the same
notice says why. One verdict covers every end of the own table
(`Lobby::own_table`), and one ending has one notice: an administrator's reason
where there is one, else the host's removal, else that the table no longer
exists (`Lobby::say_gone`). The reconnecting strip stands while a feed that was
live is down (`feed::follow_the_feed`), with Retry now. The bell rings for
somebody sitting down at or leaving the player's waiting table and for the
table filling (`strips::table_news`); each ring is a notice (`notices.md`
§"Notices"). The bell's badge sits on its shoulder, so the count never shifts
the other controls. A press opens its list (`header::bell`). Requests,
invitations and updates wait at the top. Below them come today's
conversations with unread lines and the rings of the waiting table,
then earlier ones. Each ring has its mark and age. The bell and the card
use the same timestamp and age (`notices::Stamp`). Incoming chat follows
the service's corrected clock, table events the device clock. Today begins
at local midnight. The bell shows the last visible incoming line where
previews are allowed and keeps the unread count in its own gold pill.
Requests have two square controls on the right of their 56-pixel row.
The rings unread when the list opened are lit and dotted
(`Bell::fresh`, set by `read_all`). The disc and the coloured edge are
the same as on the card in the corner. A press on a line goes to what
it is about and shuts the list. Requests and invitations also have
their two answers here. The list scrolls past 380 px on solid glass.
The shell keeps the open list through page updates. A conversation
keeps its row by what it opens, a ring by its sequence number, even
when two arrive in one second.
When it is empty, the struck-through bell and a hint say what will
appear there.
A `401` lands on the front door with "Signed out
— your session ended · Sign in again", and the builder's draft and pool are
kept for the next sign-in.

### Minimum desktop layout canvas

Desktop UI layout uses at least **1280 × 720 logical pixels**. Below either
edge the complete UI shrinks uniformly by the smaller window-to-canvas ratio;
the other axis keeps its available space. Layout remains responsive above
that floor. Text-size preferences still apply within the canvas. This is a
layout floor, not a hard OS window-size restriction.

The fit is applied centrally through Bevy's `UiScale`; OS DPI, screenshot
resolution and dev-control input coordinates remain unchanged. Shell layout
uses `hud::scale::desktop_space`, table HUD placement uses `space`, and
pointer coordinates are converted at placement/drag boundaries. Dev-control
continues to report and accept logical **window** pixels, including below
the floor and on Retina displays. A phone's shell has its own canvas (`docs/mobile.md`).

Speed is public seat state (`SeatView::speed`, `VIEW_VERSION` 78): zero means
engines have not started and adds no HUD detail. Once started, the seat plate
and player chip show an S and the current speed; their accessible description
says “Speed N/4”, or “Max speed (4/4)” at four, in the selected language.
The agent narrator also names speed and max speed. Speed is not a counter
and does not enter proliferate choices.
