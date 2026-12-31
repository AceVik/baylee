# When the game ends

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The result, seat outcomes and final log. **Normative.** **For** players and table developers.

**In short.** Read the verdict and the reason each seat left. The result screen takes input as a unit so you cannot press a control on the table underneath.

## The end of a game

`elimination::Bursts` observes a previously active seat acquiring a public
`SeatView::loss`. Each new loss takes the last measured nameplate position
before the HUD rebuilds. A seat already out on first observation makes no
wave. Closing the table and jumping in a replay reset this history.
The inward spiral and the low swell start 780 ms before impact. One
sound covers simultaneous losses. A single loss pans towards the plate,
and a group plays in the centre. The verdict cue waits for the sheet to
start its reveal.

The light and the visible 3D cards share an impact time based on their
projected distance from the plate. A wave crosses 1.5 screen diagonals per
second. `table::sync_scene` detaches the existing faces by their last public
owner, including a card controlled by someone else. The temporary meshes
have no input and expire within 1.25 seconds of impact. The animation neither alters
the view nor uncovers a hidden card. Other seats can keep playing.

At a free-for-all with at least two survivors, `arrangement::roster`
removes the eliminated mats in turn order. `Regroup` holds the surviving
positions until 190 ms after impact, then eases the mats into the ordinary layout for the
new seat count over 540 ms. A second loss starts from those intermediate
positions. The camera, player strip, peeks and controls use that seated
roster. A team game retains its sides. A terminal view with fewer than two
survivors keeps the previous playable arrangement under the verdict.

An eliminated player at a continuing multiplayer table can choose *Keep
watching* (also the primary key) or *Leave the table*. Staying dismisses
the invitation and leaves *Stop watching* in the action row. The original
seat stays the reader even if another mat now occupies the near edge.
There is no new spectator ticket, reconnect privilege or shared hand.
The client silences outgoing seat traffic and keeps receiving the public
view, the log and the actual final result over the existing connection.
Stopping closes this stream without an account-wide departure.

`hud::finish` builds the sheet once on `OnEnter(DuelPhase::Finished)`.
The input shield appears immediately. When a wave is still travelling, its
clock sets the reveal of the sheet and its veil, beginning at 0.53 seconds
and overlapping the flight. A draw without a wave starts revealing right
away. Reduced motion skips the flight and both transitions.

The 1090 px sheet places a 32 px verdict, a Baylee landscape and public
seat statistics beside the interactive log. Each pane scrolls independently.
Below 838 UI pixels the panes stack without replacing the log. Spectators
get a neutral account of the result. A technical interruption has no winner.
On the way back to the lobby `arrival::return_trip` closes the same aperture
used on arrival. It sends a single close request at full coverage and
reveals the next scene after the duel reaches `Closed`.

### The verdict says who, the line under it says how

`interaction::verdict` was already there and already read the winner off the
prompt; `interaction::ending_reason` is its second half and answers *how* the
game was decided — one line per `EndReason`, and `None` for a draw, whose
only available reason is the verdict's own sentence written twice.

It takes **no seat**. The winner and everyone who lost read the same second
line, so "every opponent has left the game" would be true from exactly one
chair at the table and false from the others; the reason is a fact about the
table.

What a player actually wants after a loss — zero life, an empty library, ten
poison — is **not in that line**, because it is not about the table: it is
one seat's, and the view carries it per seat (`SeatView::loss`, with
`SeatView::house_answered` telling a loss to the clock from one played out;
#83). Deriving it from the last view's life totals instead would be the
client deciding a rules fact, which is the line `docs/architecture.md` draws.

### Under both, why each seat went out

`interaction::loss_lines` says one seat's loss: a line per `LossCause`, in
the second person to the seat that lost ("Your life fell to 0 or less") and
naming it to anyone else ("Bob#1a2b conceded"). Where the view records that
the house answered the seat's last decision it adds a second line: "Your
time ran out, and the house answered your last decision" for
`HouseAnswer::Clock`, "You were not connected, …" for `StandIn`. Together
the two are a game lost to the clock, the reading `docs/protocol/clocks.md`
§"Why a seat lost, and who answered for it" gives: `house_answered` freezes
at the loss, so it names the last decision before the seat went out. A seat
still in the game gets nothing, whoever answered for it.

Every line is in the past tense and claims only what the view records: the
rule that took the seat out, and who answered its last decision. Not how
the life was lost, not how many decisions the clock took, not whether the
player was really away (`StandIn` is a missing socket, so it says "not
connected").

`interaction::table_losses` puts the reading seat's lines first and then
every other seat's that is out, in seat order, named through `seat_name`.
Every seat's and not only the reader's, because a loss is public: the winner
of a duel has as much reason to read "Bob#1a2b conceded" as the loser has to
read their own line. The sheet sets them under the reason, upright at
`LOSS_PT` (15) in the reason's soft ink, and a draw, which has no reason
line, still gets them. The lobby's note after the game appends the
reading seat's own lines to the verdict and the reason; the others' stay on
the sheet, which has a line apiece for them.

### Two plugins, one composition

The verdict is the *duel's* to say and the way out is the *shell's*, and
`DuelPlugin` is meant to be embeddable in an application that already has a
front door — it cannot know whether there is a lobby behind it. So the sheet
leaves one row marked `hud::FinishExits`, and `lobby::ui::spawn_leave_button`
puts its buttons in it.

That seam is a **marker and nothing else**: no call, no shared resource, no
ordering between the two plugins. Which is why the lobby's system had to move
to `Update`. `spawn_finish` runs on the same state edge, its `Commands` are
applied at the end of that schedule, and a system merely ordered *after* it
would query a row that does not exist yet — while an explicit sync point
between two plugins that do not know each other is exactly the coupling the
marker exists to avoid. It runs every frame the game is over and stops the
moment its buttons are standing. The row reserves 40 px so the sheet does
not reflow as they land.

The exits use the slip's `hud::answer_sized` with the shell's glass gradients
and an icon for each route. Only the lead answer has the candle colour.
A lone "back to the lobby" is therefore a lead answer.

Two things fall out of that, and both were found by putting the buttons where
someone would look at them. A launch handed a `SeatTicket` adds no
`LobbyPlugin` at all, so its row simply stays empty — honest, because that
client has nowhere to go either. And *play again* asked
`matches!(screen, Screen::Seated(_))` while its own comment said "only for a
game reached through the gateway": an offline duel is seated too, so playing
the house offered a rematch that would have asked a gateway for another of a
table it has never heard of.

### It settles on the veil's own number

There is no second fade. `dim_the_table` already eases `Veil::lit` towards
whatever wants the table dark, at rate 9.0, taking the whole step at once
under `reduce_motion` — and a finished game is now its second reason to
darken a table, the stronger of the two: a dialog holds the whole answer, and
a game that is over has no answer left anywhere. `settle_the_sheet` reads
that number and paints the sheet with it, and lowers the sheet the last
twelve pixels onto the table. One rate, one resting point, one
`reduce_motion`, and nothing had to be told a transition is happening — the
shape `sky::table_light` already uses for the felt.

The colours have to be *remembered* rather than read back off the node, which
is what `finish::Settling` is: one frame into a fade the node is carrying the
faded value, and taking that as the base is how a thing fades to nothing and
stays there. The exits are deliberately left out of it — they carry
`ambience::Feel`, which owns their `BackgroundColor` from their first frame,
and two systems writing one component would be two answers to what colour a
button is.

Measured live at `0.08` timescale, over four frames of one concession: the
patch where the headline sits goes (44, 70, 58) → (69, 73, 57) → (106, 98,
80) → (103, 96, 78) while the felt beside it goes (33, 56, 46) → (19, 47, 37)
→ (10, 27, 23) → (10, 26, 23). One number, read twice.

Those four frames were taken while the sheet was still *under* the veil (the
next section), so the values it rises through are the veiled ones and the
patch now rests at (215, 200, 163) instead of (103, 96, 78). What they were
measuring is unaffected: the sheet and the felt move together, on one clock,
in opposite directions.

### The bar stops whole

`Duel::ending()` silenced the *question*, and the prompt slip is drawn for a
question **or** a refusal **or** a word about the connection — so two ways
back onto the screen were left open, and both of them are answers to a game
that is still being played. A refusal is the engine turning down an action
and there are no actions left, `DuelSet::Input` not running in `Finished`; a
word about the connection is a table waiting for you, and the gateway drops
the socket after `GameEnded`, so a red "the connection to the table was lost"
under "You won" would be reporting a loss that cost the player nothing.

When the game ends, hide both Offer draw and Concede. The [game menu](ledge.md)
checks the end state even if the question is already gone, because the
two ways to end a game belong to the menu itself.
