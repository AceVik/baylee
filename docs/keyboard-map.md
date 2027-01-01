# Keys, mouse and controller

[Documentation](README.md) › [Client](client.md)

**What this is.** The default actions and the order in which screens take
them. **For** players and developers changing input.

**In short.** Follow the prompt beside the action. An open field or sheet
gets the first chance to take a key. Check your bindings in Settings.

[Index](keyboard-map/README.md) · [Default keys](keyboard-map/defaults.md) · [Controller](keyboard-map/controllers.md) ·
[Combat and passes](keyboard-map/turn.md) · [Abilities and casts](keyboard-map/spells.md) ·
[Zones](keyboard-map/zones.md) · [Mouse and replay](keyboard-map/mouse.md)

## Reading a binding

The list gives the defaults. The keymap is
`baylee_client_core::prefs::Keymap`, it lives in the account's
[`Preferences`](protocol.md), and the gateway stores it under
`GET`/`PUT /settings` — so a player who rebinds *confirm* at home finds it
rebound at a friend's table. `crates/baylee-client-table/src/keys.rs` is the only
place that knows a stored key name (`"KeyW"`, `"ArrowUp"`) is a Bevy
`KeyCode`; the keymap itself has no renderer type in it and is tested without
a window.

Two consequences worth knowing before changing anything here:

- Names are **physical**, not typed characters. A player who binds the key
  right of `A` finds it right of `A` on a German keyboard too.
- A modifier makes a *different* chord, not an extra one. `W` and `⇧W` are two
  bindings, and the keymap tells them apart — which is why the input handler
  has no `if !shift` guards in it any more.

## Before play

On the login screen, at gateway selection and in the lobby,
`Ctrl`+`Shift`+`H` (Control on macOS) fades out the whole interface to
show the animated background. Repeat the chord or press `Esc` to return.
The shortcut is fixed. Typing and clicking while viewing the scenery leave
the form and its draft alone. Reduced motion skips the fade.

On the lobby's home (`docs/client-lobby/home.md` §"The home") the focus starts
on Play. `Tab` walks Play, Ranked, Adventure, Profile, Tower, Challenges and
then the beam from left to right; a waiting game's tab comes before them all.
The arrows go to the object that lies that way, `↑` from the back row up to
the beam, `←` `→` along it and `↓` back onto the table. `Enter` or `Space`
opens a place, and `Esc` leaves its page for the home. An object that cannot
be entered now keeps its stop, so that its reason can be read; one that is not
offered has none.

On Play's step the focus starts on the deck box. `Tab` walks deck box, packs,
bell, the list of open tables, "All tables" and then the beam. `←` `→` go
between the three things, `↓` into the list and along it, `↑` back and up onto
the beam, and `Home` `End` to the ends of the list. `Enter` or `Space` opens a thing or sits down at a table, `/`
unfolds the list to every table with the caret in its search, and `Esc` steps
back to the home. On the unfolded list `Tab` also walks the search, the order
and the filter chips, `↑` `↓` go between those rows and the tables, `←` `→`
along the chips, and `Esc` folds it first.

### Editing a deck

In the [deck editor](client/editor.md#laying-out-the-deck), letters type
while a field has the caret. Use Tab to move to the board or a control.

| Key | Action |
| --- | --- |
| `V` | Switch between list and board |
| `Ctrl`+`Z` | Undo a deck edit in either view |
| `Ctrl`+`Shift`+`Z` or `Ctrl`+`Y` | Redo it |
| `A` on the board | Open or close the pool tray |
| `Ctrl`+`F` on the board | Find cards in the deck. Enter steps through the hits |
| Arrows or direction pad | Walk the stacks or tray pictures |
| `Enter` in the tray | Add one to the deck. Hold Shift for the sideboard |
| `Enter` or `Space` on a card | Open the sheet. In multiple selection, Enter toggles the card |
| Menu key, `Shift`+`F10` or `Shift`+`Enter` | Open the card menu. On a controller use Shift and Accept |
| `+`, `−` or `Delete` | Add one copy, take one out or delete the selection |
| `Shift`+`Delete` | Remove all copies of the selected rows |
| `Ctrl`+press, `Shift`+press or Shift+arrow | Toggle a card or extend a range |
| `Ctrl`+wheel | Resize the board cards |

### The player’s book

In the profile's book the focus starts on what waits, or else on the open
bookmark. `1` to `6` open a bookmark, `Page Down` and `]` turn a leaf on, `Page
Up` and `[` back. `Tab` walks the bookmarks, the left page, the right one and
then the beam; the arrows go to whatever lies that way, across the spine and
from a page's first line up to the bookmarks. What has the focus is explained
at the foot of its page. `Enter` or `Space` follows it. On a deck of the
player's own `E` or `F2` edits it and `Delete` takes it away, with an Undo
(`Ctrl+Z`); on macOS that is `Cmd+⌫` as well, and `⌫` alone does nothing there,
so that a hand coming out of the search loses no deck. `Esc` goes from a later
leaf to its chapter's first, from there out of the book, and first of all puts
away a sheet that lies over it.

In another player's book `1` to `5` open Overview, Rankings, Decks, Awards
and Games. Use the arrows and `Enter` to choose a season, a cover or a
public recording. `Esc` puts away an enlarged print. At a running table
`Esc` returns straight to play. While the book lies over the table the
game receives no keystrokes or presses.

## Sign in with a device

When the name on Central's form has a saved device, the device button
beside Sign in takes focus. Enter, Space or the controller's confirm
asks the system to check the player. Focus alone never starts a prompt.
Tab and Shift+Tab reach the usual password field and Sign in button.
The device button follows Sign in in this order. With more than one
saved name, the next-name button follows the username field.

Enter sends the password in the separate proof dialog. Escape cancels
that operation and leaves the current session alone.

## Adventure exploration

In character creation and selection, drag horizontally on the preview
to turn the model. The rotation and zoom buttons remain keyboard accessible.
Choose a name for each new hero in the field below the model.

The world uses the physical `W`, `A`, `S` and `D` keys while exploring.
The table's configurable card cursor takes over during encounters.

| Input | Effect in the region |
|---|---|
| Escape | Dismiss the current input or panel first. From exploration open the game menu. Escape backs out of settings, then resumes. The online world continues to run. |
| Tab, arrows, Shift + arrows, Home / End | Focus a settings slider, adjust by one or ten percentage points, or jump to its limits. |
| Hold `W` / `S` | Walk towards the top / bottom of the view. |
| Hold `A` / `D` | Walk towards the left / right of the view. |
| Two directions | Move diagonally at the same speed limit. Opposite directions cancel. |
| Release the movement keys | Stop at the worker's current position. |
| `1` / `2` / `3` | Select a deck for the next encounter. |
| `I` | Open or close your equipment and bags. The Talents button opens your character sheet. |
| `C` | Open or close your character sheet. Spend attribute and talent points, then assign focus to each deck. In town you can also rest, reset points and change your unlocked tradition. |
| `H` | Open or close the fixed-price Auction House. Trade in Sonnenhain. |
| `P` / `F` / `G` | Open or close the party, friends or guild panel. |
| Click a player or right-click a profile entry or chat name | Open player actions. |
| `T` | Recall to Sonnenhain. In town, walk to your portal, then press again within reach to return. Taking a normal exit closes the portal. |
| Click a portal | Open the map, then choose a connected region or your private return route. Your hero approaches the chosen portal and travels on arrival. |
| `E` | Interact with the nearest available target in reach. |
| Enter | Begin writing to the current chat channel or send the draft. In inventory, shops, trade and the auction house, the chat window appears while writing. |
| Right-click an item or card while writing | Insert its catalogue link at the caret. The item stays in place. Escape keeps the draft for later. |
| `B` | Open the existing deck builder for the active slot. Save with `Ctrl`/`Cmd`+`S` and return to Adventure with Back. |
| Click the ground or an inhabitant | Replace keyboard steering with a destination or an approach for conversation. Hold on the ground to steer with the pointer. |

Pressing a movement key replaces a pending mouse route. The worker checks
every step and lets a traveller slide along walls. Chat, text entry, open
panels, conversations and loss of window focus suspend steering. Release
the held movement keys before starting again. Hovering over the HUD alone
leaves the keyboard available.

## Rules

Every `Pending` variant is operable without a pointer device; focus is always
visible; no action requires drag-and-drop (drag has a keyboard equivalent).
Unbinding an action is allowed — a pointer can still reach everything.

A run of equal triggers (`docs/client/triggers.md` §"Answering a run of equal
triggers"): `E` or a click aims the next one, `Space` sends what is aimed, all
of them where hits on the one target named add up, `Shift+Enter` (rebindable in
Settings) does the same, and `N` is "Don't" for those without a target. `Space`
with nothing aimed does nothing.

### Baylee's remembrance book

Left/Right changes photos, or the focused chapter bookmark. Alt+Left/Right
changes chapters without wrapping. Home/End on bookmarks selects the first/last
chapter; on the reading column it scrolls to the beginning/end. PageUp/PageDown
scrolls the writing. Enter opens the focused photo. In the photo viewer, +/−
zooms, 0 fits, and Escape returns to the same book/photo; a second Escape returns
to the cloud. Tab stays within the active modal. Controls never enlarge on hover.
