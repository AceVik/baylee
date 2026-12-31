# When several abilities trigger

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Ordering, repeated answers and remembered choices. **Normative.** **For** players and interaction developers.

**In short.** Choose the order of your own triggers when the game asks. Only offer a previous answer when the current question still permits it.

### The order of a player's own triggers

Several of a seat's triggers going on the stack at once ask their order
(`docs/protocol/decisions.md` §"The order of triggers (view 86)"). The
question opens a sheet of its own in the zone dialog's place
(`hud::tray::triggers`), the first to resolve at the top.
`triggersheet::keep_up` lays the suggestion out as the question arrives, so a
player who agrees only presses Enter, and Esc goes back to the suggestion, not
to the offer. A sheet belongs to one question (`sheet::Question`: the turn,
the stack under it, and each trigger with its handle, ability, twin, source
and what it is about). The same question comes again with every view, and the
next one may give out the same handles.

The triggers may be another player's, whom this one decides for
(`Sheet::for_another`). In a controlled turn all of them are: they are read from that
player's chair, and where that is an opponent the sheet suggests nothing and warns of
nothing. The captain of two heads is asked as themselves for what triggered for both
(CR 805), and a row does not say for whom: what it comes from does, while it is in
play. The head says for whom the player decides, and unless every trigger is certain
to be their own (`Sheet::is_own`) nothing of theirs answers, learns or counts.

The suggestion is `client-core::triggerorder`'s, from what is public and in the
same order every time, by three kinds of knowledge, a heavier one never undone by
a lighter: an order that wins or that avoids a loss (`outcome`, an exact search
over kinds of trigger, by life, poison and an empty library, claiming nothing past
`MAX_STATES`), what the player taught (`memory`), and rules of good play (`rules`)
read off the compiled ability (`facts`). All three speak in pairs and `plan` drops
a pair that would close a circle, so contradictions cannot hang. The line over the
rows says which pair decided. The rules, heaviest first: what gets counted comes
first, a shuffle before a look, a look before a draw, seeing more before deciding,
a source's others before it leaves, removal before a boost, the opponent hit
first, life gained first. A trigger that sets off one of the player's permanents
is read with what that does.

The teaching is pairs of abilities, `TriggerMemory` in `Preferences`, so it rides
with the account and needs nothing from a server. Only pairs the player turned
around against the suggestion are kept, a later word over an earlier one, the
newest with the most say, at most `MAX_PAIRS`. A keyword's trigger and a rule's own
have no key of their own (`sheet::key_of`), and are always asked. Settings ›
Gameplay empties it, and offers going on without asking when every pair of a
question is known, off by default; a question the teaching did not decide whole is
asked anyway.

Twins (`OrderedTrigger::twin`) side by side are one row with a count, moved whole;
the row's button splits them, and the answer lists every handle either way. *Group
by ability* does the same for all triggers of one ability, whatever each is about.

**The sheet.** Head and foot stand still and the rows between them scroll, by
whole rows: the list comes to rest with a row at its top and is held to the rows
seen whole there (`drag::stops`; rows differ in height, the sheet's own height does
not change), and a fade and the scrollbar say that more follow. The caption over them
says that the first resolves first, and once that is out of sight how many stand
further up (`lines::TriggerEdge`). The row the keyboard
goes to, or that was just moved, is brought into sight. The head says why the order stands as
it does, with a mark before it: that every order comes out the same
(`Sheet::is_indifferent`), that none is clearly better, that the player ordered it so
so many times (`Sheet::quoted`), or in red that the order shown gives away what the
suggestion keeps. Under it stand undo, redo and the quick orders
(`triggerorder::ways`), of which only those are drawn that would change something,
and the keys. A tool's name and key are written into the head's line while it is
pointed at (`head::name_the_tool`), and never over the red one. One accent: amber is
the button that sends and the row the keys act on, and a control that is on is a
lighter plate.

A row is its place on the rail, the card, its sentence with what it does in the
brighter ink, and a mark each for optional, a target or a mode still to be chosen,
and remembered. What it is about is named only where the rows differ in it. The
rail ends in an arrowhead; where the player falls its place is a skull, and what the
game never comes to is dimmed. Where that is only feared, for not everything is
certain, skull, crossed circle and dimming are paler (`outlook::feared`). The arrows and the grip show on the row pointed at or
the keyboard's. The rows stand close together where they would only just not fit,
and from seven rows (`sheet::MANY`) each says only what it does. A row moves by
dragging (`triggers::drag`), by its arrows, or from the keyboard; a finger carries it
by its grip or after a hold, and otherwise scrolls. The others make room once the
carried row covers half of them. The order goes with a carried row
(`triggersheet::carry`), so numbers, forecast and warnings are said as it moves; it
stays a row of its own beside its twins until it is let go, and one undo takes the
whole carry back. Its picture is the link to the hover preview, because a preview
opened from the row would stand over the words being read; the row under the pointer,
or the keyboard's, lights on the table what it comes from and is about
(`triggersheet::Lit`).

*Look at the table* folds the sheet to a bar and lifts the veil: how many wait, the
sum, the clock once it is short, the way back, and the button that sends. While
folded each source carries the places of its triggers, beside the card and on no card's picture where
there is any room,
and while the sheet asks each seat's plate says what its total would come to
(`triggers::ghosts`). The player's text step scales the whole
sheet (`triggers::Size`), not below 0.9, and no window draws it smaller than a
phone does; a low window gets a size of its own that is
read at arm's length, over the whole width and below the corner's controls, with its
head in one line.

## Time and confirmation

A table whose clock runs out takes the triggers as they came. So the
order on show is sent `BEFORE_ZERO` earlier, unless it gives something away, which
only the player may do; it is kept nowhere and counted nowhere. In the last minute
the sheet says beside the clock which of the two will happen
(`triggersheet::at_zero`), and in the head's red where the player loses, or may, with
the order they came in. An answer the table refused is followed by the order on show
once more, just before zero. One that is merely late is not: it may be there already,
and an answer carries no word of which question it is for, so another would meet the
next one. The sheet then says that they go as they came.

**The button says what it does** (`Sheet::pressing`). It sends, and is one word where
the answer reaches as far as it always does; otherwise the reach stands behind it.
A reach that lays a rule is always named, also where it is what the player always
does.
Where the order shown gives the game away for certain, Enter and the button take the
suggestion instead, and *Confirm anyway* (a click, or Shift+Enter) sends it; such an
order is never kept. Where that is not certain the head warns and Enter sends. Where
every order loses there is nothing to suggest, and nothing changes.

**The forecast** (`triggerorder::forecast`) runs the order over life, poison and
draws by the same arithmetic as `outcome`, and says only what is known, beside each
row and as the sum in the foot. A row about which something is still to be decided
moves nothing: it says that the choice is open where the player will make one, and
that it is open where only the resolving shows it. Nothing is said of what a trigger
sets off that is not one of these.

What else in play has a word in it is read by `triggerorder::doubt`: who cannot lose
or win, life that cannot change, damage that is doubled, prevented or moved, draws
that are replaced, two heads with one life, lifelink and infect on the source. A row
whose numbers it touches is open. An emblem, and a spent card or an ability that
leaves such a change behind, is not told by the view, so beside one nothing is
certain either. Unless everything is certain (`Sheet::is_certain`) no line says
"loses" or "wins", only that it may. A test walks the pool so that a new change of
life, damage, draws or of who may lose cannot go unread.

**How far an answer reaches** (`triggerorder::rule::Reach`) is chosen beside
Confirm: only this time (nothing is kept), remember (the pairs above, as before and
the default), this whole game, or always. The last two lay down a rule: the order
of a set of abilities, however many copies of each wait, and a question of exactly
that set is answered by it without asking, once (`Triggers::sent`): nothing is
drawn while the answer is on its way, and a refusal, or a question that still stands
`ANSWER_SECS` later, leaves the sheet to the player. With the connection gone it
waits until that is back. A rule of the game is kept in this
device's book under the game's name, so a restart keeps it, and ends with the game;
one for always is an entry of `TriggerMemory::rules` and rides with the account.
There is no rule over a trigger without a key, for an order that parts copies of
one ability, or for more than `MAX_KEYS` abilities; the control then says why. **A
rule never risks the game**: it answers only where nobody can fall whatever the order,
or where everything is certain and no order is better, and never where the player's
side may lose life that nobody can count (`doubt`). Else the sheet opens and says
why. The same holds for going on without asking. After the third time a
player confirmed one combination by hand in a game, the head says once which reach
would spare the question, and that reach glows (`Sheet::offers_a_rule`).

**Never ask when it makes no difference** (`TriggerMemory::skip_same`) is a switch,
off until the player sets it in the foot of such a question or in Settings ›
Gameplay. It answers only where `Sheet::makes_no_difference`: every order proved to
come to the same, nothing open, no choice, no target, no "you may", and nobody out.

What was answered without the player is told in a note over the table
(`hud::recallnote`), one for all of a turn, with the marks of what answered and the
cards in their order; it asks again (the rule ends and its order stays a suggestion)
or opens the list. There each rule names its cards, and says in words what can be done
with it; one of two is turned round in place, a longer one is sorted on the sheet. The
settings switch the note off and choose the reach a sheet begins with.

**The counts** behind the head's chart icon (how often this combination came up,
which orders were chosen, how many questions rules answered, what the triggers
brought) stand in the rows' place, as the keys do, so the button and the sum stay.
They and the rules of a game are the document `trigger-orders.json` of this
device (`triggerorder::book`), bounded, never sent, and forgotten by the button
beside them.

### Answering a run of equal triggers

Hagra Diabolist and Tuktuk Scrapper ("whenever this or another Ally you control
enters, you may …") ask one target for each trigger as it goes on the stack, and
several Allies entering at once ask it several times. Four rules make that one
gesture (`recall.rs`, `client-core::interaction::series`):

- **Choosing the target is the yes.** The click on a target of a single trigger
  sends it (`answer_what_is_known`). The confirm is still asked where the click is
  more likely a slip: a target on the player's own side while others are offered,
  one that costs the player the game (`second_thought` names the reason), and one
  picked within `TOO_SOON` of the question, which is the second half of a double
  click on the one before. `Y`, `N`, `Enter`, `Space` and the buttons of an answer send
  nothing that soon, for the same reason (`Duel::own_press`). A spell and an activated ability keep pick and confirm.
- **"Don't" is a button** (`N`), wherever no target is an answer. An empty confirm
  sends nothing: `Space` is also the key that passes priority.
- **Equal triggers are aimed together.** How many wait is what the engine calls
  the same (`targeting.batch_count`) or what the question of their order listed
  (`recall::run::Order`), whichever is more. Every click aims the next one, the
  counter says how many have a target, and `Esc`, `Ctrl`/`Cmd`+`Z` or the row's own
  undo takes the last back before anything is sent (so does `Esc` for a spell's
  targets: one at a time, never all of them). Where hits on one target add
  up and only one is named, the confirm sends all of them there; destroying one
  artifact four times is nothing, so there it sends what is aimed, and "Don't"
  declines the others. `⇧Enter` sends the same (`Duel::send_the_run`): one message
  for all is only for one target for all, different picks go out one by one.
- **The preview says what the run comes to** (`targeting::preview`): the amount as
  the table counts it now, together with this player's own triggers already on the
  stack, and the life before and after. Every tile on the sheet carries it, the
  card's preview names the same number, and where the confirm fills the run the
  counter says what that leaves. An amount nobody can count says so.

The rest of a run is a `recall::run::Plan`: ordinary answers, each checked again
when its question comes. A target that is gone, a refusal, another question or the
end of the turn ends the plan and asks.

### What the client remembers

One store holds every kind of answer an ability asks for
(`client-core::recall`): yes, no, no target, a target, and "pass while it is on
top of the stack". Each is filed under the ability (`Subject`, the key the order
of triggers uses too) and for one `Span`: this turn, this game, this deck, always.
The last two are the account's (`Preferences::recall`, at most `MAX_KEPT`; the
line that has gone longest without a use makes room), the others the session's.
The older standing answers (`ability_orders`) move into it
as the settings are read.

**The client answers, never the engine.** The engine's standing answer fires before
anybody has seen the question, so it can neither look at what the answer does now
nor be stopped. The only policy sent is the pass (`Session::passes`), once a game
and only for a card the table has shown.

**It answers only the situation the player spoke about** (`recall::verdict`).
Otherwise the question stands with the old answer picked and the reason said
(`Why`): the target is gone, or several fit; an earlier trigger already destroys
it; another player controls it now, whoever that is; the hit kills, or no longer
does, or takes an amount nobody can count; what a yes does cannot be read; it costs
the player the game; an opponent has something on the stack, or has answered the
player and that has resolved (`recall::responses`); the player decides for somebody
else. An answer set in the stack panel or taken over from the older standing ones
was said without a question and asks in the same places. Giving the old answer
there teaches a memory for this turn or this game that it holds in that situation
too; one that outlives the game is confirmed for this once and asks again. Giving
another is an exception and changes nothing.

**Every answer it gives is seen, and can be taken over.** The question opens with
the answer picked on the table and the shelf naming it with the life it leaves (no
sheet: it would come up only to go again), and it goes out after a beat (`BEAT`;
`BEAT_IN_A_ROW` for the same again). Anything held down, a key, a button or a
finger, stops the clock, and a frame that hangs counts as one frame; a target or an
answer of the player's own takes the question over, and so does a stop asked for on
the stack or a marked entry on top of it; `Esc` or *Stop* silences the memory until
the turn ends. A note over the table then says what was
answered and how often (`hud::recallnote`), with *Stop* and the way to the list.

**It is taught where the decision is made**: the bookmark beside the answers (`⇧R`)
goes through the spans that make sense for that answer, and the answer given then
is what is kept. A seat or an object means nothing in another game, so a lasting
answer names "your opponent" (while there is one), "you", or a permanent by its
card; where that is impossible, the span ends with the game. The stack panel's
rows edit the same entries.

**One list** (`hud::ledge::menu::remembered`, from the game menu, the note and the
stack panel) shows everything that holds at this table, passes and the taught order
of triggers included: the span can be changed, an entry forgotten, all of them
forgotten after a second press. Settings › Gameplay shows what the account keeps.

### What a search found before stands first

A player searches their library with the same card for the same few cards. The
client counts what each card found, by deck (`client-core::searched`), and the next
search with it lists those first, the most often found on top and of equals the
latest, under "Often searched with Flooded Strand" and with a quiet "3×" each. One
card stands for all its copies; the others, and everything else, stand below as
ever. Nothing is picked for the player, and the filter works on both parts.

- **Which searches count.** Every search of the player's own library that this seat
  answers: a spell, an ability, a trigger, and the search another player's card gives
  them. The searching card is read off the top of the stack, which names a fetch land
  after its sacrifice; where the view names no card, nothing is counted. A find counts
  once the cards have left the library on view, so a refused answer does not, and an
  empty one never does. Somebody else's library is neither counted nor marked.
- **Which deck.** The deck's own id with the account, as one digest, and only while the
  client is certain which deck it plays (`Lobby::certain_deck`): not in a chair handed
  back after a restart, not where two decks share the name and neither is picked.
  A deck's variants are one deck, and a copy is a new one. An AI playing a lent deck
  teaches nothing: only this seat's own answers do.
- **What it may say.** Only cards the engine offers in this search are listed, so it
  tells nothing about what a library no longer holds, or about its order.
- **Where it is kept.** On this device alone, in `searched-cards.json` beside the
  settings (`table::searched`), never with the preferences, which travel. The file
  holds no names and no times, at most 256 searching cards with 24 finds each, and one
  that cannot be read is put aside.
- **Forgetting it.** "Forget…" in the heading opens the list above, where one card's
  finds, or all of this deck's, are forgotten.

## Ordering triggers

`docs/protocol/decisions.md` §"The order of triggers (view 86)" is the contract.
The question is an arrangement like any other: the browser locks to the Stack
tab and reads `PlayerView::trigger_order` as its rows (`Browser::rows`), one
pile, the first row resolving first; how they are drawn is §"The order of a
player's own triggers". Public token-ability identities take precedence over
printed-card art, just as on the stack, including when the source no longer
exists. Run items therefore use their shared icon, rarity frame and item detail
hover in this dialog. The log shows up to four distinct public run-item
portraits per sentence, with the same details, while preserving all names in the
text. Equipment names do not open fabricated card previews. The virtual log
still measures mounted row height. Opening an item's ordinary ability chooser
keeps its visible portrait as the shared `AbilityAnchor`; a single offered
ability remains keyboard-operable and uses the normal
arm/confirm/current-legality path before spending anything.
