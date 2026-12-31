# Inspecting the board and watching a replay

[Documentation](../README.md) › [Controls](../keyboard-map.md)

**What this is.** Pointer actions, results and replay keys. **For** players and input developers.

**In short.** Inspect a card before playing it. In a replay the controls move through the record. They cannot answer for a seat.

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
(owner); this paragraph is where `Alt` is written down.

On touch, hold a card in the hand, on the battlefield, in a stack row or
in a choice tile for 380 ms to read it. Slide sideways while holding to see
the other side, then slide back to return. A slide before the preview opens
scrolls the hand. Release closes the preview without playing or choosing
anything. On a battlefield pile, releasing a stationary hold also fans the
pile or advances to its next page. Two fingers on the felt zoom and pan.

Over a Tower relic's detail overlay, held **`Shift`** shows the item's level
ladder instead (`docs/client/choices.md` §"The Tower item overlay, and its
levels"); the overlay's foot names the key. While a ladder stands it claims
Shift, so a card preview open at the same time stays as it lies.

A card in hand can be lit two ways. **Gold** is the engine offering it: the
mana is floating and one click casts it. **Indigo** is the client offering to
tap for it: the mana is not floating, the lands to make it are, and one click
taps them and then casts. Nothing is spent that a player would want to decide
— Phyrexian mana is paid with life only where the player switched its symbol
to life on the pay row (a press on it, or `Q`), and `{X}` is never guessed at — and
if anything about the board changes mid-way the taps stop and the turn comes
back with a line in the prompt bar saying why (see `docs/client/mana.md`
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

## The end screen

The verdict sheet is the one screen whose keys are not the duel's.
`DuelSet::Input` runs only in `DuelPhase::Playing`, so by the time the sheet
is up every binding above is off — which for a while meant the sheet could be
reached with a keyboard and not left with one, the only screen in the client
with no exit. `lobby::systems::leave_keys` answers there instead, and it reads
the buttons that are **actually drawn** rather than a list of its own, so a
key can never take a way out the sheet does not show.

| Default | Action |
| --- | --- |
| `Enter` / `Space` | **The click / confirm**. presses the lead answer, the first on the sheet: *play again* at a gateway's table, *back to the draft* after a draft's match, else *watch replay* or *back to the lobby* |
| `Esc` | **Cancel**. always the way back to the lobby |

A replay's end sheet leads with *Watch again*; `Esc` is *Back to replays*.

It lives in the lobby plugin and not in `input.rs` because the verdict is the
duel's to say and the way *out* is the shell's: `DuelPlugin` is embeddable in
an application with no lobby behind it, and there the sheet's exit row stays
empty. Reading the row is what makes both cases one rule.

## A replay

While the table plays a replay (`Duel::replay`, `docs/client/replay.md`
§"Replays") five of the table's actions mean the replay's thing and the live
handler is handed them stripped (`keys::REPLAY_BORROWS`); seven actions of
its own resolve to nothing at a live table, and are removed in
`Keymap::legacy()`. Resolved in `keys::replay_asks`, sent by
`hud::replay_bar::replay_keys`.

| Default | Action |
| --- | --- |
| `Space` | **Play / pause**. `Confirm`; over the end sheet it stays the sheet's lead answer |
| `Tab` / `Shift+Tab` | **Next phase / next turn**. `NextPhase` / `NextTurn` |
| `←` `↓` / `→` `↑` | **One moment back / on**. `NumberDown` / `NumberUp`; `PgUp`/`PgDn` keep the stack sentence |
| `Shift+←` / `Shift+→` | **A turn back / on**. `ReplayTurnBack`, `ReplayTurnForward` (mid-turn, back is the turn's start) |
| `Home` / `End` | **Start / end**. `ReplayStart`, `ReplayEnd` |
| `-` / `=` | **Slower / faster**. `ReplaySlower`, `ReplayFaster` (0.5×, 1×, 2×, 4×, 8×) |
| `V` | **Perspective**. `ReplayPerspective`: your seat, the table, all hands (what the source offers) |
| `Esc` | **Stop waiting for a tape**. while it is being made |
| the game menu's *Leave replay* | **Leave**. `Esc` keeps its live rungs and never leaves |

The player's games are the book's Games chapter, `3` from the lobby
(`ShellAction::GoReplays`); in the open book the digits are its bookmarks. `/`
goes to the chapter's search. Settings is `Ctrl+,` (`Cmd+,` on macOS, `ShellAction::OpenSettings`).
On Ranked play and Tower Echoes, `Esc` dismisses any open inner drawer/popover
first and then returns to the previous screen, matching their Back buttons.
