# Time to answer

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Whose clock you see and when you hear it. **Normative.** **For** players and table developers.

**In short.** Read the time beside a seat or on the answer itself. Your warning sounds once at each threshold. A new view corrects the countdown.

### The clock a player is on

The host supplies `PlayerView::decision_remaining_ms` relative to the
view. Count down on the continuous `passing` timeline, including sleep
and hidden frames. Correct it on the next view. This keeps local clock
settings out of the rules.

Show `m:ss` from the first second, beside the question or inside its timed
button (`decisionclock::mmss`, for example `3:00`, `0:09`, up to `60:00`).
One minute is the first warning, flat rather than a fraction of the
table's limit (`DecisionClock::LOW_AT` 60 s, so at `blitz` every question *is*
the last minute): `Cue::ClockLow` sounds at 60 s and again at 10 s
(`LAST_CALL`), and the cell beside the question turns with
`decisionclock::Urgency` — the shelf's soft ink while calm, `CANDLE` in the
last minute, `DANGER` in the last ten seconds — since its appearing no longer
marks the minute. A number in a button keeps the button's ink: it is part of
what the button says. Both cells are reserved `60:00` wide (an hour is the
gateway's ceiling), so nothing beside them moves as the digits change.

**Every player's plate carries its own clock**, at every
seat: a clock icon (Font Awesome's `clock`, `glyph::CLOCK`) and the time that
seat has left, in a small pill beside the plate. It is fed by
`PlayerView::clocks` ([seat clocks](../protocol.md#every-seats-clock-at-every-seat-playerviewclocks-08102026)), counted between views by
`decisionclock::SeatClocks` (no sound: the sound is this seat's own, rung by
`DecisionClock`), and drawn by `hud/seatbar/plateclock.rs`, which is **not
part of the plate**: it reads the plates' anchor for what stands beside them
(`hud::plate_beside` → `PlateBeside { quad, tilt, scale, along, away }`) and
stands its own box at the plate's free side, along the mat's edge, turned and
scaled with it (`plateclock::beside`, the one function that says where). One
`PlateClock` per seat under its own `PlateClockRoot`, built when the seats
change and never on a view; `tick_plate_clocks` counts, places and writes past
change detection, each write guarded, so a clock costs a `Text` write once a
second and a camera standing still moves nothing. Hidden for a seat on no
clock and wherever the plate is not drawn (under the hand, a tear, off
screen). Its ink follows `Urgency` too (`INK`, `ACTIVE`, `DANGER`). A local
game is untimed (`LocalHost` runs no clock, so a limit there would only be
drawn).

Three decisions worth keeping.

**The sound is latched per question, and a question is told from a correction
by size.** The view carries no question identity and `Pending` has no
equality, so `DecisionClock::RESTART` is the rule: a rise of more than a
second is a new question, because a correction is this client's count against
the engine's and differs by a network hop, while a new question restarts at
the table's limit, which `clock::resolve` will not let below ten seconds.
Without it `blitz` would ring on every view of the same question — and the
acting seat is re-sent its own question every time anybody at the table says
anything. That floor is the **gateway's**: a room cannot ask for less, a
local harness can, and at a one-second table seated by `dev-table` the sound
becomes a tick. `GameStatic::decision_secs` gives the limit. The warnings
stay at fixed times so a player can recognise them at any table.

**Every seat's time is drawn, each in its own place, and only this one's is
rung.** The view publishes the awaited seat's remainder to the whole table
deliberately, so that a long pause reads as a clock rather than as rudeness.
Another seat's time stands beside that seat's plate, and the
shelf counts **this seat's own clock only** (`Duel::receive_view` syncs
`DecisionClock` with nothing while `awaiting` is another seat; in the
mulligans `awaiting` is this seat while it still decides): a second copy
mid-shelf read as a stray (`the_shelf_shows_no_clock_while_another_seat_decides`).
A *sound* every time an opponent thinks for a minute would be a metronome,
landing exactly when this player is reading the board — the same rule that
makes `Cue::YourMove` a flank rather than a state.

**The cell's presence is gated on the revision; its value never is.** A
`LedgeRevision` field holding the seconds would rebuild the whole shelf once a
second for the last minute of every question, taking every `Feel` on it back
to rest; so the revision carries a `bool`, the tree changes twice per question,
and `count_down_the_decision` writes the digits in place. It touches no
`Node` — the cell is given `clock_width()` when it is spawned, reserved for
the widest number it can hold, because a cell that resized as the digits
changed would shove the sentence sideways once a second. The write is guarded
on the string having moved: assigning an equal `Text` still marks it changed,
and `bevy_text` re-lays every glyph of a component it is told moved.

**The seconds stand in the button the clock will press**. The clock answers a timed-out seat with the answer that does nothing where the
question has one (`baylee_engine::choice::timeout_answer`), and the client reads the same
function: `ledge::clock_answer` turns it into the button that sends it.
Pass priority is the priority row's Confirm ("Pass 0:12"), an empty
declaration is "None", keeping the hand is "Keep", and a declined "may" is
"No". The ledge then builds its `DecisionClockLabel` inside that button,
after its words and in their ink, at `LABEL_PT` and as wide as `60:00`
(`button_clock_width`), instead of the cell beside the question. It is still one
label, so `count_down_the_decision` writes whichever was built. The cell
remains for everything else of this seat's own: a question the house
answers (a discard, targets), an armed deed,
and the client's own cast chooser, which takes the answers off the row.
`clock_answer`'s test sends every such button through `Interaction`, so a
number on a button is an answer that button really sends.
