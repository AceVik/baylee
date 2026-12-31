# Asking for help in the lobby

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Where the assistant can make a suggestion. **Normative.** **For** players and lobby developers.

**In short.** Check the proposal before using it. Offer only the jobs the current account and service support, and make clear what the player would send.

## The assistant

During play and on the results screen, the log can ask Central about
the latest events or an earlier turn. Only an explicit submission sends
the question and up to 100 lines ending there (400 characters per line,
12,000 combined). Names are replaced at rendering time. No chat, full
player view, replay, roster or clipboard is passed to the model. The same
worker runs an optional check of the report draft with its frozen log.
Both answers are untrusted plain text. Neither can issue a game action,
prevent reporting or submit a report. A cancelled start reply must be
discarded even if the player has already asked another question.

The zone dialog has the same worker beside its list, for a filter and for a
question about the cards shown (`zones.md` §"The assistant beside the
list").

The session offer selects `log_explanation` when Central has loaded its
printing catalog. Otherwise the existing `game_log` path remains available.
Both screens share one question dialog, excerpt builder and citation state.
The structured excerpt covers three turns by default. It freezes the last
included event and carries turn, phase and visible printing references.
The player can emphasize up to eight of those printings. Central resolves
the exact Oracle ID, printing ID and finish against its catalog. The client
uses only permitted art for that same tuple. UB links stay text-only.
Tokens and printings in a language Central's catalog does not hold are
never linked. Central refuses the whole question before it runs when one
link is still unknown to it (a digital or unlisted printing, or a finish
that printing never had). The client then asks the same question once more
without links and, if that is refused too, as the plain `game_log` question
about the same lines. It says why only when that fails as well; the sheet
keeps this until it closes (`log_assistant::Fallback`).

Both ends check replies against the request. Cause, effect, error and note
spans use one-based inclusive rows. The client maps them to the frozen book
before unfolding and scrolling. A changed reader or rewritten book cancels
the question. A request for older turns offers a metered follow-up only
when additional events fit, up to nine turns with the same size limits.

The player's own words become a search filter or a table's settings
(owner). Baylee Central does the work: it holds the provider,
its key and the prompts, asks the model and checks the answer against the
ask; the client sends the words and shows what comes back ("Die Assistent
Funktionen sollen vom Central bereit gestellt werden, der Client macht nur
die IO"). The wire, the limits and the provider settings are Central's
(`central:docs/website/assistant.md` in Baylee Central); the client's side
is `client-core::assistant` (the state machine, the checks, the form's
filling, the deck's reading) and `lobby::assistant` (the calls, the three
places that ask).

**What is offered decides what is live.** The lobby
asks Central for the offer while the builder or the form for a new table is
up, and again every five minutes there. The controls are always drawn, and
live only for what Central offers configured; everywhere else they are off,
and their tooltip says why (`lobby::assistant::Assist::off`): without a
Central account "The assistant needs a Baylee Central account. Sign in to
use it."; with one, for a Central without the assistant (it answers the
question with a refusal), an operator who switched it off, a provider
without a key or an offer that has not come yet, "Baylee Central doesn't
offer the assistant right now.". Off, the builder's wand is dimmed and
opens nothing, and `Ctrl/Cmd+J` does nothing; the Create-table page has no
"Fill in table" in its head; the import dialog keeps "Read with
the assistant" off, without tiers or the provider's line. The day's
requests spent: the entry stays, its button is off, and one sentence says
why.

**One job at a time, paced by the lobby.** Central runs one job per
account; the client asks once, then polls once a second, each a short call
on the account worker, so chat and saves never wait behind a job. A job
the player called off is cancelled at Central on the next frame, and an
answer for it is dropped. Leaving the builder, closing the form or
signing out calls the job off. A frame that only waits writes nothing to
the lobby's state: the screen is drawn again only when something it shows
moved (`assistant::Seen`).

## Searching and editing

**The builder's search.** A wand between the box and the gear opens a
popover: the prompt (400 characters, counted from 360), the tiers (Fast,
Balanced, Thorough, as Central offers them) and "via DeepSeek · 27 of 30
today", and "Create filter". The box's filter goes with the words, so an
ask refines what is there, and a line under the prompt says so. While the
job runs the prompt holds still, a two-pixel bar fills towards the tier's
limit with "6 s of at most 20 s", the button is Cancel, and a tap beside
the popover is swallowed. The answer is read again by this client's own
parser (`cardquery::parse`): a key or a value it does not know would narrow
the list to nothing and say nothing, so such an answer leaves the box
alone with "The answer wasn't usable". A usable one replaces the box's
filter, the popover closes, and a line under the toolbar carries what the
model said of it with Undo, which puts back exactly what the box held when
the player asked. The line goes when the box is edited or the builder is
left. `Enter` sends, `Esc` cancels a running job and otherwise closes.

**Deck roles.** The Stats tab counts nonland copies in the library after
setting aside the commanders. It compares each definition and Oracle ID
with the local registry. Only Implemented and Generated cards with complete
definitions count towards the sample. The bars show the fraction of that
sample tagged by deck generation for ramp, interaction (including burn)
or card draw. Roles can overlap. A dash means no eligible sample.

Each wand opens a draft for that role in the regular search assistant.
The draft uses the commanders' colour identity when present, otherwise the
colours in the main deck. Only the five colour letters can enter the preset
from the pool. Preparing it works locally. The player can edit the words
before sending them and the current search filter to Central. No card list
or deck name accompanies them. A pending manual draft is preserved, a changed
filter or prompt invalidates an incoming answer, and Undo only applies
while the search still holds the answer. The player chooses any additions
from the filtered pool and the normal format check still applies.

The statistics panel shows the odds of drawing colour sources by the
selected turn and the opening-hand effect of a proposed substitution.
Source counts estimate draws, not whether all mana can be spent in that
turn. The assistant can surface up to two matching cards from the local
pool after the client checks their availability and format.

**The Create-table page.** The assistant fills the answers the page itself
asks for. For a new table only, "Fill in table" at the right end of its head
unfolds the prompt above the questions, with a send mark at its end. The
answer fills only the fields it decides (type, chairs, life, free
mulligans, the clock by its wire name, spectators, loop policy, the name),
each marked with the wand after its caption until the player changes it; a
field the player changed while the job ran keeps the player's value. The
password field never goes to the model. Editing the prompt cancels the
request. The client supplies the check message beside Undo because a model
note can repeat instructions from pasted text. A response with no applicable
fields leaves the prompt in place. Undo restores the previous draft. Opening
the table is a separate player action. The form sends no levels for the
house AI's chairs.

Central advertises `TableLoops` before the client opts in to loop proposals.
The three policies are off, break after one iteration and draw under the
rules. Against a server without this capability, an exact standalone
command such as “Schleifen unterbrechen” or the localized field and value
can fill this field locally. Quoted fragments in longer prompts do not
trigger that shortcut. Undo and protection for intervening edits apply
to both paths.

**The import dialog.** The player may ask for an AI reading of prose, a
partial list or a clean export under the list (`Importing::can_ask`).
An edited review is protected. A GitHub file link first offers a direct
public file download (`docs/play/deck-format.md` §"A pasted link"). A
separate press sends the text to Central, up to 60,000 characters. The
client recovers explicit finishes locally, matching card, copies, list and
printing where given, including foreign names known to the pool. It reports
print, foil and etched copy counts. Every locally identified row must
survive the second reading with its section, quantity and explicit printing.
A complete, resolved export also rejects additions. On a mismatch the
original review stays in place. Prose and incomplete lists still require
the player to check the model's interpretation.
Deck sites still use pasted exports
(`docs/legal.md`, Moxfield and Archidekt forbid automated
access, MTGGoldfish is a grey area). The answer's rows land in the dialog
as a read of its own, "Read by the assistant … It can misread: check the
list before you take it.", which the player reviews, takes or leaves like
any other
(`DeckBuilder::import_assisted`); a row the stored deck could not hold is
listed as skipped by its place in the answer (`assistant::deck_read`), and
the report after taking it says the assistant read it. A text with no deck
list in it is said as such. Changing the paste, closing the dialog or
leaving the builder calls the job off, and an answer for another paste
never lands.

**Privacy.** The first time a device sends words under a provider, the
sentence "Your text is sent to DeepSeek, an outside provider, to be
processed." stands above the button; afterwards it is the tooltip of the
provider's line. The device remembers which provider it was told
(`ClientSettings::assistant_told`). The words never reach a log or
dev-control's `/state` (`Job` prints without them).
