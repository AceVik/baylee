# Watching a recorded game

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Replay controls and the view they operate on. **Normative.** **For** players and replay developers.

**In short.** Choose a perspective and move through the record. A jump rebuilds what was known at that point. Reading an old event must not announce it as new.

## Replays

The scroll button in the transport pauses playback and toggles the event
history. Its adjacent arrows move between phases. Selecting a history topic
changes both arrows to the previous and next matching step and adds ticks
in the topic's colour. Stops wrap around, include each step once and end
before the first unverified frame. The counts in the panel describe only
the events through the playhead. The arrows can also reach later recorded
events in the same perspective.

Press a row's portrait or card to pause at the first frame containing it.
Press the smaller earlier-damage button to revisit that hit. The lookup
uses the recorded log length at each frame, so empty frames and batches
of multiple entries keep their exact position. A changed tape or perspective
invalidates the old controls. The speed buttons cover 0.5× through 8×.
Pressing the active rate restores 1×. On narrower windows use − or +.

The bar stores bookmarks locally for the displayed timeline. A star toggles
the current step. The bookmark button seeks to the next saved step, wrapping
at the end. The bolt visits up to twelve busy steps, taking the step with
the most new log lines per turn and requiring at least three. They describe
log activity only. Seeking and changing perspective leave the index in
place while it still refers to the same timeline. Opening another recording
clears the marks. Scrubbing stays accurate when dots visually merge.

The chart button pauses a replay at the viewer's own seat. It counts
named spells cast and lands played by that seat with cards it owns,
through the current step. The sample ends before the first unverified
step. A play must have an explicit owner and card identity in the visible
log. Folded repeats count, different printings of a face share a row,
and pressing a row jumps to its latest play. The counts describe this
one replay and say nothing about resolution, deck contents or win rates.
No data is saved or sent. Switching perspective closes the review, and
manually opened files have no personal review.

A replay is a spectator's table
driven by a tape instead of a socket.

- **`ReplayHost`** (`src/replay/host.rs`) is a `DuelHost` with `watching()`
  true, a `submit` that sends nothing and a `ready()` answered by the duel's
  one `Curtain`. Its tape is made off the frame (`src/replay/projection.rs`): a
  kept record is projected on an owned desktop worker
  (`src/host/process/projection.rs`), on a thread on a phone, and in a page
  moment by moment on its one thread, which stands still for 12 ms at most and
  then draws (`baylee_engine_local::replay::project_beside`). All three run the
  same projection (`baylee_gamehost::replay::Steps`) with the same checks. A
  hosted tape is `POST {gateway}/replays/{game}/tape` with the session (the
  last three kept in memory for the session, nothing on disk; a `502` asked
  once more), a tape or record file opened with `BAYLEE_REPLAY`. Its `seq`
  is its own ever-increasing count.
- **The transport** is client-core's (`replay::{Tape, Timeline, Transport}`):
  one step on is `Out::Show`, shown as a live table shows a frame (glides,
  cues at 0.5–2×); every other move is `Out::Jump`, sent as
  **`HostMessage::Jump`** and then the static, the view and the whole log to
  that step from line 0. `poll_host` answers a jump with `Duel::rewind`
  (`src/replay/rewind.rs`: every field of `Duel` named, forgotten if the frames
  told it, kept if the player chose it), takes a finished table back to
  `Playing`, places the next board without a glide (`table::Placing`) and
  drops the cues. `Duel::replay` is the host's `ReplayStatus`, written only
  when it differs.
- **The bar** (`hud/ledge/replay_bar.rs`, the replay controls) takes the actions bar's whole place (the hand's sort tools
  step aside, the shelf says no sentence) on its own root and revision: a
  timeline with a numbered cell per turn as wide as its steps (own ivory,
  others slate), `seen` steps underlined, `unverified` ones banded, a red
  mark where a tape stops early, a brass needle; under it three groups, the
  two sides as wide so the transport stands on the centre line: the speed
  pills (½ 1 2 4 8) and where the step stands; start, a turn back, a moment
  back, a round brass play/pause, a moment on, a turn on, the end; whose
  table (a chip opening the seat picker) and the hand chip. Every control
  lights under the pointer and gives under a press (`ambience::Feel`). A
  sheet over it says *Rebuilding the game…*, a refusal, or why the tape
  stops (*Play on anyway* for a divergence). The clock is `Time` (virtual),
  so `/pause` and `/step` hold a replay. A replay draws no decision clock.
- **The hand folds** where the perspective shows none (the table; a seat
  whose player did not share, the tape header's `own`) and stands open
  where it does; the hand chip or `I` folds and unfolds it until the
  perspective changes (`replay_bar::BarUi`). It is the phone's hand drawer
  on every frame (`hand_drawer::slide_the_hand`, eased, `reduce_motion` the
  cut; the bar rides it, `RidesTheHand`), and the table takes the height
  (`Canvas::with_replay_hand`).
- **Any seat's view**. The seat picker lists the
  viewer's seat, every other seat, the table, all hands; a lock beside a
  seat whose hidden cards stay hidden (its player unticked the consent; the
  house and models always share). A hosted tape is asked for that seat and
  the gateway masks it; a local record holds every hand.
- **The library** (`src/lobby/replays.rs`; its page is the Games chapter of the
  player's book, docs/client-lobby/profile.md §"The profile as a book")
  lists this device's kept records (a desktop's and an Android phone's; the
  browser and iOS keep none yet, `replays::SHOWN`) and the account's hosted games
  (`GET /replays`, a page of 20, *Older online games*), grouped by month, newest
  first, filtered by source (All, Against the house, Online, Archived),
  result and a query over players and commanders. Nothing is deleted from
  it: the pointed game's *Archive* puts it away (a kept record moves to `records/archive/`,
  out of the retention's reach; a hosted game is `PUT
  /replays/{g}/archived`, its record stays on the gateway) and *Unarchive*
  brings it back from *Archived*, as new as the moment it comes back: it
  stands among the 20 kept as if it had just been played. The same page holds the consent for a
  hosted game (*Let others see my hand and deck in this game's replay*,
  On/Off, `PUT /replays/{g}/share`), which the end sheet of a hosted game
  shows ticked over its ways. A choice the gateway did not take goes back to
  what still holds there, on the sheet as in the list. The sheet hears the
  answer while it stands (`replays::hear_share`; every other answer waits for
  the lobby), sends one change at a time, and says *shared* where no answer
  came and the hand may be visible. Until the gateway has said so the box
  holds a clock and *Sending …*, never an empty square; why a change was not
  taken stands behind its words until the next press. A page of the list that
  did not come is said and can be asked for again, the first one with *Retry*
  under the list. A replay opens as `Screen::Replay`, never
  `Screen::Seated`; leaving it comes back to the book. *Watch replay* stands
  on a finished game's end sheet (a local game, a hosted one the player sat
  in); a replay's end sheet offers *Watch again*, *Watch from…* and *Back to
  replays*.
- dev-control: `/state.replay` (step, steps, turns, playing, speed,
  perspective, check, stop, loading, problem, verify) and `POST /replay
  {"command":"seek","step":42}` (`toggle`, `step` with `by`, `turn`,
  `next_phase`, `start`, `end`, `faster`, `slower`, `perspective` with `to`
  and `seat`, `play_on`, `cancel`; the bar's own `hand` and `picker`).
