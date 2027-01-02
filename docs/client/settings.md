# Changing how Baylee plays and looks

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Preferences, device settings and account controls. **Normative.** **For** players and settings developers.

**In short.** Check which settings travel with you. A device can keep its own display choices. Only an explicit defaults migration may reset an existing choice.

## Settings, and what belongs to whom

Two stores, split on one question: is this about the *player* or about *this
screen*?

`baylee_client_core::prefs::Preferences` is the player's — the keymap, the
phase rail, and the `AutoRules` switches. It follows the account, and accounts
are at Baylee Central: the client keeps it there, so these settings can be
changed as soon as Central has signed the player in, before any gateway is
chosen (`LobbyState::signed_in`). A gateway without Central keeps it for the
accounts that sign in there (`docs/protocol/preferences.md` §"Client preferences
(/settings)"). Either holds an opaque blob, because knowing what a keymap is
would mean linking the client's brain. `crate::prefs::Prefs` holds it, and
every change goes through `Prefs::edit`, a borrow that marks the value dirty
when it is dropped — a `pub` field would let one caller forget, and the
symptom would be a setting that survives until the next restart and then
silently reverts. Writes are debounced, so dragging a slider costs one request
rather than twenty. One still waiting when the client is closed or leaves a
phone's screen goes out in that frame (`leaving::on_leaving`).

## Applying defaults once

Use `RailPreset::Standard` and `AutoRules::default` for a fresh account.
`Preferences::defaults_epoch` is the mark, stored
with the account, and `Preferences::adopt_defaults` brings an account below
`DEFAULTS_EPOCH` to it: the stops and the `AutoRules` go back to a fresh
account's, the mark is written, and nothing else moves. It is keyed to that
number and not to the client's version, so it happens once per account, not
once per device or per update. `Prefs` calls it wherever a copy becomes the
truth (this machine's file at start, the gateway's answer, Central's restore)
and, where it changed something, writes the account at once; a device that
finds the mark leaves the player's rail alone, and a client from before the
mark carries it through as a key it does not know.

The rail on that screen has four **presets** above it (`RailPreset`), and they
are buttons rather than a mode: a preset writes twenty-four buttons and then
has nothing more to do with them. Its chip is drawn lit only while the rail
still matches, so the first correction by hand puts every chip out and none
goes on claiming a rail the player has since edited. Which rows
`Competitive` keeps as stops is a rules question rather than a taste one — see
`docs/keyboard-map/turn.md` §Automation for why a declaration step can never
be one of the skipped ones.

**A button has three orders** (`RailStop`, report 01a23872): skip
(dim), stop (lit), and a hard stop (red), which holds even while the client is
skipping ahead for the player. Every press of a rail button, on the table, by
keyboard or on this page, goes through `PhaseOrders::toggle` and moves it on:
skip, stop, hard stop, skip. In `automation::auto_answer` a hard stop takes the
autopilot (`Tab`, `⇧Tab`, "Skip turn", the declined attack included) and
`skip_opponent_turns` off that window, except in the window the autopilot was
pressed in (`AutoPilot::pressed_in`): that press was the answer to it. One
answer still outranks it, `pass_when_nothing_to_do` on a window with nothing
to answer with, and it cannot reach an `F6`/`F7` hold, which the engine keeps
without asking. The table washes its tile and
bar in `palette::DANGER` instead of `SEAT_STOP`, and this page rims its chip
red (`controls::hard_chip`). The pair is stored beside `skip` as `hard`, read
only where `skip` is off and left out of a blob that has none: a client from
before it reads a hard stop as a stop, and drops it when it saves the
account's preferences, after which it is a stop.

## Passes and stops

**The shelf's two pass switches** ([the two switches](../keyboard-map/turn.md#the-shelfs-two-switches)). *Auto-pass turns* (`skip_opponent_turns`, the
row above on this page) and *Auto-pass stack* (`AutoRules::pass_stack`,
appended last to the stored blob, so a client from before reads it as off and
drops it when it saves, as with `hard`) stand at the shelf's right end, left
of the doors and parted from them by a wider gap, for as long as this player
has a seat in a live game (`switches::stand`). Do not move them when a question arrives. A button under
the pointer must not turn into Skip turn (`hud/ledge/switches.rs`, `SwitchPair` in the
tray's strip). The pair outlives every rebuild around it, and
`sync_switches` writes a state changed here, on this page or by a key into
the standing button. `press_switches` runs before `run_autopilot` on the same
frame, so off is off for the question of that very frame. A mouse is answered
on its press; a finger on its release, because a hold asks for the tooltip,
and what a finger rests on passes nothing meanwhile (`switches::Resting`). A
press on them leaves an open sheet or cast chooser open.
`automation::auto_answer` passes for them only
`Pending::Priority`, above the opposing-stack guard and below the payment
and run-item ones; every decision is still asked
(`automation::shelf_switches`). The hidden Traitor's third switch
overrides both for a window with a reveal. Its state lives in `Duel`.

**A fresh account starts with three red steps** (for
0.3.4): its own two main phases and an opponent's end step
(`automation::STANDARD_HARD`, part of `RailPreset::Standard`, so the default
still lights that chip). Only as the start: a blob without `hard` reads back
with none (`#[serde(default)]` on the field, not the struct's default), so a
rail a player has stored, every rail from before and every one whose red
steps were put out, keeps its own (`the_default_red_steps_never_reach_a_stored_rail`).
An account still below `DEFAULTS_EPOCH` takes the whole default, red steps
included, as it always did; the epoch was not raised.

`settings::ClientSettings` is the screen's: preview size, interface language,
the text-view latch, and the gateway address. Those are properties of a
device, and putting them in the account would mean a phone and a desktop
fighting over one number.

A client that is *not* signed in still has all of it — an offline duel
against the house AI is played with the same keys — kept in the same local
file or `localStorage` as the client settings. Signing in replaces the local
copy with the account's, which is the only ordering that does not quietly
upload one machine's defaults over a player's real bindings.

The screen itself is `settingsui/`, drawn over the lobby rather than beside
it: coming back has to land exactly where the player left, including halfway
through a deck. Its shape is §"The settings screen's ten sections" below.
`SettingsPane` is an enum rather than a flag plus an
`Option<Action>`, because "waiting for a key while closed" is not a state —
and a pair of fields would let it happen, with the symptom that the next key
pressed anywhere rebinds something.

Rebinding takes every key while a row is armed, including the ones that mean
something everywhere else: a player who wants `Esc` on some other action has
to be able to press it. Escape backs out, backspace unbinds, and unbinding is
a real answer because a pointer still reaches everything.

An unbound action is a row with no chords, and that difference is what lets a
new action reach players who saved their keys before it existed. A stored map
replaces the standard one whole, so `⇧E` (take a whole merged card, #210) was
dead on the first machine it was tried on: that machine's keymap had been
saved a week earlier and had no row for it. `Keymap::migrated` now gives each
*missing* row its standard chords, keeping only the ones no row in the map
already holds. An empty row is the player's decision and stays empty, and no
key the player bound is taken or shadowed.

In the Language models section, on a desktop only, is the language-model
seat's panel (`seatpanel.rs`, `docs/llm-seat.md` §"The settings panel"): the
profiles as a list, one row each, and a profile's fields on its sheet. What it edits is
neither the account's nor the screen's: `llm-seat.json` belongs to the machine
the seat bridge runs on, so it is in neither store, never leaves the machine,
and is written only through `llmseat::store::save`. Its boxes type like the
lobby's (the caret, `Tab`, `Enter` saves, `Escape` puts the caret away). Its
one box for a key is sealed (`ui::Masked::sealed`): what is typed or pasted
into it is drawn only as dots and it has no eye, `Keep` hands it to
`baylee-seat key set` on that child's stdin, off the frame
(`seatbin::KeyRunner`), and empties it, and the panel never holds a kept key
to show back (`docs/llm-seat.md` §"Where a key is kept"). A key typed into
any other box is refused there. In a test no key job runs: the panel is
answered that there is no store.

### The settings screen's ten sections

What decides is pure and tested in client-core: `settings_map` names the
eleven sections, every row with its section, its storage (`Scope`: this
device, your account, this machine; the panel's head says it once, and a row
has a tag only where it is kept elsewhere) and the
builds it is drawn on (`Builds`: no Updates in a browser or on a phone,
no VSync, frame limits or display mode in a browser), and the search over the rows' words in either language
(umlauts folded). A row without a mechanism is not drawn (principle 5).

The screen is a sidebar (Wide, Vast; 180 px on a phone, which keeps the
list and three rows in view at 844 × 390) or a chip row (Narrow, Compact)
of sections with the search at its top. The sidebar separates play and
appearance from account and services. Each section has an icon and a
panel with its title, scope badge,
**Reset this section** (Graphics, Audio, Notifications, Calls, Display, Controls, Gameplay; asks in the confirmation modal first, and stays disabled when no row in the section is editable),
the rows in a scroll, and the save line. It is readable before sign-in;
the account's rows then say "sign in to change". The nav is one stop
walked with the arrows, letters typed there are type-ahead; focus
walking onto a section shows it. `settingsui/keys.rs` holds its
`TabOrder` and the systems that read controls back (the search field,
the sliders, the display trial, the copies).
A slider stands beside its row's words, 440 px wide in every row, and has a
line of its own only under 760 px of width; the sound page stands in
1920 × 1080 without scrolling (`the_sound_page_fits_a_full_hd_window`).

Graphics and Audio bind to `client-core::graphics` and `audiomix` in
`ClientSettings` — the one model `quality.rs` applies, never a copy. A
preset writes device rows only (`a_preset_never_writes_an_account_field`)
and *Custom* is derived, never stored. Display mode changes run a 15-s
trial (`quality::DisplayTrial`): Keep, or the old mode comes back. The
backdrop's share scales the painting behind the panels (Plain draws
none). A settings file from before the backdrop takes its preset's.

## Sound and in-game settings

**Mute all audio** is a persistent device switch. It silences playing
music and sound effects while preserving their levels. A background-only
mute and the turn cue keep their own controls. The desktop login's power
button and the gateway and lobby account menus can quit Baylee, and an
active account can sign out through the same account menu.
*Frame rate at rest* (Bildrate in Ruhe, 30 · 60; Low and Medium 30, High
and Ultra 60) is what a table eases to after the last input and the last
thing the game did, on a phone after three seconds, on a desktop after two
minutes; at or above the frame limit it does not
ease at all, so 60 under Medium is the table as it paced before the row
(`graphics::RestLimit`, `at_a_rest_rate_of_sixty_the_table_never_eases_down`);
a file from before it takes its preset's, and it is drawn where the frame
limit is. *Table resolution* (Automatic · 100 · 75 · 60 %) is the size the 3D
scene is drawn at; the interface over it always has the window's own
(`graphics::SceneSize`, `scenepass.rs`). Automatic goes by the measured frame
time (`graphics::LoadWindow`): a phone starts at 75, goes to 60 while time is
short and up a step after a calm minute, longer each time it had to come back;
a desktop and a browser stay at 100. A number the player chose is kept. The
adventure is never drawn smaller, has a measurement of its own, and gives up
its edges' samples for FXAA while time is short on a phone or in a browser. Show
frame rate is a corner counter. Controls rebinds the shell's keys.
A chord another live action holds is refused naming
it, nothing written, and the same key again (or *Take it*) moves it
(`a_rebind_conflict_is_refused_with_its_reason_and_then_taken`).

Every press a section draws is a `SettingsPress`; a device row's press is
answered by `SettingsPress::on_device` (written and saved only when it
differs, the redraw asked only then), the screen's own by `on_screen`.
Nothing the screen's systems run every frame may take `&mut` of the
lobby: a changed `LobbyState` is a rebuilt tree, and a tree rebuilt every
frame eats every click and every Tab (it did, once — the display trial's
watcher; `idle_frames_rebuild_nothing`).

The language models' section lists the profiles (name · protocol ·
model; Make default, Duplicate, Remove; Add and the ready-made adapters;
the caps across games; what was spent; Save and Discard). A row opens the
profile's **sheet**, a modal `TabOrder` (`PROFILE_SHEET`): name, model
and its priced suggestions, the key's variable and the sealed key box,
effort; behind **Advanced** the protocol, how it answers, the reply's
limits, the five money fields and the address or command. Advanced opens
by itself where a fault or the caret is, so nothing wrong is hidden. Add,
an adapter and Duplicate open the new profile's sheet; Close and `Esc`
(the second, once the caret has left its box) put it away. A box pressed
or entered with `Enter` takes the keys itself and walks with `Tab`
(`WalkerYields` keeps the kit's walker out of it meanwhile).

Updates (desktop builds) is the updater's own face (`update::controls`):
both switches, Check now, why it does not install, and Move to
Applications where macOS runs a translocated copy — each a stop of the
screen, so `Enter` and `Space` press them. `baylee-tools shell settings`
walks every section at the seven sizes in English and German with the
kit's checks.

**Over a table**: the game menu's *Settings* row
(`MenuAction::Settings` → `Duel::settings_asked`) asks the lobby, which
stands the same screen over the playing table in a root of its own
(`lobby::table_settings`, `OverTable`; the lobby's own tree stays down).
Its root lies over the HUD and under the screen's own popovers
(`tokens::z::POPOVER - 2`), on a scrim the table shows dimly through, so
a graphics knob turned there shows on the table; it is measured as the
report form is (`ShellMetrics::under`), never scaled twice. The table's
controls that stand above that root — the arrangement pill and menu
(`G_SWITCHER`), the peeks, a phone's hand tab — stand down while it
does (`table_settings::covers_the_table`, told to the table as
`outside::OuterKeys::settings_over_table`), or a press through them would
answer the question under the screen; the report corner, the chat window
and the update card stand over it as they stand over the lobby's.
Only what leaves the table where it is is offered (`Section::at_table`:
Graphics, Audio, Notifications, Calls, Display, Controls, Gameplay, Privacy): the account, the
gateway, the language models and the updater stay in the lobby, and
`LobbyState::set_settings_section` refuses them there, from the nav, the
type-ahead or a search result alike. The lobby's clicks, typing, wheel,
focus, the screen's key systems and the header's `carry_out` (Report a
problem, Chat privacy) run for it (`table_settings::lobby_or_over_table`);
the rest of the lobby does not. The kit's walker and activation count it
as the shell's screen (`shellkit::focus::table_open`), so Tab, the arrows
and Enter work it as in the lobby. While it stands the table's keys are
held: the table's `KeyClaims`, the chat's key doors (`/`, `R`,
`Ctrl`/`Cmd`+`Enter`), the replay bar's keys and the preview's resize
chord all stand aside.
`Esc` empties the search, closes a
sheet, then puts it away, taken off the keys before the table could hear
it; a report form or the chat's composer over it
has its `Esc` first. Back does the same. The table being put down
(finished, or left) puts it down with it, and the lobby comes back on its
own screen. A client seated straight into its game has no lobby: the row
is dead there and says so.

### Sharing a game

In Settings › Privacy, **Friends may watch me play** sits beside the
switch for showing a table to friends. Its help says that it includes
ranked duels. Both start on. Central accounts
keep `share_table` and `friend_watch` in their synced preferences. On the
first sign-in after upgrading, the client adopts the values at that gateway.
Local accounts keep the two switches with the gateway's chat settings.
Turning off the second leaves waiting tables alone. With either off,
friends see only “Playing” during a game, and a friend who is watching is
sent away. The host can still close the
table to all spectators. A password always closes it.

The notice that a friend has arrived follows the **My table** level in
Notifications. It makes no sound. Choose Off to hide it. The spectator
count stays visible.

### The account page

Settings › Account is the one place for the player's own account
(`settingsui::account` draws it, `crate::account` is what it stands on); the
account menu's *Your account* leads there. It is offered to whoever is
signed in at the gateway or at Baylee Central (`LobbyState::settings_offered`).

- **Who you are to others**: the disc others see, the handle and *Copy my
  handle*. *Choose picture…* opens the system's file dialog (`filepick`, the
  one way to choose a file, which the deck import uses too); a file dropped on
  the window while the page is open is the same. The picture is then cut on
  the page itself: drag it under the square or move it with the arrow keys
  (Shift: ten times as far), zoom, turn; two discs show it as others will see
  it. Nothing is sent before *Use this picture*, and *Remove picture* asks
  first. An account without a display name has a box for one. Central takes a
  name once and knows no renaming, so the client asks before it sends it, and
  says under a chosen name that it stays.
- **What Central keeps**: the public page's switch, the e-mail address (with
  one that waits for its code, and until when), where the account is signed
  in, and a download: what Central keeps for the account and its address, as a
  file only the player can open. Central asks for a password sign-in of the
  last 30 minutes. The private details and the reports of pictures are in the
  website's file alone, and a button beside it leads there. Only the session
  that asked is *This device*; the website, each browser at a gateway, and,
  after a question that says how many, all of them together are signed out
  here.
- **On the website**: the password, the recovery key, personal details and
  gateways. A client's session must not do these, so a button opens the page.

It is read once when the page opens and again after a change, each part with a
question of its own (`baylee_account::Own`, `Part`):

| Central response | Row and state |
| --- | --- |
| an answer | `Told` — the control |
| `401`, or `404` for the picture's own route | `Website` — a button that opens the website |
| nothing, `403`, `429`, `409`, `5xx` | `Failed` — why, and *Retry* |

An older service can refuse an unsupported request with the same
status as an ended session. When every part is refused, and when a change
is, the client asks whether the session still stands (`check_active`) and says
which of the two it is.

What was read before is drawn while the page is read again, and never after
that failed. A change that Central confirmed is drawn at once; one that got no
answer makes its row *unanswered*, because nobody knows whether it was done.
What Central decided is said here in full: why a picture was not taken, why an
administrator removed one, and until when none is taken. A search in the
settings lies over the page and does not leave it.

Every question gets a reply (`account::desk::Owed`), also when a decoder
panicked or the worker is gone, and a reply for an earlier visit of the page
changes what is known and nothing on the page. Names and addresses from
Central and from other gateways become one plain line of at most 80 characters
(254 for an address), and the list of browsers ends at Central's own 100.

The chosen file is untrusted (`account::photo`, `client-core::picture`): at
most 25 MB are read, only PNG, JPEG and WebP by their first bytes, the claimed
sides (16 to 16,384, at most 64 megapixels) are checked before a pixel is
decoded, and the decoder's memory is bounded. It is decoded, turned and
encoded off the main thread. What is sent is a new PNG of 256 to 512 pixels
made from the pixels alone, so nothing else in the file leaves the device,
the place it was taken included
(`a_photo_is_turned_upright_and_loses_its_metadata`).

`filepick` opens the dialog on the main thread, as macOS asks, and polls it
once a frame. On Linux the desktop portal shows it, without GTK; where no
portal answers, the page says that dropping the file still works. Android
shows its document picker instead ([mobile.md](../mobile/session.md) §"Links and files");
on a phone nothing can be dropped, so no hint speaks of it
(`filepick::takes_drops`). iOS has no dialog yet, so the button leads to the
website. In the browser the page
has no session at Central: it shows the handle and the way to the website.
