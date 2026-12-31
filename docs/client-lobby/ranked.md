# Playing for a rank

[Documentation](../README.md) › [Lobby](../client-lobby.md)

**What this is.** The ranked desk, the search and AI opponents. **Normative.** **For** players and lobby developers.

**In short.** Choose the format and deck before searching. Keep the rating of the player separate from the record of that particular deck.

## Ranked play

In the lobby of panels the illustrated Ranked activity sits beside the table
list, with Tower, Daily and Weekly (two rows of two equal tiles). Its tile unfolds nothing in place: it
opens the Ranked page, and its line under the title says how the queue stands
(searching, a host found, the last result) or, idle, the account's rank and Elo
in the queue's format. The page stands a Central account's desk beside the
public ladder on a wide window (above it on a narrow one, the whole page
scrolling; a guest reading the ladder from the front door sees the ladder
alone): the standing (rank badge, Elo, the season's record, a bar of the ten
placement games while unranked), once a game is played its figures in three
equal cells (the season's win rate, its games, the games of every season:
`queue::figures_row`, `parts::stat`, the cell the Daily and Weekly detail uses
too), the deck selector, the search and its result card. A Central account can queue for a duel, check its status and
cancel there; the desk keeps one width whatever it says, so the ladder beside
it never moves. Opening or leaving the page never enters or leaves the queue.
Without a legal deck in the format, the desk shows an empty state that leads to
the deck library.

The deck button opens the common selection sheet with Ranked's format locked.
It initially hides decks with known violations, blocked cards or missing scripts.
Central may supply only counts for a saved revision. The queue worker checks
the exact frozen registration against the catalog and compiled rules before
sending any join request. An absent catalog, a missing verdict or incomplete
rules coverage prevents entry. The player sees the reason and can retry the
catalog lookup. The assigned gateway checks again.
The sheet has search, colour and eligibility filters,
sorting and a paged grid. Closing it returns to the desk without disturbing
the public standings or the library's separate search. Play uses the same
sheet with house decks, and room and reward selection reuse its deck cards.
The library and the picker use the same six Mana font buttons. Each has a
localised tooltip and a check on selection. A coloured deck must contain
all selected colours. Choosing colourless clears them and a colour in turn
clears colourless. A recorded colourless identity can be empty or `C`.
The picker and library keep their filters separate.

The ladder is the same public seasonal ladder the front door opens; its first
three places wear gold, silver and bronze medals, an empty group shows the
shell kit's empty state, and the pager offers its arrows only when there is a
second page. Guests can read it immediately. One format choice, in the page's head,
serves the ladder and the desk (the queue keeps its own while an entry waits
or is seated). Standard, Highlander and Commander each
have separate player and deck standings. The league badges share one size,
and the selected league and its available divisions have their own line.
The season button also lists past seasons. Everyone, People or AIs selects
whose standings appear (Central's `players`, protocol 3).
The current list and its scroll position stay visible while a new selection
loads. The replacement starts at the top, and a refresh of the same selection
keeps its scroll position. An empty AI group has its own message.
Opening Ranked revalidates the signed-in player's cached profile. The
page opens on the player's row across all divisions of their league.
Jumping to that row also shows the full league. A division pill narrows
the list until the player selects all divisions or a league tab. Until
the player chooses a league, division or page, a corrected standing can
move the list to the player's current row. The visible current-season
page refreshes 15 seconds after the last result. An unchanged page keeps
its rows. A failed background read keeps the last result and retries
after 30 seconds. Changing a filter takes priority over an outstanding
read. A changed page boundary invalidates later cursors and the page count.
Each row opens its player's public profile. Hovering over a row shows the
player card with the standing for that track. A position includes the total
only when the last page establishes it.
An unnamed account stays anonymous in the profile.

### AI players

AI players (`docs/history/2026-12-30-proposals/ai-players.md`) are full
players with their own names (an administrator names each account; since 0.5.0
the name says nothing of an AI), profiles and ratings, and they are always
labelled. So an AI is named exactly as a person is, but every disc of its
handle wears its kind's figure and neither letters nor a picture
(`Portraits::wear_figure`, from the profile), and one badge component
(`aibadge`) stands beside the name on the same line, never in its place: the
kind's mark (the robot for a house level, our own spark for a language model
(`art/baylee/ai-mark`), linked circles for Baylee AI, a chip for a kind this
build does not know) and the label Central relays, cleaned of hidden
characters and capped at 40 characters (`client_core::aiplayers::label`), in a
compact chip of the kind's ink, read aloud as "AI player: label (kind)" with a
hint that says it plays from its own view and, for a language model, that its
provider receives the moves. Where the line is narrow the name keeps its room
and the chip gives way, down to the kind's mark (`aibadge::named`). A ladder
row reads name and chip; a match found says "Opponent" and a result card
"Against" with the opponent's handle from Central's list of participants
(asked once per match, before the seat is taken) and the chip beside it (the
assignment's or the result's `opponent_ai` until the list answers); an AI's
profile wears the chip under its name in the book and says on its first page
that it plays from its own view. At the table the plate and the players' strip
name the seat by its handle and draw the kind's mark where a house chair wears
the robot, the badge read out in their hint (`docs/client/roles.md` §"Who is
answering for a chair").

A person's own profile carries "Against AIs" on its first page: the games
against AI players with the share won, the AIs beaten by name, newest first,
and the line that this device counted them. Central
sends no such history, only each settled game's `opponent_ai`, so the client
counts the games it entered and saw settle (`receipt::against_ai`, once per
game however often its receipt is read; `client_core::aiplayers::Records`,
kept per Central account in `ranked_against_ai`). The game that was the first
win against an AI says so on its result card, under "Against".

Whom a search accepts is the person's own choice, never preselected:
People only, Local AIs (the house levels and Baylee AI, whose play stays on
the operator's servers) or All AIs (also language models, whose provider
receives the game's moves; the choice says so in one plain line). An
account's first search opens a sheet with the three choices and what each
means, none picked; Search stays grey until one is, and only Search keeps it
and searches (`ranked::choice`). The choice is kept per Central account in the
device's settings (`ranked_opponents`) and sent in the replica `Join` as
`ai`; without one the join says people only. After that the desk shows it as
a segmented control under the search, with its meaning under it; every
meaning stands in the same grid cell, the others hidden, so the room is as
tall as the longest in that language and text step and nothing moves when the
choice does. Changing it while a search waits moves the search: Central
keeps a ticket's choice for its key, so the worker cancels it and joins again
with the same deck under a new key (`native::switch`), while the desk keeps
showing the search and its clock from the original start. A match that comes
in the poll already under way is played when the new choice takes that
opponent (a person always); an AI the person has just turned away is
cancelled with the ticket, and the search joins again.

## Finding a match

While a search waits and accepts an AI, Central names the earliest second an AI
may be seated (`ai_fill_in_at`). The search card reserves the countdown's room
from its first second; for the last fifteen seconds before that time a calm
"AI opponent in 0:12" fades in there, with tabular figures, the kind the search
accepts and a one-click People only, and fades out before it would say zero,
when the search simply goes on until Central seats someone. A person found
first simply goes. The countdown counts on Central's clock, learnt from the
`queued_at` of the join that minted the ticket, and the worker polls on the
second near the time, since fill-in happens inside the account's own status
poll. Leave stays in its place, greyed while its answer comes.

Central refuses the search of a player whom one of its administrators keeps out of
ranked matches (`central:docs/administration.md` §"Kept out of ranked matches").
The worker then asks why (`ranked::Request::Barred`, after a refused join alone), and
the desk says until when and the reason in the place of a refusal, without *Retry*,
until the next search. A Central that does not know the question leaves the refusal
as it was.

The signed-in Ranked desk automatically requests the selected deck's Elo,
sending Central hashed card identities and copy counts from the main deck
and sideboard. Filtering and paging never request other decks. The returned projection
names its source, edit deduction and placement progress. The worker binds
the result to the account, format, deck and saved revision. Looking at a
projection does not reserve a seat or change either rating.

After a game, the worker replaces the pre-game preview with Central's
settled deck Elo, rank and placement count before releasing the frozen
deck. This requires the same account session, ticket, match, seat, format and
deck commitment, and for the desk also the saved revision. If any binding
is missing, the desk requests a new preview. The player and deck scores can move independently.
Central considers both players and both decks when rating the deck. A win
as a heavy favourite can earn less than half a deck point. The result card
explains why this rounds to zero.

The selected deck is frozen before a queue entry is sent. The waiting card
keeps that version's illustration, artist, identity, counts and rating even
if its owner subsequently edits the shelf copy. Central selects the
verified game host and the client opens a separate seat connection to it. The
home gateway and chat session continue on their original connections. The
queue card displays elapsed time, cancellation while waiting, deck recovery
and the option to resume a previously opened game. Once Central settles that
game, the receipt shows each rating change. A league or division change in
either direction, or a new Champion podium place, plays once per track of a
locally entered match. The player sees their rank on the result screen and
the deck's in the lobby. If the receipt arrives after the return, both play
in sequence there. Both badges and rank names remain visible while a moving
line of light reveals the new crest over the previous one. It sweeps upwards
on a rise and falls on a demotion. The new league sets the timing.
Reduced motion shows the new face immediately and keeps the ring still.
Placement counters always
belong to the selected format and track.

## Recording a result

The result sheet reserves two fixed cells for the signed player and deck
Elo changes. The worker asks for settlement when the game ends. If Central
answers first, the client leaves up to one poll period for the engine's
final frame to arrive before releasing that socket. Only the matching
game, match, seat and format can populate the cells. Replays, spectators
and other games never inherit a previous receipt. When Central released
the match without a rating, the sheet says so. When no rating has come
after 20 seconds, it says that the rating is not confirmed yet, and a later
receipt still takes the cells. Missing results fall
back to the lobby when the player leaves. The hover cards keep the deck
titles and ratings that were confirmed during the game until the table
closes, although the game's socket is released with the result.

The loading cover and table hover use the same deck summary. Once a client
has the assigned socket, it asks Central for the match's `TableDecks` on its
authenticated account worker, without a title. Only a Central that has
answered this in the current session receives the frozen deck's title
(`Account::ranked_table_decks`). The two participants may read those titles
and the season record for each host-confirmed deck pool.
The title is display text, never an identity for a rating. The response
includes no deck ID, card list or shelf data. Central shows the other seat's
title and record once the game has started, so the worker repeats an
incomplete read six times, over about two and a half minutes. What is known
stays shown meanwhile, and the cover waits for the first answer only. A
title Central refuses, for instance because its terms are out of date, is not
sent again in that match, and the player is told nothing. A Central that is
older, or has this switched off, refuses the question. The captions then stay
empty, the game is unaffected and the player is told nothing. Old clients cannot supply a title.
For casual games the room already publishes deck names and formats. Only
verified ratings decorate a deck, independently of its owner's best deck.

The assigned host receives a game-scoped admission. When it requires new
terms, the client shows the verified origin and the version published at
Central. Accept continues that assignment. Decline releases the reservation.
Long games renew their own admission while the original seat remains open.

On macOS the passive window tests selected by `cargo dev e2e ranked_`
exercise the public board against loopback data and drive the queue on the
Ranked page, opened from the native lobby's tile. The latter uses a synthetic account and queue replies
through an explicit development fixture, which also answers the AI players'
pieces: AI rows and the ladder's filter, the first search's sheet, the
countdown and People only, and a result against the house. The gateway integration test covers
the separate network path through Central and the assigned game host.

A match with two hosts goes on with one when the other stays away
(`central:docs/gateways/ranked.md` §"When one host stays away"). Its status is
`Playing` either way, so the worker asks Central who hosts whenever play begins
or goes on after a pause, and every 30 seconds while there is one
(`replication::Hosting`). With one, a notice at the table says what the sheet of
a single-host match says (`RankedSingleHost`). It is said once, and goes when
two hosts are back.

While Central has the match paused, both players read the same sentence whatever
the reason (`RankedVerifierHold`), and another one when the hosts disagree
(`RankedReviewHold`). Each says that the match ends unrated after five minutes:
the pause has that end in every case, and nobody's return moves it.

A choice that Central refuses with `Conflict` waits for the next status
(`net/replica.rs`). If only the generation was out of date and the match is
still at the head the choice answers, the same command is sent again under the
new one. Otherwise the choice is dropped and a fresh snapshot asks what there is
to ask.

It cannot be carried out twice. Central first checks the command's generation and
refuses an old one. Then, before anything else, it looks for the command's ID among
all commands of the match, whatever their generation: the same player, parent and
body get the receipt of the first attempt, certified or not, and anything else
under that ID is a conflict. So a certificate that comes between the
refusal and the next attempt changes nothing but the head. Nor can it answer
another question: it names the head the player saw it at, position and chain,
which is every input of the match up to there. The engines ask the same there,
whoever hosts, and Central takes a new command at its present head only.
