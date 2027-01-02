# Default actions

[Documentation](../README.md) › [Controls](../keyboard-map.md)

**What this is.** The bindings offered before you change them. **For** players and input developers.

**In short.** Check which sheet is open before pressing a key. The same key can have a narrower meaning inside a question or a text field.

## At the table

| Action | Default |
| --- | --- |
| The click (card under cursor → phase toggle → pass). In the zone dialog it takes the card ([zone controls](zones.md)) | `Enter` |
| Confirm / pass (takes up a row on the sheet of the triggers, and does not declare an empty attack or block). In the zone dialog it only shows a card | `Space` |
| Undo the last local change to attacks, blocks, targets, discards or a numeric choice. A whole pile is one change. The current question stays open and nothing is sent. Text fields take precedence. | `Ctrl+Z` (`Cmd+Z` on macOS, using the active layout) |
| While a payment is drafted (an armed spell or ability that taps for its mana, or this seat's CR 605.3a window): Pay — the chosen taps and the suggestion's, as one `PayWindow` in a window. A click (or `Enter`/`E` with the keyboard's card cursor on it; the pointer resting on a land is no cursor, so `Enter` after a correction by mouse pays) on a source that taps strikes it, on any other source of the payment chooses it, its colour settled where one answer will do | `Space` / `Enter` |
| Cancel: a corrected payment draft back to its suggestion (nothing was sent), then the armed deed, then the last target clicked for a trigger (its card's preview is still up), then preview, then cards another seat revealed (one reveal a press), then the game menu, then the game log, then a card of an arrangement taken up, then the zone dialog (closed, or a question's put aside), then phase selection, then a corrected draft in this seat's payment window back to its suggestion (all at once; nothing was sent), then half-built answer on the table, then a visit (home), then — only while the view names a cast (`PlayerView::casting`: its own questions and its payment window) — the cast itself (CR 734; the shelf's last answer "Abbrechen" / "Cancel cast" is the same door) | `Esc` |
| Put away the visible reveal or notebook | `Esc`, Done, the cross or swipe down |
| Read the preceding or following reveal, including those dismissed this turn | `←` / `→`, left / right shoulder or swipe sideways |
| Put away every waiting reveal | `Alt+A` |
| Fold a reveal to the pill or reopen it | `Alt+M` |
| Open Seen or switch between all sightings and cards certain to be in hand | `Alt+G` |
| Cycle through the types in the statistics and the unfiltered list, forward or back | `Alt+F` / `Alt+Shift+F`. On a controller, reach the sheet with the shoulders (hold the left trigger while paging is available), then move to the type and press Accept |
| Select a seat while reading Seen | `Alt+1` through `Alt+8` in seat order |
| Switch between list and pictures | `Alt+L` |
| Scroll the reveal or notebook | `Page Up` / `Page Down`, wheel or drag the column |
| Pin or release the first card of a reveal | `Alt+P` |
| Move through a long reveal or notebook in display order, then pin or release that row | `Alt+↑` / `Alt+↓`, then `Alt+P` |
| Show or hide reveal preferences | `Alt+O` |
| Cycle the display for other players or teammates with preferences open | `Alt+R` / `Alt+T` |
| Pin or release a card from the row | `Alt+1` through `Alt+6` |
| Send what is armed (a second tap on the card does the same) | `Enter` / `Space` / `E` |
| Move the card cursor (hand → own board → what a press does something with in own graveyard, exile, command zone or library top → opponents). Of a pile only the cards the table draws are stops; where one below them offers something, the cursor stops at the card that opens the browser, and the browser's cards are stops while it lists them | `W A S D` |
| Activate the card under the cursor (play / select); on a merged card, one more of it — or one fewer, on a card of ones already chosen | `E` |
| The whole merged card at once: declare, block or pick every permanent it stands for, as far as the choice takes (the pointer's `⇧`-click) | `⇧E` |
| Visit the next seat in ring order — the camera stands behind a teammate's seat and across from an opponent's (`VisitCamera::Auto`), no card moves (past the last: home) | `F` |
| Visit the previous seat in ring order | `⇧F` |
| Open the book from a player card in chat, contacts, the lobby or at the table, or for the seat aimed at or visited | `F4` or hold the left trigger and press View |
| Back to my seat (also `Esc` when nothing else is open, my own chip, the visited chip again) | `H` |
| While I control other players (Mindslaver, CR 724.5): play from the next chair — my own, then each player I control, round past the end; its hand, mana and questions are shown (`CyclePerspective`; also a press on the controlled player's chip, and mine to come back; a chair chosen so holds until the next decision; `docs/client.md` §"Playing another player's turn") | `U` |
| Choose the table's arrangement (DESIGN-v8): the menu under the top-left pill; while it is up every key is the menu's — `↑` `↓` (or `W` `S`) walk the rows, `Enter`/`Space` choose, `1`–`9` choose a row, `Esc` or `P` shut it | `P`, the pill, or the game menu's row |
| The next arrangement offered here (the pill flashes its name) | `⇧P` |
| Arrange the free table's boards: the pointer moves, sizes and turns each board — its body, a corner, its knob; `Shift` held turns in 15° steps; a double click puts a board back — and the table's own presses answer nothing until it is pressed again, `Esc` or *Done*. Only at a free table | `M`, or *Bretter anordnen*, the arrangement menu's last row |
| While a payment with Phyrexian mana is drafted: pay one more symbol with 2 life, from the left, then none again (`PayLife`; also a press on the symbol in the pay row; `docs/client.md` §"Colour or 2 life") | `Q` |
| Open or shut the hand's drawer on a phone (DESIGN-v8 WA11; also the tab on the actions bar, tapped or swiped). For an administrator who follows a game: every hand away, as a spectator sees the table, and back | `I` |
| Fold the question's sheet to its pill at the window's edge, or open it again; the question stands, and the table under the pill takes every pick (also the sheet's fold control and a press on the pill) | `X` |
| Aim the next attack (or block) at the next defender; at a question that can name a player ("target player", "any target"), walk what it offers, and `E` takes the one aimed at | `C` / `⇧C` |
| Declare nothing — no attackers, or no blockers | `O` |
| Show a card's text instead of its art (while held) | `Cmd` / `Alt` |
| Keep the card text on (latch, persisted) | `T` |
| Open the zone dialog (graveyards, exile, the stack) | `G`, a tap on the top card of a pile, or on the one left under the hand a hover lifts off (unless that card is lit: then the tap casts it), or the tray's button |
| Minimise the zone dialog into the tray (the same three doors, and the button on its own head). One a question opened is put aside behind a bar with everything chosen kept, and answers nothing until it is back (`docs/client/zones.md` §"While a question waits") | `Esc` (after the search box) / the button / a press beside a question's dialog; `G` where the box has let the keyboard go |
| Bring back a question put aside | `Esc` / `G` / a press on the bar |
| Open the game log, or shut it | `L`, the tray's scroll, or the cross on its head; `Esc` shuts it |
| Log assistant, at the table and on the result sheet | `Ctrl`/`Cmd` + `P` toggles preview, with the same modifier `PageUp` and `PageDown` page through it. `Ctrl`/`Cmd` + `1`…`3` fills an empty draft. `Enter` asks the question. A wider excerpt requires an explicit press. `Esc` closes. |
| Move the zone dialog, or put it against an edge (the outline shows where) / resize it. Remembered for each kind of question and for looking round | drag its head / its bottom-right corner |
| Inspect the battlefield and pan the view | Pinch or drag with two fingers on the table. On desktop drag with the middle button, holding `Ctrl` to zoom vertically. `H` restores the automatic view. |
| Fan out identical permanents | Right-click or hold on the pile. Repeat on the pile to page through it, or on an individual card to close it. |
| Select a step tile (the seat bars' keyboard cursor) | `⇧W` / `⇧S` |
| Fast-forward to next phase (decisions still yours) | `Tab` |
| Fast-forward to the next turn | `⇧Tab` |
| Number choices (X) | arrows, digits, `⌫` (or the `−`/`+` buttons) |
| The order of triggers: walk the rows, take one up and put it down, move it, send | `W`/`S` or the arrows, `Space`, `W`/`S` or the arrows while it is up, `Enter` |
| The order of triggers, only while its sheet asks (`input::trigger_keys`; read as characters, so no rebinding): the row taken up to that place, or the cursor to it; to either end; back a change, forward again; reverse, as last time, as they came, by card, optional first, with targets first, my life gain first; group by ability; how far the answer reaches; the counts; fold to the bar and back; send an order the sheet warns of | digits (two within 0.9 s make one number); `Home` / `End`; `Ctrl+Z`, `Ctrl+Y`; `R`, `L`, `C`, `K`, `O`, `T`, `H`; `G`; `M`; `I`; `X`; `⇧Enter` (plain `Enter` takes the suggestion where the order shown loses for certain). Folded to its bar only `X` and the keys that send do anything |
| Scroll the sentence of the stack entry the cursor (or the pointer) is on, while it runs over its box: a line / a box less a line (the arrows are the number's first while one is being chosen) | `↑` `↓` / `PgUp` `PgDn` (`TextPageUp`/`TextPageDown`) |
| Pick a row of the ability sheet (the digit drawn on it) | `1`–`9` |
| Walk the ability sheet: its column / its mana pips | `W` `S` / `A` `D` |
| Turn the ability sheet's page | `0` |
| Mulligan keep / bottom | `K` / `B` |
| Roll the planar die at the cost shown on the plane, while offered | `Shift`+`J` |
| Yes / no; `N` is also *Don't pay* in a payment window that pays for no cast (an echo, a tax), pressed twice: the first press says that the card's consequence follows; and "Don't" where a trigger may go without a target, and the answer that takes none where a question offers cards and none of them has to be taken (`Space` and `Enter` wait for a card there) | `Y` / `N` |
| Remember this answer: this turn, this game, this deck, always, off (the bookmark beside the answers) | `⇧R` |
| Take over from a remembered answer: hold any key to keep it waiting, `Esc` or *Stop* to answer everything yourself this turn | `Esc` |
| Let the stack resolve (stop asking me) | `F6` |
| Nothing more this turn (stop asking me) | `F7` |
| Ask me again (cancel a hold) | `F6` / `F7`, or the way out on the shelf |
| Auto-pass turns / auto-pass stack (standing switches, on until pressed off; only priority, never a decision. See [automation](turn.md)) | no key until one is bound (`AutoPassTurns`, `AutoPassStack`; Settings → Keys, group Phases); the two switches at the shelf's right end, or Settings › Gameplay › Automation |
| Keep the reveal ready (only the hidden Traitor, off at the start of each game) | bind `KeepRevealReady` under Phases or press the eye beside the pass switches. The others see who they are waiting for. |
| Report a problem: the report form, over the lobby or the table; while it is up every key is the form's, `Esc` shuts it, `Ctrl`/`Cmd`+`V` pastes | `F8`, the table's corner button or game menu row, or the lobby's button |
| Settings over the table: the settings screen's own sections that leave the table where it is; while it stands every key is the screen's: Tab and the arrows walk it, `Enter`/`Space` press, its search and a row being rebound type, and the table, the chat's `/` and `R` and a replay's keys hear none; `Esc` empties the search, closes a sheet, then puts it away (a report form over it has its `Esc` first) | the game menu's row |
| Report sheet (window B): Tab walks kind → text → Attachments (and its rows while open) → What is sent → Copy as text (nowhere only) → Close → Send; the confirmation Back → Send now. `Ctrl`/`Cmd`+`Enter` sends from the text, `Enter` is a line break. `#` + a letter or `@` + a character opens suggestions (field behaviour, a text change, so `AltGr`+`Q` typing `@` fires nothing): `↑`/`↓` move, `Enter`/`Tab` take, `Esc` puts them away, a second `Esc` closes the sheet (draft kept) | in the report sheet |
| Chat at the table (beta.8): only its button stands there; the button opens and shuts the window over the table and gives the box the caret. No key of the game's is taken before that, or before `/` (by the character) with `/` typed; `R` with `/r <last whisperer> `; `Ctrl`/`Cmd`+`Enter` empty. `Enter` stays the game's (`Primary`) until the box has the caret. While it does, every key is the box's but the F-keys: `Enter` sends (or takes a suggestion), `⇧Enter` a line break, `Esc` puts the suggestions away, then shuts the window (the draft is kept; in the lobby it lets go of the keys), `Tab`/`⇧Tab` take a suggestion or go to the next or last tab one can write on (Lobby, Table, Team, each group, each person); the box writes to the tab shown and names it, `Ctrl`/`Cmd`+`Tab` the next unread conversation, `↑` in an empty box recalls the last failed message to this recipient, `↑`/`↓` otherwise walk suggestions or sent lines, `Alt`+`1`…`9` the tabs in their order, `Alt`+`↑` the chat's own buttons (next row). A right-press on a card while the box has the caret links it. `Action::Friends` (unbound) opens the friends drawer | at a table with a social session; Settings → Keys, group Chat |
| The chat's own buttons: `Alt`+`↑` in the box puts the keyboard cursor on them, and until it is let go every key is the chat's. It starts on the tab shown. `Tab`/`⇧Tab` walk what is drawn: the rail (`←`/`→` between conversations, also when the rail runs across the top at the table), All conversations, the older tables, close (in the waiting room: fold), then an open list's back, delete and rows; `↑`/`↓` the rows, `Enter`/`Space` press; a tab pressed shows it and gives the box the caret. `Delete` or `Backspace` on a person's tab closes it; on an older table's row it asks, once more deletes that table's chat. `Esc` goes back a step (the question, the table read, the list) and then gives the keys back, `Alt`+`↓` goes back into the box. A press elsewhere, or the chat shut, gives them back too (`social::window::stops`) | wherever the chat's box has the caret: at a table and in the lobby |
| What the table has against a deck, in the waiting room: the focus on the gold tab at the deck opens it (`room::seat::reasons`) | `Enter`/`Space` keeps it open or puts it away, `Esc` puts it away before anything under it hears the key |
| In the contacts search, `↑` and `↓` move between results, `Enter` opens the selected conversation or sends the request for a full handle. `Esc` releases the keys. | contacts drawer |
| A call with a friend, while there is one: `Ctrl`/`Cmd`+`Shift`+`A` answers, `E` declines, hangs up or puts its end away, `M` the microphone, `K` the camera, `C` walks its buttons (`Tab` and the arrows, `Enter`/`Space`, `Esc` back one step). Over the whole glass `Tab` walks them too and `Esc` makes it a window again. No other key is the call's (`docs/client/calls.md`) | everywhere, also in a text and at a table |
| The reply icon below the close button on a desktop whisper or group notice opens a one-line field. `Enter` sends to the conversation on that card, `Esc` cancels. The chat window keeps its draft. | lobby only |
| On a phone, tap a message notice to open its conversation. Swipe up or sideways to dismiss the notice. | lobby or table |
| The chat button in the header opens the window at the lower left and gives the box the caret. The friends button opens the drawer. The same keys work in the box as at the table. | lobby, deck builder |
| The ban lists' page (from the deck check or a table's choice of list): the caret starts in its search; `Tab` walks close → formats → search → the source's link → Close, the arrows walk the formats; `Esc` clears the search, then closes the page and brings back the sheet it was opened from | in the page |

## Lobby, builder and Tower

| Action | Default |
| --- | --- |
| Create or edit a table. `Tab` walks the questions, the arrows walk the answers of one and choose what they land on, `Space` switches a mode, and `Enter` opens the table. Focusing starting life or decision time selects the value: there `Enter` confirms just that number and keeps the page open. A controller steps by place and chooses with its lower button; its bumpers walk the questions and its upper button opens the table | `Tab`, `⇧Tab`, arrows, `Space`, `Enter` |
| Carry a card between the catalog, deck, sideboard and commander, a pick to the pool, a deck to a folder or a host's seating assignment to another seat. The buttons and their keyboard and controller actions stay available. | Drag with the primary button or hold a finger still for 180 ms before moving. Move sooner to scroll. `Esc` or release outside to cancel. |
| Booster draft, the door: `Tab` walks parts, search, sets, seats, password and Create; the arrows walk the tiles by row and column; `Enter` chooses a set, and in the password box it creates the pod or, asked for a locked pod's password, joins it. On the chosen set's cards the arrows walk and `Enter` shows one large. `/` goes to the search. `Esc` leaves the password box or closes its question, puts the card down, then closes the sheet, then the page | the draft's page before a pod |
| Booster draft, the pack: the arrows choose a card by row and column; `Enter` takes it (the first `Enter` chooses, where nothing is chosen); `Space` shows it large and puts it down again; `P` opens and closes the pool where it is a sheet. `Tab` reaches the last pick and the pool, where `Enter` shows a card large and puts it down again; the same in the deck that was handed in. `Esc` puts away the sheet, then the large card, then the choice, then the page; the draft goes on. Digits choose nothing: they stay the lobby's | while packs go round |
| Deck builder: import a deck / export this one (`docs/play/deck-format.md`). In the import dialog `Ctrl`/`Cmd`+`V` pastes and `Enter` imports (asking first where something would be lost: `Enter` again imports, `Esc` goes back; or closes a finished import); with the caret in its search `Enter` takes the first card found (`⇧Enter` to the sideboard) and `Esc` goes back to the list; in the export dialog `←` `→` choose the format, `Ctrl`/`Cmd`+`C` copies, `Ctrl`/`Cmd`+`S` saves; `Esc` closes either | `Ctrl`/`Cmd`+`I` / `Ctrl`/`Cmd`+`E`, or the builder bar's buttons |
| The assistant (`docs/client/assistant.md` §"The assistant"; only where Central offers it). In the deck builder the shortcut (`ShellAction::Assist`) or the wand beside the search opens its popover with the caret in the prompt, and closes it again; `Enter` in the prompt sends, `Esc` cancels the running job, else closes the popover. Atop the Create-table form `Enter` in the assistant's prompt sends it (not the form), and `Esc` cancels a running job before it closes the sheet. Tab walks the wand, prompt, tiers (arrows between them), Create filter or Cancel, the close mark, and Undo on the line an answer left | `Ctrl`/`Cmd`+`J`, `Enter`, `Esc` |
| Deck builder, the card window (a row's body, `Space`, its picture or ⋯ › Choose printing…): `Enter` presses the focused control (from the window, Add to deck or Apply printing); `⇧Enter` adds to the other zone from any stop (the kit never takes `⇧Enter` for the focused control); `←` `→` the previous or next card of the list it came from, or the printings while the strip has the focus (`Home` `End` `PageUp` `PageDown` there too); `+` `−` the main count, with `Shift` on the keypad the sideboard's; `F` turns a two-faced printing; `C` sets or clears the commander; `Esc` closes it, never the builder | `Enter`, `⇧Enter`, `←` `→`, `+` `−`, `F`, `C`, `Esc` |
| Tower equipment: open or close the item drawer. While open, Tab walks own equipment, opponent equipment, supplies and Close; arrows choose within each group. Enter opens an available item's normal ability chooser (or, if an ability is already armed, closes the drawer and activates the armed ability); Escape closes the drawer without answering the game underneath. | `⇧I` (rebindable), Tab, arrows, Enter, Escape |
| Tower shop/overview/rankings: Tab walks the page's controls; arrows select within offer, item and leaderboard groups. Enter/Space activates the focused control. Confirmations begin on Cancel and contain Tab; Escape dismisses the confirmation first. | Tab, Shift+Tab, arrows, Enter, Space, Escape |
| Tower item overlay (any run item's detail, hovered or focused, in the shop, the bag or at the table): hold `Shift` to compare a relic's four levels, what each changes and adds; release to return. Not a keymap action (a bare modifier, like the preview's turn); walking back with `Shift+Tab` shows each focused relic's ladder while Shift stays down. | `Shift` (held) |

The keyboard controls the viewpoint via the keymap. `F` and `⇧F` visit seats
in ring order. With `VisitCamera::Auto`, a visit looks from behind a teammate
or across from an opponent. `H` returns to the whole table, closing any fan
and clearing a manual close-up. The arrow keys never move the camera.

## Arrows and numbers

A text field takes the arrows first. Route keys through `Fired::of` and
`zone_keys`. Keep the whole `TextBuffer` in `hud::BrowserGate` so moving
the caret or selecting text repaints the field even when no letters
change. Outside a field, `NumberUp` and `NumberDown` can scroll a stack
sentence or move through the layout menu when no number is being chosen.

A number is typed as well as stepped: a digit appends to what stands (`1`
then `2` reads 12), falls back to the digit alone when appending would leave
the offered range, and `⌫` takes one off. Twelve presses of `↑` is not a way
to say "X is my whole hand of lands".
