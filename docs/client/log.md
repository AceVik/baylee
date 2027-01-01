# Reading the game log

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How a seat reads a turn and finds its cards. **Normative.** **For** players and table developers.

**In short.** Open the log during play or at the result. A line should still name what you saw then, even when the object has since changed zones.

## The game log

Four controls above the list filter damage, life changes, battlefield to
graveyard moves and triggered abilities. Pressing the selected control
clears that filter. Whole-game counts come from the reading seat's projected
log. The heart shows net life change, with separate gains and losses in
the detail. Damage includes every recipient, with combat damage broken out
in the detail. A turn heading gives that turn's figures. Folded life changes
use their endpoints once. Other repeated events count each occurrence.
Trigger detail uses the stack's translated text and English fallback only
when the projected source is known.

Only mounted rows request thumbnails. Each row shows up to two distinct
visible printings or tokens and a portrait for its subject. Hovering a row
lights its referenced cards still present on the battlefield, including the
representative of a grouped stack. A hidden object has no link or art.
The history icon beside a life loss or graveyard move points to an earlier
hit on the same recipient within the previous 32 lines of the same step.
It gives context without guessing whether damage caused a permanent to leave.

Open the log, then press Ctrl/Cmd+F or tap the search field. Tab cycles
between all events, the reading seat and card links. Escape clears a query
before releasing focus. Search only reads the sentences visible to the
current seat, with the same virtualized list as the unfiltered log. Filtered
lines stay visible even when their turn was folded. Reset the search when
the game or reading perspective changes.

The host sends a seat its log beside the view, never inside it. Every
`StateDelta` carries a `LogTail`, the lines this socket has not been sent
(`docs/protocol/game-log.md` §"The game log (view version 33)").
`baylee-client-core/src/gamelog.rs` is the client's half and needs no
renderer. `LogBook` keeps the lines and writes them in the reader's language;
the panel and the end screen draw what it writes.

**Every frame's tail goes into the book, with that frame's view**
(`LogBook::append`). A seat with more lines waiting than one frame carries is
sent several frames with the same view and `seq`. A client that reads the log
only from the frames whose view it takes misses lines. Empty `log` bytes
mean nothing new and are not a tail to decode. The book appends by `from` and
skips what it already holds, so a chunk sent twice, a snapshot that tells the
log from the start and a reconnect that tells it all again add only what is
missing. An empty tail changes nothing, wherever it says it starts: a question
asked again carries `{from: 0, entries: []}`, and a book that reset on
`from == 0` would empty itself on every refusal. A tail that starts past the
end is refused whole and counted (`gaps`); the next tail from 0 fills the gap.
A tail that disagrees with what the book holds is another game's log, because
the host never changes a line it has sent. It replaces the book from where the
two part, and the book counts it (`rewrites`). The fix for that is a fresh
`LogBook` per game, which is the renderer's to make.

**The renderer keeps one book per game, in `Duel::log`.** `HostMessage::View`
carries a frame's tail beside its view, and `poll_host` appends it before
`Duel::receive_view` takes the view, against that frame's own view.
`DuelCommand::Open` replaces the whole `Duel`, so every game starts with an
empty book; a reconnect keeps it. A frame that only carries the next part of
the log repeats the view the client holds. `receive_view` reads its edges
against the view it replaces, so a repeat strikes no blow, plays no sound and
reopens no reveal the player put away (`log_feed_tests`). Log bytes that do
not decode are dropped with a warning and the view is kept: the next snapshot
or reconnect tells the log again. `LocalHost` hands a refused answer back with
`Session::reask`, which carries no log.

**The book keeps entries, never sentences.** A line is written each time it is
read (`line`, `lines`, `lines_since`, `take_unread`), because two things under
it change mid-game: the language, and the card text, which arrives from the
catalog after the line that names the card. A card is named by
`card_face::shown_name` over the text the renderer's lookup returns
(`CardTextLookup`; a closure over `CardTexts::face` is one). That is the
catalog's name in the reader's language, else the English name the line
carries, so a copy keeps the name it shows. No name is empty: an empty catalog
name falls back to the line's, and an object with no name at all is "a card".
A card the seat may not see is "a card" and carries no handle. A face-down one
is "a face-down card" and points at its object on the table, as the view
already lets it. No line prints a handle.

**The reading seat is "you"**, in the verb's own form. Every sentence about a
player is written twice, the `…You` phrase and the other with the seat's name
as `{0}` (`i18n::seat_name`), because the verb agrees with its subject in both
languages. The "you" itself is an argument too, so a panel can set it in bold
like a name: `{7}` as a subject, `{8}` as a direct object, `{9}` as an
indirect one, which German says as "du", "dich" and "dir"; `Writer::phrase`
passes all three to every phrase. Every line is in the past tense,
as the loss lines always were; a loss the end screen words without a "you"
to mark ("Your life fell to 0") is told in its words, the others in the log's
own `LogLost…You` phrases. No line ends in a full stop, as the loss lines
never did. A line that opens
with our own words ("a card") capitalizes them, and a seat's name keeps the
case its player gave it.

A `LogLine` carries:

- the sentence;
- when the host wrote it (`at`, Unix milliseconds; 0 when the host was never
  told the time), for a panel that shows the time;
- its `NameSpan`s, as byte range, object, card and registry token, for hover
  and preview; the card is the printing the view showed, so a preview wears
  the same finish;
- its `PlayerSpan`s, as byte range and seat, for every player it names: a
  seat's name wherever it stands, and "you" where the sentence says it to
  the reader, never "your". None overlaps a `NameSpan`;
- whether it opens a turn (`header`);
- the ability an ability line names, as the stack names it, so a panel can show
  the printed sentence;
- the seat the line is about (`subject`), for a panel that marks each line
  with its seat: the player the sentence names, "you" included, or whose card
  moved between zones. A line about the table has none: a spell countered or
  not resolving, counters, a block, damage to a permanent, a transform, day
  and night, a loop, and the end of the game, whoever won it;
- `times`, how often a folded line happened. A life total or counters folded
  into one line say 1, because their "was" already spans every change.
  `plain()` adds "(×N)" for a reader that draws plain text.

## The live log

**The panel** (`hud::ledge::log`) is the scroll button in the bar, `L`, and
a column that stands on the right strip against the right margin, a share of
the window from 360 by 420 up to 540 by 640 where the window has room (below,
beta.8) and the room there is where it has not. It stands
on the strip's top edge and not over the strip the way the game menu does:
the menu goes away on the next press, and the log stays up while the game
goes on. The strip was the tray's when this was written, and the panel must
not bury the zones button or its own; since #264 the doors are in the bar and
the strip is the mana pool's, which the panel must not bury either. It is the shelf's
z-rung (`Z_LOG`), under a zone dialog answering a question and under the
menu. `Esc` shuts it after the menu and before the browser; a question never
does, and neither does a press outside it. The game's end shuts it, because
the end screen shows the whole log (below).

It reads every line when it opens, when the language changes, when card text
arrives (the catalog's generation) and when the book is rewritten. Otherwise
it appends only the lines that arrived since it last drew (`LogRevision`):
a line the host sent never changes, and redrawing thousands of lines for
each new one would write the whole log once per action. The list follows
its newest line until the player scrolls up (`LogFollow`), and lines that
arrive under a list scrolled up light a pill at its bottom that takes it
back. A card's text that arrives writes the lines again in place: whoever
reads further up stays on their line, here and in the result sheet
(`VirtualLog::reword`). The scrollbar is Bevy's own (`ScrollbarPlugin`), so its thumb drags.
A line's sentence clips y on its own node (`TEXT_OWN_HEIGHT`). Bevy reports
a text's content as the text set one word to a line, and taffy carries that
into the list's scroll range: measured, the panel's range came to 776 pixels
against 620 of lines, and the list scrolled past its last line into blank
space. The clip stops the report at the row and clips none of the glyphs.

A turn's heading is a quieter line under a rule. Every other line reads
like a chat: its time, the seat swatch, then the sentence, and
"(×N)" in the quieter ink after a line that happened more than once.

**Turns fold**. The panel, the chat window's Log tab and the
end screen show every turn but the newest as its heading alone, a chevron
and "· 135 lines" (`virtual_list::fold`, `Entry::Turn`); a press on a heading
opens or folds it (`LogFolds`, `spawn_turn`), and the choice holds for that
turn for the rest of the game in all three lists, forgotten at the next game
or a replay's jump (`keep_the_folds`). A new turn folds the one before it
unless the player opened that one. The list keeps the whole book beside what
it shows, so a refold keeps every measured row height and the row being
read; a press on a heading stops the list following its end, so the heading
stays under the pointer and the turn opens below it. A line of the newest,
open turn is appended as before, mounting nothing again; only a new turn or
a press refolds. The chat window's All tab does not fold.

- **The time** is `LogLine::at` on the device's own clock, "14:05", in a
  column `CLOCK_W` wide so the sentences start in one place
  (`ledge::log::local_clock`, `LogLine::clock`). It is set a step smaller
  than the sentence (`CLOCK_SCALE`), in lining figures of one width, in the
  quieter ink faded further (`CLOCK_FADE`), lowered onto the sentence's
  first line, with `CLOCK_AIR` of room before the swatch. The chat window's lines take the same column
  (`ledge::log::clock_bundle`). The offset is asked of the
  platform for the moment the line was written (`time`'s `local-offset`:
  `localtime_r`, Windows' zone information, the browser's `Date`), so a line
  from before the clocks changed keeps its hour; where the platform will not
  say, it is UTC, which is what the host stamped. A game whose host never
  told the time (0) has no column.
- **Players** (`LogLine::players`), "you" included, are set in bold.
- **A card or token the line showed the seat** is a link: "[Lightning
  Bolt]", in brackets and the link's ink (`LineInks::link`: the candle on
  the panel, a darkened candle on the sheet). The pointer on it opens the
  table's own preview (`Duel::hovered_log`, `hud::hover_log_links`), drawn
  from the printing and finish the line named (`LogLink`) and not from the
  object as it is now, beside the pointer as a zone-browser row's is. While
  it lasts it stands in for `Duel::hovered`, so the preview asks the table's
  object for nothing (strip, count, sheen, the stack's sentence). The
  sentence is hoverable only on a line with a link, and blocks nothing under
  it, so the list still scrolls under the pointer.
- **The hidden-information guard:** a card the line did not show the seat
  is no link. A hidden card names no span at all, and a face-down one a span
  with neither a card nor a token (`LogLink::of` makes none), set one weight
  up and nothing more (`ledge::log::Piece::Name`);
  `a_card_the_seat_was_not_shown_is_no_link` holds both halves, the pieces
  and the spawned row.

The
swatch is the colour of the seat the line is about (`LogLine::subject`):
`hud::seat_colour`, the one the seat bar's own swatch wears, so the reader's
lines are gold and another seat's are its team's. A line about the table
(a block, counters, day and night, the end of the game) keeps the swatch's
width and draws it empty, so every sentence starts at one edge
(`ledge::log::subject_ink`). The panel's words are `GameLog…` phrases,
because every `Log…` phrase is a sentence of the book's; the one exception
is the log assistant's sheet, whose words live in `log-question.ftl`.

## The log at the result

**The end screen** (`hud::finish::write_the_log`) carries the whole log
beside the result. The header shows the projected entry
count and the same assistant button as the live log. A press requests the
outer client's dialog via `OpenLogAssistant`. The button itself sends no data.
The dark glass inset uses the live log's search controls, topic totals,
player swatches, thumbnails, hover previews, fold choices and virtual rows.
The viewport shrinks with the window. It starts at the top and
preserves the live filters. Ctrl/Cmd+F works on the result too. While the
search owns the keyboard, including the key that closes it, the result's
shortcuts stay silent. A game that logged nothing gets no box.

The same assistant window offers three question starters, turn navigation,
paginated preview, selection editing and answer copying in either log. The
preview and character count use the bounded, anonymised lines of the
selected task. The local turn totals reuse `LogBook::impact` and stay out
of the request. Choosing a starter or inspecting a page costs no quota.

The assistant and both searches use `shellkit::entry`, backed by the same
`TextBuffer` and 530 ms caret cycle as sign-in. Pointer placement, dragging,
double-clicking a word and vertical navigation in the composer use Bevy's
shaped text. Shift extends a selection. Ctrl/Cmd+A, C, X, V and Z select
all, copy, cut, paste and undo. Shift+Ctrl/Cmd+Z and Ctrl/Cmd+Y redo.
Only the field owns its bounded edit history. The administration's questions
have one editor for each line (`lobby/manage/writing.rs`), which an owner of
several fields reaches by its number (`Source::nth`). A changed reading perspective
clears the search history, and a new question starts with a fresh editor.
Moving the caret never remounts rows or resets scrolling. Search edits
replace just the results. The assistant updates the text and counter in
place until an action or message needs to change.

After a checked reply the composer becomes a blank follow-up field. The
last answer stays readable while editing or retrying. Four older exchanges
can be unfolded locally. Closing the sheet, switching books, seats, accounts
or turns, and starting a new topic discard this history. A transition from
the table to its result retains the same book.

Follow-ups use the same offered task, frozen excerpt, chosen prints, secret
check, validation and one explicit quota-bearing request. Of Central’s 400
characters, 280 are available for the new question, with space reserved for
the previous anonymised question and checked line numbers. Earlier events
renumber those references from their absolute book positions. No previous
model prose is replayed automatically. Quote inserts an editable excerpt
in the draft and never submits it. A request to widen the excerpt remains
a separate explicit choice when the follow-up field is empty.

**Manual placement** (`ledge::log::frame`) applies to the live panel.
Drag the header's move handle or resize from the upper left against the
docked corner. A double press on either grip restores automatic placement.
Manual dimensions survive panel redraws within the duel. A smaller window
clips the chosen rectangle to the space beneath the report button and
restores it when the window grows again. Turn folds animate only the
mounted rows and leave the layout anchor intact. Reduced motion skips
the transitions.

Known limits, each a later view version:

- `Defender::Planeswalker` names the planeswalker by handle only. The book
  remembers each one's name from the view that arrived with the attack, and
  says "a planeswalker" for one it never saw.
- `CounterKind::badge` is English, so the counter nouns are written here.

### Wider, grouped, and saying what was chosen

- **The panel is a share of the window** (`log_size`): 27 % of its width
  between `LOG_W` (360) and `LOG_W_MAX` (540), 72 % of the band above the
  hand zone between `LOG_H` (420) and `LOG_H_MAX` (640). Past 1920 × 1080
  the HUD's `UiScale` draws every window as that one, so 1080p to 4K show
  the same proportion; it still stands on the right strip's top edge.
- **A turn's lines are grouped by phase.** `LogLine::phase` (the host's
  `LogEntry::phase`) puts a small caption ("COMBAT", "SECOND MAIN PHASE")
  before the first line of each later phase (`PhaseRun`); the beginning
  phase has the turn's heading, and a phase where nothing happened has
  nothing. The end screen groups the same way.
- **Modes and targets** (`LogEvent::Aimed`, docs/protocol/game-log.md
  §"Modes, targets, phases and the kind of an ability"): right under the
  cast or the ability it belongs to, the line carries on without naming it
  again (`LogLine::follows`): no time, a "→" in the quieter ink, then
  `mode: “…”` and/or `targeting X and Bo`. Elsewhere (a trigger's targets
  chosen in a later question, a retarget) it is a line of its own, "Spell:
  targeting X" or "Ability of X: …". A mode is said in the card's own words:
  the lookup's `CardTextLookup::mode`, which the client answers through the
  cast chooser's door (`choices::mode_words`), so the log, the chooser and
  the stack say one sentence; its number where neither is known.
- **The stack shows the chosen modes** under a modal spell or a modal
  trigger, as "• …" blocks after the printed sentence
  (`BoardModel::take_modes` reads them off the log's latest `Aimed` line of
  the turn; `stack_sentence`). A queued row keeps its heading.
- **Abilities say what they were**: "Bo activated [Windswept Heath]",
  "[Smothering Tithe] triggered for Bo" (`LogEvent::Ability::activated`);
  the old sentence only where the host cannot say.
- **Damage to a player and the life it left** read as one: the life line
  right under the damage to that player (the host writes the damage first, `GameLog::cause_before_effect`) carries on it when the two amounts agree, "→ now at 17 life
  (from 20)". A permanent getting counters it had none of "got 4 loyalty
  counters" rather than "went to 4 (from 0)".
- **A land played is one line** even when its entry asked first (the
  host's change; "Bo played a card" before was a card still in a hand).

### Cards played from outside the game

The Holodeck lets its controller play a card they own from outside the game
(CR 400.11). Such a card lies nowhere on the table, so the host puts the ones
the seat is offered into `PlayerView::looking_at` while that seat has priority,
and only for the player whose cards they are (CR 724.4). Shown cards at
priority are therefore an **offer** and no question
(`Browser::offers_the_shown`):

- no sheet opens for them, and one the player has open stays as they left it
  (`Browser::follow`);
- the permanent that gives the permission is lit while one of them can be
  played (`reach::outside_doors`), and a tap on it that nothing else claims
  opens the sheet at them (`BrowseZone::Looking`);
- their tab there is called "Outside the game", and a row's badge "Outside",
  where cards a question is about are "Shown" (`BrowseZone::label_in`);
- in the sheet they are lit and played like a card of a graveyard;
- while the seat casts one, that card alone is in `looking_at`, because it is
  on no stack until it is paid for: the client reads its name and its price
  there, and no sheet opens for it (`Browser::asks_nothing_of_the_shown`).

A reader that takes every card of `looking_at` for one revealed would open a
sheet at each priority. That was every client and seat up to view version 116,
the last one released before this; they take no table of another version than
their own, so none of them is offered such a card.

### A choice for the hand whose rest goes to the graveyard

"Put it into your hand or graveyard" (Dark Tutor) is asked as "which cards go
to your hand", and choosing none is an answer with a consequence. The line
says it: "Choose up to 1 card to put into your hand; what you don't choose
goes to your graveyard" (`Prompt::ChooseCards::rest_to_graveyard`). It is read
off the definition of what resolves (`interaction::rest_to_graveyard`), as the
use of a pile is, and only of cards the asked player owns. The language-model
seat's question says the same, and the house takes the graveyard for a creature
out of reach of its lands that a spell in its hand can return
(`policy::bury`).
