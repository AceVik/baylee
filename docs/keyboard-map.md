# Keyboard Map (spec)

The game client is fully playable keyboard-only (and equally mouse-only).

Every binding below is a **default**. The keymap is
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

On the login screen, at gateway selection and in the lobby,
`Ctrl`+`Shift`+`H` (Control on macOS) fades out the whole interface to
show the animated background. Repeat the chord or press `Esc` to return.
The shortcut is fixed. Typing and clicking while viewing the scenery leave
the form and its draft alone. Reduced motion skips the fade.

On the lobby's home (`docs/client-lobby.md` §"The home") the focus starts on
Play. `Tab` walks Play, Ranked, Adventure, Profile, Tower, Challenges and then
the beam from left to right; a waiting game's tab comes before them all. The
arrows go to the object that lies that way, `↑` from the back row up to the
beam, `←` `→` along it and `↓` back onto the table. `Enter` or `Space` opens a
place, and `Esc` leaves its page for the home. An object that cannot be
entered now keeps its stop, so that its reason can be read; one that is not
offered has none.

On Play's step the focus starts on the deck box. `Tab` walks deck box, packs,
bell, the list of open tables, "All tables" and then the beam. `←` `→` go
between the three things, `↓` into the list and along it, `↑` back and up onto
the beam, and `Home` `End` to the ends of the list. `Enter` or `Space` opens a thing or sits down at a table, `/`
unfolds the list to every table with the caret in its search, and `Esc` steps
back to the home. On the unfolded list `Tab` also walks the search, the order
and the filter chips, `↑` `↓` go between those rows and the tables, `←` `→`
along the chips, and `Esc` folds it first.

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

| Action | Default | Status |
|---|---|---|
| The click (card under cursor → phase toggle → pass). In the zone dialog it takes the card (§"The zone dialog") | `Enter` | implemented |
| Confirm / pass (takes up a row on the sheet of the triggers, and does not declare an empty attack or block). In the zone dialog it only shows a card | `Space` | implemented |
| Undo the last local change to attacks, blocks, targets, discards or a numeric choice. A whole pile is one change. The current question stays open and nothing is sent. Text fields take precedence. | `Ctrl+Z` (`Cmd+Z` on macOS, using the active layout) | implemented |
| While a payment is drafted (an armed spell or ability that taps for its mana, or this seat's CR 605.3a window): Pay — the chosen taps and the suggestion's, as one `PayWindow` in a window. A click (or `Enter`/`E` with the keyboard's card cursor on it; the pointer resting on a land is no cursor, so `Enter` after a correction by mouse pays) on a source that taps strikes it, on any other source of the payment chooses it, its colour settled where one answer will do | `Space` / `Enter` | implemented |
| Cancel: a corrected payment draft back to its suggestion (nothing was sent), then the armed deed, then the last target clicked for a trigger (its card's preview is still up), then preview, then cards another seat revealed (one reveal a press), then the game menu, then the game log, then a card of an arrangement taken up, then the zone dialog (closed, or a question's put aside), then phase selection, then a corrected draft in this seat's payment window back to its suggestion (all at once; nothing was sent), then half-built answer on the table, then a visit (home), then — only while the view names a cast (`PlayerView::casting`: its own questions and its payment window) — the cast itself (CR 734; the shelf's last answer "Abbrechen" / "Cancel cast" is the same door) | `Esc` | implemented |
| Put away the visible reveal or notebook | `Esc`, Done, the cross or swipe down | implemented |
| Read the preceding or following reveal, including those dismissed this turn | `←` / `→`, left / right shoulder or swipe sideways | implemented |
| Put away every waiting reveal | `Alt+A` | implemented |
| Fold a reveal to the pill or reopen it | `Alt+M` | implemented |
| Open Seen or switch between all sightings and cards certain to be in hand | `Alt+G` | implemented |
| Cycle through the types in the statistics and the unfiltered list, forward or back | `Alt+F` / `Alt+Shift+F`. On a controller, reach the sheet with the shoulders (hold the left trigger while paging is available), then move to the type and press Accept | implemented |
| Select a seat while reading Seen | `Alt+1` through `Alt+8` in seat order | implemented |
| Switch between list and pictures | `Alt+L` | implemented |
| Scroll the reveal or notebook | `Page Up` / `Page Down`, wheel or drag the column | implemented |
| Pin or release the first card of a reveal | `Alt+P` | implemented |
| Move through a long reveal or notebook in display order, then pin or release that row | `Alt+↑` / `Alt+↓`, then `Alt+P` | implemented |
| Show or hide reveal preferences | `Alt+O` | implemented |
| Cycle the display for other players or teammates with preferences open | `Alt+R` / `Alt+T` | implemented |
| Pin or release a card from the row | `Alt+1` through `Alt+6` | implemented |
| Send what is armed (a second tap on the card does the same) | `Enter` / `Space` / `E` | implemented |
| Move the card cursor (hand → own board → what a press does something with in own graveyard, exile, command zone or library top → opponents). Of a pile only the cards the table draws are stops; where one below them offers something, the cursor stops at the card that opens the browser, and the browser's cards are stops while it lists them | `W A S D` | implemented |
| Activate the card under the cursor (play / select); on a merged card, one more of it — or one fewer, on a card of ones already chosen | `E` | implemented |
| The whole merged card at once: declare, block or pick every permanent it stands for, as far as the choice takes (the pointer's `⇧`-click) | `⇧E` | implemented |
| Visit the next seat in ring order — the camera stands behind a teammate's seat and across from an opponent's (`VisitCamera::Auto`), no card moves (past the last: home) | `F` | implemented |
| Visit the previous seat in ring order | `⇧F` | implemented |
| Open the book from a player card in chat, contacts, the lobby or at the table, or for the seat aimed at or visited | `F4` or hold the left trigger and press View | implemented |
| Back to my seat (also `Esc` when nothing else is open, my own chip, the visited chip again) | `H` | implemented |
| While I control other players (Mindslaver, CR 724.5): play from the next chair — my own, then each player I control, round past the end; its hand, mana and questions are shown (`CyclePerspective`; also a press on the controlled player's chip, and mine to come back; a chair chosen so holds until the next decision; `docs/client.md` §"Playing another player's turn") | `U` | implemented |
| Choose the table's arrangement (DESIGN-v8): the menu under the top-left pill; while it is up every key is the menu's — `↑` `↓` (or `W` `S`) walk the rows, `Enter`/`Space` choose, `1`–`9` choose a row, `Esc` or `P` shut it | `P`, the pill, or the game menu's row | implemented |
| The next arrangement offered here (the pill flashes its name) | `⇧P` | implemented |
| Arrange the free table's boards (the owner, 16.12.2026): the pointer moves, sizes and turns each board — its body, a corner, its knob; `Shift` held turns in 15° steps; a double click puts a board back — and the table's own presses answer nothing until it is pressed again, `Esc` or *Done*. Only at a free table | `M`, or *Bretter anordnen*, the arrangement menu's last row | implemented |
| While a payment with Phyrexian mana is drafted: pay one more symbol with 2 life, from the left, then none again (`PayLife`; also a press on the symbol in the pay row; `docs/client.md` §"Colour or 2 life") | `Q` | implemented |
| Open or shut the hand's drawer on a phone (DESIGN-v8 WA11; also the tab on the actions bar, tapped or swiped). For an administrator who follows a game: every hand away, as a spectator sees the table, and back | `I` | implemented |
| Fold the question's sheet to its pill at the window's edge, or open it again; the question stands, and the table under the pill takes every pick (the owner, 08.10.2026; also the sheet's fold control and a press on the pill) | `X` | implemented |
| Aim the next attack (or block) at the next defender; at a question that can name a player ("target player", "any target"), walk what it offers, and `E` takes the one aimed at | `C` / `⇧C` | implemented |
| Declare nothing — no attackers, or no blockers | `O` | implemented |
| Show a card's text instead of its art (while held) | `Cmd` / `Alt` | implemented |
| Keep the card text on (latch, persisted) | `T` | implemented |
| Open the zone dialog (graveyards, exile, the stack) | `G`, a tap on the top card of a pile, or on the one left under the hand a hover lifts off (unless that card is lit: then the tap casts it), or the tray's button | implemented |
| Minimise the zone dialog into the tray (the same three doors, and the button on its own head). One a question opened is put aside behind a bar with everything chosen kept, and answers nothing until it is back (`docs/client.md` §"While a question waits") | `Esc` (after the search box) / the button / a press beside a question's dialog; `G` where the box has let the keyboard go | implemented |
| Bring back a question put aside | `Esc` / `G` / a press on the bar | implemented |
| Open the game log, or shut it (#262) | `L`, the tray's scroll, or the cross on its head; `Esc` shuts it | implemented |
| Log assistant, at the table and on the result sheet | `Ctrl`/`Cmd` + `P` toggles preview, with the same modifier `PageUp` and `PageDown` page through it. `Ctrl`/`Cmd` + `1`…`3` fills an empty draft. `Enter` asks the question. A wider excerpt requires an explicit press. `Esc` closes. | implemented |
| Move the zone dialog, or put it against an edge (the outline shows where) / resize it. Remembered for each kind of question and for looking round | drag its head / its bottom-right corner | implemented |
| Inspect the battlefield and pan the view | Pinch or drag with two fingers on the table. On desktop drag with the middle button, holding `Ctrl` to zoom vertically. `H` restores the automatic view. | implemented |
| Fan out identical permanents | Right-click or hold on the pile. Repeat on the pile to page through it, or on an individual card to close it. | implemented |
| Select a step tile (the seat bars' keyboard cursor) | `⇧W` / `⇧S` | implemented |
| Fast-forward to next phase (decisions still yours) | `Tab` | implemented |
| Fast-forward to the next turn | `⇧Tab` | implemented |
| Number choices (X) | arrows, digits, `⌫` (or the `−`/`+` buttons) | implemented |
| The order of triggers: walk the rows, take one up and put it down, move it, send | `W`/`S` or the arrows, `Space`, `W`/`S` or the arrows while it is up, `Enter` | implemented |
| The order of triggers, only while its sheet asks (`input::trigger_keys`; read as characters, so no rebinding): the row taken up to that place, or the cursor to it; to either end; back a change, forward again; reverse, as last time, as they came, by card, optional first, with targets first, my life gain first; group by ability; how far the answer reaches; the counts; fold to the bar and back; send an order the sheet warns of | digits (two within 0.9 s make one number); `Home` / `End`; `Ctrl+Z`, `Ctrl+Y`; `R`, `L`, `C`, `K`, `O`, `T`, `H`; `G`; `M`; `I`; `X`; `⇧Enter` (plain `Enter` takes the suggestion where the order shown loses for certain). Folded to its bar only `X` and the keys that send do anything | implemented |
| Scroll the sentence of the stack entry the cursor (or the pointer) is on, while it runs over its box: a line / a box less a line (the owner, 08.10.2026; the arrows are the number's first while one is being chosen) | `↑` `↓` / `PgUp` `PgDn` (`TextPageUp`/`TextPageDown`) | implemented |
| Pick a row of the ability sheet (the digit drawn on it) | `1`–`9` | implemented |
| Walk the ability sheet: its column / its mana pips | `W` `S` / `A` `D` | implemented |
| Turn the ability sheet's page | `0` | implemented |
| Mulligan keep / bottom | `K` / `B` | implemented |
| Roll the planar die at the cost shown on the plane, while offered | `Shift`+`J` | implemented |
| Yes / no; `N` is also *Don't pay* in a payment window that pays for no cast (an echo, a tax), pressed twice: the first press says that the card's consequence follows; and "Don't" where a trigger may go without a target, and the answer that takes none where a question offers cards and none of them has to be taken (`Space` and `Enter` wait for a card there) | `Y` / `N` | implemented |
| Remember this answer: this turn, this game, this deck, always, off (the bookmark beside the answers) | `⇧R` | implemented |
| Take over from a remembered answer: hold any key to keep it waiting, `Esc` or *Stop* to answer everything yourself this turn | `Esc` | implemented |
| Let the stack resolve (stop asking me) | `F6` | implemented |
| Nothing more this turn (stop asking me) | `F7` | implemented |
| Ask me again (cancel a hold) | `F6` / `F7`, or the way out on the shelf | implemented |
| Auto-pass turns / auto-pass stack (standing switches, on until pressed off; only priority, never a decision; §Automation) | no key until one is bound (`AutoPassTurns`, `AutoPassStack`; Settings → Keys, group Phases); the two switches at the shelf's right end, or Settings › Gameplay › Automation | implemented |
| Keep the reveal ready (only the hidden Traitor, off at the start of each game) | bind `KeepRevealReady` under Phases or press the eye beside the pass switches. The others see who they are waiting for. | implemented |
| Report a problem: the report form, over the lobby or the table (#309); while it is up every key is the form's, `Esc` shuts it, `Ctrl`/`Cmd`+`V` pastes | `F8`, the table's corner button or game menu row, or the lobby's button | implemented |
| Settings over the table (report of 30.10.2026): the settings screen's own sections that leave the table where it is; while it stands every key is the screen's: Tab and the arrows walk it, `Enter`/`Space` press, its search and a row being rebound type, and the table, the chat's `/` and `R` and a replay's keys hear none; `Esc` empties the search, closes a sheet, then puts it away (a report form over it has its `Esc` first) | the game menu's row | implemented |
| Report sheet (window B): Tab walks kind → text → Attachments (and its rows while open) → What is sent → Copy as text (nowhere only) → Close → Send; the confirmation Back → Send now. `Ctrl`/`Cmd`+`Enter` sends from the text, `Enter` is a line break. `#` + a letter or `@` + a character opens suggestions (field behaviour, a text change, so `AltGr`+`Q` typing `@` fires nothing): `↑`/`↓` move, `Enter`/`Tab` take, `Esc` puts them away, a second `Esc` closes the sheet (draft kept) | in the report sheet | implemented |
| Chat at the table (beta.8): only its button stands there; the button opens and shuts the window over the table and gives the box the caret. No key of the game's is taken before that, or before `/` (by the character) with `/` typed; `R` with `/r <last whisperer> `; `Ctrl`/`Cmd`+`Enter` empty. `Enter` stays the game's (`Primary`) until the box has the caret. While it does, every key is the box's but the F-keys: `Enter` sends (or takes a suggestion), `⇧Enter` a line break, `Esc` puts the suggestions away, then shuts the window (the draft is kept; in the lobby it lets go of the keys), `Tab`/`⇧Tab` take a suggestion or go to the next or last tab one can write on (Lobby, Table, Team, each group, each person); the box writes to the tab shown and names it, `Ctrl`/`Cmd`+`Tab` the next unread conversation, `↑` in an empty box recalls the last failed message to this recipient, `↑`/`↓` otherwise walk suggestions or sent lines, `Alt`+`1`…`9` the tabs in their order, `Alt`+`↑` the chat's own buttons (next row). A right-press on a card while the box has the caret links it. `Action::Friends` (unbound) opens the friends drawer | at a table with a social session; Settings → Keys, group Chat | implemented |
| The chat's own buttons: `Alt`+`↑` in the box puts the keyboard cursor on them, and until it is let go every key is the chat's. It starts on the tab shown. `Tab`/`⇧Tab` walk what is drawn: the rail (`←`/`→` between conversations, also when the rail runs across the top at the table), All conversations, the older tables, close (in the waiting room: fold), then an open list's back, delete and rows; `↑`/`↓` the rows, `Enter`/`Space` press; a tab pressed shows it and gives the box the caret. `Delete` or `Backspace` on a person's tab closes it; on an older table's row it asks, once more deletes that table's chat. `Esc` goes back a step (the question, the table read, the list) and then gives the keys back, `Alt`+`↓` goes back into the box. A press elsewhere, or the chat shut, gives them back too (`social::window::stops`) | wherever the chat's box has the caret: at a table and in the lobby | implemented |
| What the table has against a deck, in the waiting room: the focus on the gold tab at the deck opens it (`room::seat::reasons`) | `Enter`/`Space` keeps it open or puts it away, `Esc` puts it away before anything under it hears the key | implemented |
| In the contacts search, `↑` and `↓` move between results, `Enter` opens the selected conversation or sends the request for a full handle. `Esc` releases the keys. | contacts drawer | implemented |
| The reply icon below the close button on a desktop whisper or group notice opens a one-line field. `Enter` sends to the conversation on that card, `Esc` cancels. The chat window keeps its draft. | lobby only | implemented |
| On a phone, tap a message notice to open its conversation. Swipe up or sideways to dismiss the notice. | lobby or table | implemented |
| The chat button in the header opens the window at the lower left and gives the box the caret. The friends button opens the drawer. The same keys work in the box as at the table. | lobby, deck builder | implemented |
| The ban lists' page (from the deck check or a table's choice of list): the caret starts in its search; `Tab` walks close → formats → search → the source's link → Close, the arrows walk the formats; `Esc` clears the search, then closes the page and brings back the sheet it was opened from | in the page | implemented |
| Create or edit a table. `Tab` walks the questions, the arrows walk the answers of one and choose what they land on, `Space` switches a mode, and `Enter` opens the table. Focusing starting life or decision time selects the value: there `Enter` confirms just that number and keeps the page open. A controller steps by place and chooses with its lower button; its bumpers walk the questions and its upper button opens the table | `Tab`, `⇧Tab`, arrows, `Space`, `Enter` | implemented |
| Carry a card between the catalog, deck, sideboard and commander, a pick to the pool, a deck to a folder or a host's seating assignment to another seat. The buttons and their keyboard and controller actions stay available. | Drag with the primary button or hold a finger still for 180 ms before moving. Move sooner to scroll. `Esc` or release outside to cancel. | implemented |
| Booster draft, the door: `Tab` walks parts, search, sets, seats, password and Create; the arrows walk the tiles by row and column; `Enter` chooses a set, and in the password box it creates the pod or, asked for a locked pod's password, joins it. On the chosen set's cards the arrows walk and `Enter` shows one large. `/` goes to the search. `Esc` leaves the password box or closes its question, puts the card down, then closes the sheet, then the page | the draft's page before a pod | implemented |
| Booster draft, the pack: the arrows choose a card by row and column; `Enter` takes it (the first `Enter` chooses, where nothing is chosen); `Space` shows it large and puts it down again; `P` opens and closes the pool where it is a sheet. `Tab` reaches the last pick and the pool, where `Enter` shows a card large and puts it down again; the same in the deck that was handed in. `Esc` puts away the sheet, then the large card, then the choice, then the page; the draft goes on. Digits choose nothing: they stay the lobby's | while packs go round | implemented |
| Deck builder: import a deck / export this one (`docs/deck-format.md`). In the import dialog `Ctrl`/`Cmd`+`V` pastes and `Enter` imports (asking first where something would be lost: `Enter` again imports, `Esc` goes back; or closes a finished import); with the caret in its search `Enter` takes the first card found (`⇧Enter` to the sideboard) and `Esc` goes back to the list; in the export dialog `←` `→` choose the format, `Ctrl`/`Cmd`+`C` copies, `Ctrl`/`Cmd`+`S` saves; `Esc` closes either | `Ctrl`/`Cmd`+`I` / `Ctrl`/`Cmd`+`E`, or the builder bar's buttons | implemented |
| The assistant (`docs/client.md` §"The assistant"; only where Central offers it). In the deck builder the shortcut (`ShellAction::Assist`) or the wand beside the search opens its popover with the caret in the prompt, and closes it again; `Enter` in the prompt sends, `Esc` cancels the running job, else closes the popover. Atop the Create-table form `Enter` in the assistant's prompt sends it (not the form), and `Esc` cancels a running job before it closes the sheet. Tab walks the wand, prompt, tiers (arrows between them), Create filter or Cancel, the close mark, and Undo on the line an answer left | `Ctrl`/`Cmd`+`J`, `Enter`, `Esc` | implemented |
| Deck builder, the card window (a row's body, `Space`, its picture or ⋯ › Choose printing…): `Enter` presses the focused control (from the window, Add to deck or Apply printing); `⇧Enter` adds to the other zone from any stop (the kit never takes `⇧Enter` for the focused control); `←` `→` the previous or next card of the list it came from, or the printings while the strip has the focus (`Home` `End` `PageUp` `PageDown` there too); `+` `−` the main count, with `Shift` on the keypad the sideboard's; `F` turns a two-faced printing; `C` sets or clears the commander; `Esc` closes it, never the builder | `Enter`, `⇧Enter`, `←` `→`, `+` `−`, `F`, `C`, `Esc` | implemented |
| Automation menu for selection | `M` | planned |
| Tower equipment: open or close the item drawer. While open, Tab walks own equipment, opponent equipment, supplies and Close; arrows choose within each group. Enter opens an available item's normal ability chooser (or, if an ability is already armed, closes the drawer and activates the armed ability); Escape closes the drawer without answering the game underneath. | `⇧I` (rebindable), Tab, arrows, Enter, Escape | implemented |
| Tower shop/overview/rankings: Tab walks the page's controls; arrows select within offer, item and leaderboard groups. Enter/Space activates the focused control. Confirmations begin on Cancel and contain Tab; Escape dismisses the confirmation first. | Tab, Shift+Tab, arrows, Enter, Space, Escape | implemented |
| Tower item overlay (any run item's detail, hovered or focused, in the shop, the bag or at the table): hold `Shift` to compare a relic's four levels, what each changes and adds; release to return. Not a keymap action (a bare modifier, like the preview's turn); walking back with `Shift+Tab` shows each focused relic's ladder while Shift stays down. | `Shift` (held) | implemented |

The keyboard controls the viewpoint via the keymap. `F` and `⇧F` visit seats
in ring order. With `VisitCamera::Auto`, a visit looks from behind a teammate
or across from an opponent. `H` returns to the whole table, closing any fan
and clearing a manual close-up. The arrow keys never move the camera.

That is also why the arrows have no exception written into them any more. They
are `NumberUp`/`NumberDown` and nothing else — the stack entry's sentence
reads those same actions while no number is being chosen, as the
arrangement menu does — and while a text box holds the
keyboard they are the box's, because every key on this page goes through
`Fired::of` and stops at `zone_keys`. The camera was the one route that did
not: it read `KeyCode` directly, so the arrows drove the table *through* a
focused filter box, which is the owner's report of 14.09.2026 and the reason
the last of the camera went with it.

Removing the camera made the arrows reach the box; it did not make the box
*show* it. `hud::BrowserGate` compared the filter's **string**, so the caret
and the selection — which is all an arrow moves — were state the dialog's
revision could not see, and the box redrew only when the text changed. It
carries the whole `TextBuffer` now. Measured in the running client the same
day: five `ArrowLeft`s over `abcdef` moved the box by zero pixels before, and
`⇧←` three times paints `def` and stands the caret on its near edge after.

A number is typed as well as stepped: a digit appends to what stands (`1`
then `2` reads 12), falls back to the digit alone when appending would leave
the offered range, and `⌫` takes one off. Twelve presses of `↑` is not a way
to say "X is my whole hand of lands".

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

## Combat

Combat is the one choice where clicking a creature is not enough — the engine
also asks *what* it is attacking (CR 508.1b), and only it knows which
planeswalkers are legal defenders. So the client carries a **focus**: the
thing the next declaration will be pointed at.

- With one legal defender (the usual two-player game with no planeswalkers)
  the focus starts on it and there is nothing to aim. The prompt bar says
  nothing about aiming and the key does nothing.
- Otherwise `C` walks the defenders and the prompt bar says
  `Aimed at <name> (2 of 3)`. A pointer can skip that: tapping a
  planeswalker — or, when blocking, tapping an attacker — aims at it directly.
- Tapping a creature then declares it *against the focus*. Tapping it again
  calls the declaration off.
- `Space` sends what stands; `O` sends nothing at all. Both are real answers,
  and the step does not end until one of them is given.
- **`Space` is refused while nothing stands**, and the prompt bar drops its
  button with it, so the two answers left are the two that do something.
  `Space` is *also* "pass priority", which makes it the key a player presses
  in a rhythm to walk a turn forward — and the attack step arrives inside
  that rhythm. The next press in it answered the question with "no
  attackers": the step spent, a 2/1 left untapped against an open opponent,
  nothing on the prompt bar and nothing on the wire to take back. Declining
  now costs a key of its own, which is the repair — the press that declines
  is no longer the press already being made. The refusal is conditional on
  there being something to lose: a declare-attackers step with no legal
  attacker answers to `Space` as it always did. It is the same hazard the
  sheet holding a `ChooseCards { min: 0 }` closed by keeping this key for
  ticking a row; `input::committed_answer` is the combat half.

## Automation

Two independent things, both stored per account:

- **The phase rail** — one button per step of the turn, per side of the
  table. It was a strip across the top of the window and is now written on
  each seat's own mat: the twelve steps run along that seat's shelf, on the
  edge of the mat that reads as *above* the board from where the local player
  is sitting (`hud::seatbar`, `client-core/src/seatbar.rs`).
  A lit step means "ask me here", a dim one "skip", and a red one "ask me
  here even while skipping ahead": `Tab`, `⇧Tab` and "Skip turn" run past a
  lit step and stop at a red one, and so does passing through opponents'
  turns (report 01a23872, 03.12.2026). An `F6` or `F7` hold runs past it
  too: the engine keeps those and does not ask. Each press moves a step on:
  dim, lit, red, dim. The untap row is dim and answers nothing, because no
  player receives priority there (CR 502.4). A fresh account starts on
  `Standard stops`, the owner's own rail on the live server (his word of 12.11.2026):
  a stop in its own two main phases and at both declarations, and on another
  player's turn in their two main phases, at both declarations and in the
  end step; since 09.12.2026 (his word, for 0.3.4) its own two main phases
  and the opponent's end step are red, as a fresh account's start only: a
  stored rail keeps its own. Nothing was skipped by default before that
  (#130). Four **presets** write the whole rail at once, and only
  `Standard stops` has red steps —
  `Stop everywhere`; `Skip the quiet steps`; `Standard stops`, which is that
  default said out loud; and `Competitive stops`, which keeps both of your
  own main phases, both declarations on both turns, and the end step of an
  opponent's. None ever skips a row where *this* seat is the one declaring:
  a skip is `DeclareNoAttackers` / `DeclareNoBlockers` there, not a pass, and
  a preset that skipped a declaration step would be answering it.
- **`AutoRules`** — five switches (`prefs::AutoRules`): pass a window that
  offers nothing at all (off by default since 12.11.2026, as the owner's own
  account has it; on before); pass through opponents' turns
  (priority only, never a block; off by default); pass whenever something is
  on the stack (`pass_stack`, off by default, 15.12.2026); answer "no
  attackers" when nothing can attack (on); the same for blocks (on). The
  second and the third are also **the shelf's two switches** (below).
- **Priority holds** — `F6` and `F7`, and the only automation that lives in
  the *engine* rather than in the client. The rail and `AutoRules` answer for
  a player who is still being asked; a hold tells the engine not to ask, which
  is what makes it fast enough to matter on a long stack and what makes it
  binding on a client that has been closed and reopened.

Three things about holds are load-bearing. Every one of them **cancels
itself** (`PriorityHold` in `crates/baylee-engine/src/choice/automation.rs`): `F6` ends
when the stack empties *or* when anything is added to it, because the moment
somebody responds to what was being let through is exactly the moment a player
wants the question back. A hold that could outlive its reason is a hold that
loses a game quietly, which is why neither key starts one that lasts.

Both keys **cancel** a running hold rather than replacing it, so a player who
has stopped being asked does not have to remember which key did it. And a
running hold is **drawn**, in the middle of the shelf and exactly where a
question would have stood: the sentence says the seat is not being asked and
the single answer beside it is the way out. Without that the state would have
no symptom at all — the shelf is empty because the seat is not being asked,
which is exactly what an idle turn looks like. The **autopilot** is drawn by
the same pair of lines, because to a player the two are one state ("you are
not being asked, and here is how to be asked again"); the difference is the
key cap, which only the engine hold wears, `F6` and `F7` being the keys that
cancel a hold and not a run of turns the client is playing out.

Unlike every other answer, a hold is sent while this seat is **not** the one
being asked; the engine accepts an automation setting from any seated player
at any time (`Engine::apply` handles it before the "who is being asked" gate),
and without that a hold could be set but never taken back.

That is also why the decision clock is anchored to `Session::decision_seq`
rather than to `Session::seq`: a hold produces a frame without moving the game,
and a clock counting frames would restart on every press of `F6` at the other
end of the table. Nobody but the seat being asked may wind its clock.

### The shelf's two switches: "never ask me" for priority alone

This section used to say there was deliberately no "never ask me again". The
owner overrode that on 15.12.2026 for a five-player table, where a seat is
handed priority dozens of times a turn and answers almost none of them: *"man
wird nur dann aufgefordert, wenn man eine Entscheidung treffen muss"*. So two
switches stand at the shelf's right end for as long as this player has a seat
in a live game, asked or not (`hud/ledge/switches.rs`):

- **Auto-pass turns** (de *Züge automatisch passen*, a fast-forward mark):
  `AutoRules::skip_opponent_turns`, the same switch as *Pass through
  opponents' turns* in Settings › Gameplay, so a press on either is one
  write and the other redraws. On another player's turn it passes priority;
  this seat's own turn is untouched, and a red rail step still asks, as it
  did. With another side's spell or ability on the stack it asks, as it did.
- **Auto-pass stack** (de *Stapel automatisch passen*, the layer-group mark
  with a small fast-forward): `AutoRules::pass_stack`, its own row in the
  settings. Whenever this seat gets priority with anything on the stack,
  whoever's it is and on any turn, it passes. It is the one pass a red step
  does not hold, because a red step names a step and the step's own window,
  with the stack empty, still asks; and a cleanup window with a trigger on
  the stack is a stack like any other.

Both stay on until pressed off (they are the account's, like the rail), and
each draws its state: a lit ground, a candle ring twice as wide and a candle
mark when on, a quiet mark when off. They are icons, and the tooltip says the
name, whether it is on, what a press does and what the order is. A mouse is
answered on the **press**, before the orders act on that frame; a finger when
it lifts, because a hold asks for the tooltip (`docs/client.md` §"The shelf's
two switches").

Each has a row in the keymap since 26.12.2026 (`Action::AutoPassTurns`,
`Action::AutoPassStack`), without a key, as `Friends` has: a stored keymap
from before reads as it was and gives neither a key, and a player binds one
in Settings → Keys. The key then stands in the switch's tooltip.

Why they are safe to leave on where a hold that outlived its reason was not:
they answer **only a plain priority window** (`Pending::Priority`) and
nothing that is a decision. Declaring attackers or blockers, targets, modes,
a "may", the mulligan and its bottom, a discard, the order of triggers, a
number, a card, a player, a colour or a pile is asked exactly as before
(`automation::shelf_switches`, an exhaustive match over the engine's
questions, so a new kind of question does not compile until somebody says
which side it is on). Nor do they pass a payment window (a miracle, a tax),
a run's equipment resolving, a stack stop the player marked, or under a plan
of taps in flight. The engine holds (`F6`, `F7`) are unchanged and still
cancel themselves; the switches are the client's and never reach the wire.
Together, the two leave a seat asked for its own turn's empty windows, its
red steps and its decisions.

## Arming

There is no undo in the engine, so anything irreversible is **two-stage**: the
first tap on a card *arms* it and puts nothing on the wire, and a second tap on
the same card — or the confirm key, or the deed's own button in the prompt bar
— sends it. `Esc` disarms. Tapping a different card is a change of mind rather
than a confirmation: it disarms and arms the new one.

**Mana abilities are the exception and stay one tap.** Floating mana is the one
cheap mistake in the game — it empties at end of step and a wrong colour is
fixed by tapping another source — so asking for a confirmation there would put
a second click on the most common action a player makes. What counts as one is
`abilities::AbilityOption::mana`, read off the card's own `mana_ability` flag
(CR 605.1) — not `legal.mana_abilities`, which carries the CR 305.6 shortcut
and granted abilities but not a printed `{T}: Add {G}`, and not the mana-source
list, which reduces a permanent to the one tap it usually has.

An armed deed is re-checked against the engine's *current* offer everywhere it
is read — the two keys, the button, and the row that draws it — so a deed the
engine has withdrawn between the taps disarms and says so rather than being
sent. A `Run` is a **payment's draft** between the two taps (`docs/client.md`
§"One payment draft"): its plan is the suggestion, lit on the table, and a
click on one of its mana sources corrects it instead of disarming — a lit
source is struck and the suggestion reaches for another, a dark one is
chosen. `Esc` first puts a corrected draft back as it was suggested, and
disarms only from there. An uncorrected run is re-read when it is sent: the
pool may pay it outright by then, and the run would float mana nobody asked
for. A corrected one taps what the player left in. Picking a row of the
ability sheet arms rather than sends: the sheet disambiguates, it does not
confirm. §"The ability sheet" below is the whole of that.

**Suspending is a fourth deed, and a run has two ends.** "Rather than cast this
card from your hand, pay {U} and exile it with four time counters on it"
(CR 702.62a) is not playing the card, so `Deed::Suspend` is its own arm rather
than a shape of `Deed::Play` — and one card can be both, which is why the tap
order in `input.rs` asks about casting first. A `Deed::Run` therefore carries a
`RunEnd` saying what the floated mana is spent on when the last land is tapped.
That choice is made when the run is armed and never when it lands: at the end
the engine's answer is a `LegalActions` with the card in *both* lists, and a run
that guessed there would cast a spell the player meant to suspend, which is not
an action anything can take back. The shelf's pay row says the price as pips,
filled where the draft pays a symbol and a ring where it does not, and the
card named beside it says what it is for.

**An armed deed is drawn as a sentence in two halves.** The card wears
`glow::ARMED` — a bright ring held tight against its printed edge, breathing in
place — and lifts to the height a chosen card sits at, keeping it when the
pointer leaves. Whatever an armed mana run would tap wears `glow::WILL_TAP`, a
cooler pulse a beat behind, because the price follows the verb and "Tap 3, then
cast" does not say *which* three. The armed card stops wearing the
`ACTIVATABLE` chase it accepted: one border carrying both would be saying the
same thing twice. `docs/client.md` §"The card surface" has the whole register.

## The ability sheet

A permanent with more than one thing to do opens a **sheet** when it is
activated: a piece of parchment anchored beside the card itself, one numbered
keycap per row, the ability's own printed sentence beside it, and its cost as
pips on the right. It replaced a row of buttons in the prompt bar, which named
the abilities of a card at the far side of the screen and could only say
"Ability 2" about the ones it had no words for.

**A row is sent by the digit drawn on it** — `1` through `9`, and `0` turns
the page when there is a second one. A page holds nine because the keycap is
the key, and there are nine digits that are not zero;
`baylee_client_core::abilitysheet` is the arithmetic. Those digits are read as
**typed characters and not as keymap actions**, the way a number choice reads
them: nine rebindable rows called "the fourth ability" would be naming a
position on a sheet rather than a thing a player does.

And it is drawn as a **key**: a square with its corners taken off, sharing
`sheet::KEYCAP_R` with the row it sits in so the two read as one object. It
was a disc for as long as it existed, and a disc with a numeral in it is a
bullet — the ornament that numbers a list, which is exactly the thing this
one is not.

**The keycap says what the press will do.** A row whose whole cost is paid
out of the card — a mana ability (CR 605.1), or one that asks nothing beyond
the `{T}` it already implies — goes through on the first press, for the reason
§Arming gives: the next untap step gives that cost back. Every other row
**arms** instead. The keycap turns gilt, the card wears `glow::ARMED` with
it, the sheet stays standing, and the same digit again sends it. A different
digit is a change of mind and moves the arming, exactly as tapping a different
card does. `Esc` disarms and leaves the sheet open; `Esc` again closes it.

**One row neither arms nor sends: a mana row the pips could not stand for.**
Harabaz Druid under a Great Divide Guide offers all five colours twice, and
one pip per colour is all there is, so the pips go to the tap a player can
predict and the Druid's own `{T}: Add X mana of any one color` stays a written
row. Pressing it steps *into* that tap — the sheet becomes a bubble of its
five colours with `X×` before them, and the press that answers is what taps
the card. `Esc` there is one step back to the sheet rather than the way out,
which is what `Esc` does everywhere else on this list: it takes back the last
thing the player said.

Clicking a row does all of the above identically — the pointer and the digit
go through one function, because a second click that re-armed while a second
press sent would be two answers to the same question. A player who would
rather not count reaches the same rows with the card cursor, and the activate
key takes the row the cursor is on.

**The cursor is two-dimensional here and nowhere else in the client**, because
this sheet is the only one with two directions on it: a permanent that makes
mana carries a centred **row** of coloured pips above its column of written
rows (`docs/client.md` §"The question itself is a sheet"). So `W` and `S` walk
the whole column, pips included, and turn the page by walking off the end of
one; `A` and `D` belong to the pip strip, wrapping inside it and never
reaching a sentence. From a written row either of them **arrives** on the
strip in one press, at the end it was travelling towards — rightwards at the
first pip, leftwards at the last. A sheet with no pips has nothing horizontal
on it, and there `A` and `D` step the list exactly as `W` and `S` do, so a
player holding one of them need not know which permanents have a header.
`baylee_client_core::abilitysheet::step_down` and `step_along` are the
arithmetic.

The sheet owns the keyboard while it stands, *after* an armed deed and before
the card cursor. That order is the arming rule seen from the other side:
arming is where choosing ends, so a confirm key that reached the sheet instead
would pick a second ability rather than send the first.

**The sheet takes no key it was not offered.** It reads the keyboard only
while nothing else is typing — the zone dialog's filter box is the case that
exists — because the digit path drains the whole key queue rather than the
digits alone, so a sheet that read unconditionally would eat the letters going
into that box and open an ability with the digits.

## The cast chooser

A card in hand with more than one way to be **cast** opens the ability sheet's
sibling, in the prompt bar rather than beside the card: the same chooser the
engine's own `ChooseCastMode` opens, asked one step earlier because this
client is what floats the mana and the engine cannot count a spell's ways
until it is floating (`docs/client.md` §"Which way to cast it is asked before
anything is tapped").

The keys are the ability sheet's, one dimension shorter. `W`/`S` and `A`/`D`
all walk the single column and wrap; the primary key, confirm and the activate
key take the row the cursor is on; `Esc` puts the chooser away with nothing
said. Clicking a row is the same press through the same function.

**A row arms rather than sends**, which is §Arming's rule and not a second
one: a spell on the stack is the least undoable thing in the game, so the
press that answers *which way* leaves the deed standing in the bar and the
next press is what pays for it. The chooser closes on that first press, the
way the ability sheet closes when one of its rows arms.

One way is not a question and no chooser opens — the click then arms what it
always armed, in two presses rather than three.

**A spell that chooses more than one mode ticks** ("choose one or more",
"choose two", spree; `docs/client.md` §"Which way to cast it is asked before
anything is tapped"). Its rows are its modes, each with a box, and a last row
that casts what is ticked and carries the `Enter` cap instead of a digit. The
keys are this sheet's own (in §"The zone dialog" `Enter` takes a card): a digit
ticks or unticks the mode on its row and casts nothing, so several digits in a
row tick several modes; `Space` and the activate key tick the row the cursor
is on, or press it when it is the cast row or another way to cast; `Enter`
casts what is ticked, and with nothing castable ticked holds the frame and
does nothing. `W`/`S` and `A`/`D` walk every row, the cast row included. A
mode that cannot join what is ticked (a third mode of "choose two", a mode
with no legal target) is drawn dim and refuses the tick. The cast row arms,
as every row here does, and the next press pays. `Esc` puts this client's
own chooser away with its ticks; the engine's own cannot be put away.

While it stands it holds the **whole** prompt bar: the pass and skip-turn
answers are not drawn under it, because those answer the priority window it
was opened inside and not the question on the headline — and the keys already
went to the chooser, so the bar was drawing a primary button the keyboard
would not press. `Esc` is therefore the one way past it that is not an answer,
which is the rule the ability sheet and every dialog here already follow. A
click on **another card** also puts it away — §Arming's change of mind — and
takes the way that was chosen with it, exactly as `Esc` on an armed deed does.

And a row **reads like the ability sheet's**, which is the whole of what makes
the two siblings rather than lookalikes: a mode and an alternative cost are
printed sentences, so the row carries the card's own words in the player's own
language instead of "Mode 2" — `docs/client.md` §"Which ability is on the
stack" has the table that answers it.

## The zone dialog

While the dialog holds a question, or its search box holds the keyboard, every
key is the dialog's and none reaches the table behind it
(`input::zone_keys`). A pile that is only looked at holds nothing up: `Esc`
takes the keyboard out of the box, the dialog stays, and the keys are the
table's again. The keys below are fixed. They are no actions of the key map,
because a letter in the dialog is always the search box's: none of them is a
deed here, wherever the keyboard stands.

| In the dialog | Keys |
|---|---|
| Walk the cards; from the search box, go to the first one | `↑` `↓` (in the grid also `←` `→`), `PgUp` `PgDn`, `Home` `End`; from the box also `Enter` |
| Go from the box to the cards, to "take none", to the answer and round again | `Tab` / `⇧Tab` |
| Show the next pile alone, or the one before | `Ctrl`/`Cmd` + `PgDn` / `PgUp` |
| Take the card, or let go of it. Where one card is the whole answer, a second press sends it | `Enter` |
| Send the answer | `Ctrl`/`Cmd` + `Enter` |
| Show the card large, and away again | `Space` |
| Take the last change back (outside the box, which keeps the key) | `Ctrl`/`Cmd` + `Z` |
| Turn the order round / the order the cards lie in | `Ctrl`/`Cmd` + `R` / `Ctrl`/`Cmd` + `0` |
| Large, and back | `Ctrl`/`Cmd` + `↑`, or a double press on the head |
| The statistics beside the list | `Ctrl`/`Cmd` + `I` |
| Start comparing with the card under the cursor, add it while gathering, or remove it in the comparison | `Ctrl`/`Cmd` + `D` |
| While gathering, name the card without taking it. With two or more side by side, take the card or show it large as in the list | `Enter` to name or take, `Space` to show |
| Return to the list for another card, up to four at a desk and two on a phone | `+` |
| In two lists, cross from the edge of one to the other | `←` / `→` |
| Unfold the cards the question does not take | `Ctrl`/`Cmd` + `E` |
| The assistant beside the list, where it can be asked; its field then has the keyboard, and `Enter` in it sends the question to it | `Ctrl`/`Cmd` + `J` |
| Against the left, right or lower edge, and off it again | `Ctrl`/`Cmd` + `⇧` + `←` `→` `↓` (with words in the box, `←` `→` select there) |
| Move a card of an order that is taken up; past the end of its pile it goes on into the next | the arrows |
| A card that is carried back to where it was; until it lies somewhere no other key does anything | `Esc` |
| Out of the field → end gathering or comparing → the large card away → the card taken up put down → what stands beside the list away → the dialog aside | `Esc` |

### The sheet a question opened

**`Space` answers nothing here.** At the table it passes, in a rhythm a search
arrives in the middle of, and a press meant for the table once threw a search
away. **Taking none has no key of its own.** It is a button the keyboard goes
to with `Tab`, and where there was a card to take it asks back once. **`Esc`
never takes a choice back**: it puts the question aside with everything chosen
kept, and at the table it brings the question back
(`docs/client.md` §"While a question waits").

A question whose keys these are is one `Browser::answers_here` says yes to: the
dialog was opened for a choice (`Browser::follow` is the only door that does
it), the choice is this seat's, and it has bounds. A tap on a pile is refused
while one stands, since it would hand the dialog to the pile. The sheet of the
triggers draws in the same place and has its own keys (*Confirm / pass* in the
first table, and `docs/client.md` on it).

A controller's directions go from control to control and *Accept* presses the
one they stand on; *Send* sends, *Undo* takes the last change back, and *Back*
ends a comparison first, then puts the question aside and brings it back.

## Mouse

Hovering a card lifts it and shows the large tooltip (cursor shared with WASD
— one highlight, never two); clicking arms a playable card (a second click
plays it) or selects it for the pending choice; chosen cards stay raised /
accent-framed until the choice is answered.

While the tooltip is up, two held keys show more of its card, and neither is
in the keymap because neither is an action: **`Shift`** turns a card over to
its other face, or rotates a flip or an Aftermath card to its other half (a
card with neither turns to the printed back), and **`Alt`/`Option`** (or
`Cmd`) shows the alternate view, the card's rules text set in type where the
picture is shown and the picture where the text is. The tooltip names `Shift` in a small pill
under a card that has another face or half, and wears no key hint otherwise
(owner, 12.11.2026); this paragraph is where `Alt` is written down.

On touch, hold a card in the hand, on the battlefield, in a stack row or
in a choice tile for 380 ms to read it. Slide sideways while holding to see
the other side, then slide back to return. A slide before the preview opens
scrolls the hand. Release closes the preview without playing or choosing
anything. On a battlefield pile, releasing a stationary hold also fans the
pile or advances to its next page. Two fingers on the felt zoom and pan.

Over a Tower relic's detail overlay, held **`Shift`** shows the item's level
ladder instead (`docs/client.md` §"The Tower item overlay, and its levels");
the overlay's foot names the key. While a ladder stands it claims Shift, so a
card preview open at the same time stays as it lies.

A card in hand can be lit two ways. **Gold** is the engine offering it: the
mana is floating and one click casts it. **Indigo** is the client offering to
tap for it: the mana is not floating, the lands to make it are, and one click
taps them and then casts. Nothing is spent that a player would want to decide
— Phyrexian mana is paid with life only where the player switched its symbol
to life on the pay row (a press on it, or `Q`), and `{X}` is never guessed at — and
if anything about the board changes mid-way the taps stop and the turn comes
back with a line in the prompt bar saying why (see `docs/client.md`
§"Tapping lands for a spell"). Tapping a land by hand still works and always
did; this only removes the requirement. Every seat's bar is written on that
seat's own mat, on the shelf along the edge of the board it describes, and
clicking it switches board views (or points at that seat, while a choice is
asking for a face). Every step of the turn (Untap, Upkeep, Draw, Main 1,
Begin Combat, Attackers, Blockers, Damage, End of Combat, Main 2, End Step,
Cleanup) has its own tile on that bar; a click moves it on: dim, lit, red.
Fast-forwarding is `Tab` and `⇧Tab`, which have no buttons of their own.
Clicking your own permanent activates what it is offering: one ability arms
straight away (or goes through, if it makes mana), several open the ability
sheet on the card itself. The prompt bar carries the answers for
whatever is pending, including combat's "Attack"/"Block", "Aim next" and
"None" — the commit appearing only once something is declared, and "Aim
next" only where there are two or more defenders or attackers to aim at. The hand bar scrolls horizontally
with the mouse wheel.

### Inspecting the table without playing a card

Start a two-finger gesture on the table, clear of the HUD. The point
between the fingers follows the gesture during a pinch or a drag. Neither
release plays a card. A middle-button drag on the table pans on desktop
and a `Ctrl` middle-button drag up or down changes magnification. Neither
the wheel nor a left drag steers. Changing seat, arrangement or window size
restores automatic framing.

To inspect a group, hold on it or right-click. Up to five members move out
of the pile at once, each with its own print and target. The remaining pile
keeps its count. Repeat on the pile for the next page, then to close. A
right-click or hold on an individual member closes it immediately. `Esc`
closes a fan once higher-priority overlays are dismissed. When composing
chat, the chat's right-click card link takes precedence.

### Why the arrows and wheel stay with the interface

It went in three removals, each one an owner report, and they are worth
reading together because the last only makes sense as the end of the series.

**The orbit**, first. A left drag turned the table, and the left button is
also the button that plays cards, so every click that travelled a pixel
turned the table a little — and worse, it switched the automatic framing off
for the rest of the session, because `table::frame_table` followed its own
shot only while the rig still equalled it exactly. Yaw and tilt are not
controls a hand should have anyway: every seat's bar is drawn upright on its
own mat, so turning the table only makes "which side am I on" ambiguous, and
`table::CAMERA_LEAN` is a measured trade rather than something a hand aims.

**The zoom**, next. The wheel had to be arbitrated against every scrolling
panel in the interface, and the referee did not hold at the surface it
mattered at (*„mit dem Rad scrollen scheint sich mit dem Kamera Zoom-In/Out
zu streiten"*). The capability went rather than the referee, and the pinch
with it.

**The pan**, on 14.09.2026, and with it the whole of the thing: *„Generelles
Camera Movement kann weg (also nicht nur die Maus Controls, sondern auch die
Keyboard Controls)"*. The report under it is what makes this page the right
place for the story — the arrows drove the table while a **text field** had
the keyboard. Every key on this page goes through `Fired::of` and stops at
`zone_keys` when a box is typing; `input::camera_controls` read `KeyCode`
directly, so it was the one route around that guard, and shift-arrow in the
zone dialog's filter panned the board instead of extending a selection. The
system is deleted.

The new inspection gesture keeps these boundaries. `frame_table` still fits
the table or the chosen seat into the space left by the hand and panels.
The close-up applies after that fit and never becomes a saved preference.

## The end screen

The verdict sheet is the one screen whose keys are not the duel's.
`DuelSet::Input` runs only in `DuelPhase::Playing`, so by the time the sheet
is up every binding above is off — which for a while meant the sheet could be
reached with a keyboard and not left with one, the only screen in the client
with no exit. `lobby::systems::leave_keys` answers there instead, and it reads
the buttons that are **actually drawn** rather than a list of its own, so a
key can never take a way out the sheet does not show.

| Action | Default | What it does |
|---|---|---|
| The click / confirm | `Enter` / `Space` | presses the lead answer, the first on the sheet: *play again* at a gateway's table, *back to the draft* after a draft's match, else *watch replay* or *back to the lobby* |
| Cancel | `Esc` | always the way back to the lobby |

A replay's end sheet leads with *Watch again*; `Esc` is *Back to replays*.

It lives in the lobby plugin and not in `input.rs` because the verdict is the
duel's to say and the way *out* is the shell's: `DuelPlugin` is embeddable in
an application with no lobby behind it, and there the sheet's exit row stays
empty. Reading the row is what makes both cases one rule.

## A replay

While the table plays a replay (`Duel::replay`, `docs/client.md`
§"Replays") five of the table's actions mean the replay's thing and the live
handler is handed them stripped (`keys::REPLAY_BORROWS`); seven actions of
its own resolve to nothing at a live table, and are removed in
`Keymap::legacy()`. Resolved in `keys::replay_asks`, sent by
`hud::replay_bar::replay_keys`.

| Action | Default | Notes |
|---|---|---|
| Play / pause | `Space` | `Confirm`; over the end sheet it stays the sheet's lead answer |
| Next phase / next turn | `Tab` / `Shift+Tab` | `NextPhase` / `NextTurn` |
| One moment back / on | `←` `↓` / `→` `↑` | `NumberDown` / `NumberUp`; `PgUp`/`PgDn` keep the stack sentence |
| A turn back / on | `Shift+←` / `Shift+→` | `ReplayTurnBack`, `ReplayTurnForward` (mid-turn, back is the turn's start) |
| Start / end | `Home` / `End` | `ReplayStart`, `ReplayEnd` |
| Slower / faster | `-` / `=` | `ReplaySlower`, `ReplayFaster` (0.5×, 1×, 2×, 4×, 8×) |
| Perspective | `V` | `ReplayPerspective`: your seat, the table, all hands (what the source offers) |
| Stop waiting for a tape | `Esc` | while it is being made |
| Leave | the game menu's *Leave replay* | `Esc` keeps its live rungs and never leaves |

The player's games are the book's Games chapter, `3` from the lobby
(`ShellAction::GoReplays`); in the open book the digits are its bookmarks. `/`
goes to the chapter's search. Settings is `Ctrl+,` (`Cmd+,` on macOS, `ShellAction::OpenSettings`).
On Ranked play and Tower Echoes, `Esc` dismisses any open inner drawer/popover
first and then returns to the previous screen, matching their Back buttons.

## Rules

Every `Pending` variant is operable without a pointer device; focus is always
visible; no action requires drag-and-drop (drag has a keyboard equivalent).
Unbinding an action is allowed — a pointer can still reach everything.

A run of equal triggers (`docs/client.md` §"Answering a run of equal triggers"):
`E` or a click aims the next one, `Space` sends what is aimed, all of them where
hits on the one target named add up, `Shift+Enter` (rebindable in Settings) does
the same, and `N` is "Don't" for those without a target. `Space` with nothing aimed
does nothing.

### Baylee's remembrance book

Left/Right changes photos, or the focused chapter bookmark. Alt+Left/Right
changes chapters without wrapping. Home/End on bookmarks selects the first/last
chapter; on the reading column it scrolls to the beginning/end. PageUp/PageDown
scrolls the writing. Enter opens the focused photo. In the photo viewer, +/−
zooms, 0 fits, and Escape returns to the same book/photo; a second Escape returns
to the cloud. Tab stays within the active modal. Controls never enlarge on hover.
