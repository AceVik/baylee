# What each seat can read in the log

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** log projection and delivery rules.
**For** clients, seats and anyone adding a log event.

**In short.** Append the entries sent to this seat. Each line can name
only what the seat was allowed to know when the event happened.
See the [self-play measurements](../history/2026-09-25-game-log.md).

## The game log (view version 33)

Each seat gets its own game log: what happened, as far as that seat may know
it. It travels in `StateDelta.log` as a `baylee_view::LogTail`, **beside**
the view and never inside it. `PlayerView` stays a snapshot, and an agent that
answers from a view never sees a log line: the host sends a log only to a
seat answered over a socket (`gamehost` pins that, a chair the house holds
for an absent player included).

- **Built by the host, from the journal.** `Session` reads the engine journal
  after every action it applies and turns it into log lines. A line carries
  players and cards, never text: the client writes the sentence in its own
  language, with card names from its card text.
- **Every line is dated (view version 36).** `LogEntry::at` is when the
  host wrote it, in milliseconds since the Unix epoch. The host reads no
  clock: its caller tells it the time before every call that can write a
  line (`Session::tell_time`; the engine-server with the wall clock, the
  client's `LocalHost` through `web_time`), and 0 means nobody ever did. A
  folded line keeps the time of its first. Tests tell a fixed time.
- **A view and its lines travel together.** `log` is empty when there is
  nothing new.
- **A seat may receive several frames with the same `seq`.** A tail holds at
  most `LOG_TAIL_CAP` lines. When more are waiting, the host sends them in
  several `StateDelta` frames in one go: the first with the view, the others
  with no view and the next part of the log under the same `seq`. That happens
  at the end of a game too, where no later view could carry what is left.
- **A client reads `log` from every frame**, one with no view included.
- **Appending by `from` is idempotent.** `from` is an index into the seat's
  log. A client appends a tail whose `from` equals the length of what it
  holds, skips the lines it already holds when `from` is less, and marks a gap
  when `from` is more (and does not guess what was in it). Receiving a line
  twice therefore changes nothing, and the host relies on that:
  - a socket that attaches is sent the whole log from 0 with its first view
    (`Session::retell`);
  - a snapshot (a lagging socket's resync, `ResumeGame`) carries every line
    the seat has been sent, from 0, and marks nothing;
  - a refused answer is handed its question back with no log at all
    (`Session::reask`): a refusal lost no frame.
- **A line never changes once it may have been sent**, so every seat is told
  the same line at the same index.
- **Repeats fold.** A run of up to eight lines that says again what the run
  before it said folds into it, each line counting its `repeat`; a life total
  or a counter changing the same way again, from where the line ended, folds
  into one line spanning the change. Only lines every seat is told in full
  fold: whether two private lines were the same is itself private. The
  engine's own endless loop runs thousands of times before it is broken, and
  `log::tests::an_endless_loop_is_a_few_lines_long` holds that game's whole
  log to 16 lines.

### What a line may say to a seat

A log line names an object exactly as that seat's view would have shown it at
the moment it happened, and never more. `LogObject` has the view's three
shapes:

- `Known { id, card, token, name }`: the seat may know what it is. `token`
  is the registry token (`PublicObject::token`), so a client can show a
  token that has left the battlefield since.
- `FaceDown { id }`: a face-down object the seat may not look at (CR 708.5).
  It keeps the handle the view shows, so a line can point at it on the table.
- `Hidden`: a card the view does not show this seat at all (a library,
  another player's hand). It has **no handle**, so nobody can follow a card
  from the draw that hid it to the cast that shows it. How many cards were
  drawn is still public.

Whether a seat may know is decided once, when the line is built, from the
zones the object was in: a move is known to whoever either zone showed it to,
and a card revealed on the way (a search for anything narrower than "a card")
to everyone. A line is only ever made *less* specific for a seat, never more,
and a line that names an ability names it only to a seat that may know its
source. A face-down card's entitlement is the view's own `may_know_card`.
`gamehost/src/view.rs` tests each rule. A printing a seat first meets in its
log is earned as one met in its view: `GameStatic` goes out before the frame
that names it.

On a public reveal, `reveal_context` can name the hand or library all the
cards came from. The first move after the reveal in the journal batch gives
the origin before the move. Mixed or uncertain origins and cards belonging
to another seat leave it empty. The cause can name an already public card
when the journal records the resolution, search and reveal in succession,
or explicitly names the effect revealing that draw. A private look or
search adds nothing. The version-113 layout omits this field.

### What gets a line

Turns (a header per turn), lands, spells, abilities put on the stack,
counters and spells that did not resolve, draws, discards, zone changes
(mill, dies, exile, bounce, entering), tokens created, damage, life, counters,
attackers and blockers, control changes, transforms, reveals, shuffles, dice,
losses and their reason, the end of the game, loops, and day/night.

The host adds what the journal does not know: a seat taking a mulligan and
keeping (counts only, which are public), what a seat's decision clock
answered when it ran out (the answer that does nothing by name, or "chosen
for them" where there was none), and a seat's player leaving the house to
answer for them and coming back.

Left out as noise: mana produced, tapping and untapping, steps, phasing, a
spell moving to the graveyard as it resolves, the table as the preset laid it
out, and cards moving between libraries and hands before the first turn (the
mulligan lines count those).

Told once: a discard and a land played are each one line, and the move that
carried the card is not written again. The play says where the land came
from, as a cast says where the spell did (`LogFrom`: the zone and whose it
is), read off the move that came first in the same action; a spell that was
nowhere before the stack says nothing. A card put into a library says where
in it (`LogPlace`: on top, on the bottom, or counted from the top), which is
public even while the card is not. Cards put into a library that is then
shuffled in the same action are "shuffled in", and the shuffle is no line of
its own; a search that takes a card out and shuffles keeps its shuffle
line.

### Modes, targets, phases and the kind of an ability

All players hear the modes and targets announced (CR 601.2b–c, 602.2b,
603.3c–d). These three additions have defaults in older records.

- **`LogEvent::Aimed { controller, source, ability, rules, modes, targets }`**,
  written right after the cast or the ability line where the spell or
  ability has modes or targets by the end of that action, and again
  whenever they change while it is on the stack. A trigger's targets are
  asked in a later question, so the host keeps every spell and ability on
  the stack that a line named (`GameLog::aims`) and compares after every
  action; a changed spell (a retarget) is announced again the same way.
  `modes` is the chosen set as bits (`GameObject::modes`, or the single
  `mode_index`), `rules` the card they are printed on (for a copy the copied
  card, CR 707.2). The source and every object target carry their own
  audience, as every line's objects do: a face-down target is told as
  `FaceDown`, and where the seat may not know `source`, `rules` and `modes`
  are taken out (`Line::told`). A rule's own trigger (prowess, ward)
  carries the object it is about as an internal target and is announced
  with none.
- **`LogEntry::phase`**, the phase the line happened in, read off the
  journal's own step changes (`GameEvent::StepChanged`), so a client can
  group a turn's lines; `None` for a turn's heading and the mulligans. Two
  lines in different phases never fold.
- **`LogEvent::Ability::activated`**: `Some(true)` for an activated ability
  (CR 602), `Some(false)` for a triggered one (CR 603), read off the
  definition the ability was put on the stack from; `None` where it cannot
  say.

The same view version gives `ObjectStatus` a fifth bit beside CR 110.5's
four, `NO_ABILITIES` (16): set where the projection says the permanent has
lost all its abilities (`Characteristics::abilities_lost`, CR 613.1f), never
on a face-down permanent. The printed text a client shows cannot say it.

A land whose entry asks a question first (enters tapped unless…, a
shockland's life) is recorded played before it moves, sometimes actions
before. Its play is now written when it moves, with where from, instead of
"played a card" while it was still in a hand followed by a move line. And
the journal records a player's life loss before the damage that caused it:
where the two are the same player and amount, in one action, the damage
line now comes first (`GameLog::cause_before_effect`). Each damage keeps its
own life line: when several creatures deal combat damage to one player at
once (CR 510.2), the log reads damage, life, damage, life, …, and a life line
told after damage to that player never folds the next creature's loss into
it. The same damage again and again (a loop) still folds into one counted
pair. Only the order and folding of lines changed; no field did.

### What a line cannot name

The host reads identities just after each action. It remembers every object
a line has named and every object that stood in a public zone after any
action, so a token that dies later, or a permanent that leaves the game with
its owner, is still named as every seat saw it. What it never saw at all is
lost:

- an object made and gone within one action (a token, a spell copy) is told
  to every seat as `Hidden`, with no handle, the same as a card nobody may
  see;
- a line that needs such an object's owner or controller (its creation, its
  move) is left out. A draw still counts every card drawn;
- an ability that has left the stack before the log read it is named by its
  source alone (`ability: None`).

A triggered ability with no source, the monarch's two (CR 726.2), gets no
line of its own; what it does has its lines. The crown moving is one of
them: `LogEvent::BecameMonarch { player }` (view version 55), told to every
seat, once per change. Who holds it now is `PlayerView::monarch`, in every
seat's view.
