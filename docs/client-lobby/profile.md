# The player card and the player’s book

[Documentation](../README.md) › [Lobby](../client-lobby.md)

**What this is.** From a name or portrait to a profile. **Normative.** **For** players and profile developers.

**In short.** Point at a player for a quick look. Open the book to turn through their public record. The cover and frame must belong to the player or deck you chose.

## Player profiles and ranked portrait frames

The player card, a person's menu, a seat, a contacts row and a named
leaderboard entry open the same book through `ranked_profile::Page::open`.

### The player card

A seat, a contact, a chat author and a leaderboard row share the card
with the table's plates and chips. Rest the pointer there to read it.
Follow the pointer onto the card to press its book button. A right click
on the player also opens the book. Hold a name on a touch screen, or hold
a plate to pin the card and use its book button.

The public profile supplies the player's standing, medals and winning
streak. The selected deck's own record supplies its frame. The card
matches a published cover by public deck version. Where the room has
only a title and format, exactly one cover must match both. Away from
a game the card can show the most recently played published cover.

The table knows the commander's printing independently of Central.
The card uses a credited Scryfall art crop for each commander, or the
cover printing if there is no commander. The artists' names sit at
the lower edge. The deck colours stay visible until the art arrives.
The client never extracts an illustration from a full card image.

Without a deck the social card is 280 units wide. A private profile
still shows the portrait, name, known presence and available actions.
The comparison uses finished duels on this device matched by full handle.
At the table the live figures take the place of the social controls.

### The profile as a book

A profile is an open book (`lobby/profilebook`). Its bookmarks are the
chapters: Overview, Ranked, Decks, Awards and Games, and in the reader's own
book Look, which lays its sheet over it (`ranked_profile::draw`: the private
banner, favourite deck and up to three pins). A guest and somebody without a
connection have Overview, Decks and Games. A visitor of a profile that
is not public has the Overview alone, with one sentence that says so.
The open bookmark, the ribbon's end, the headings and the first letter of the
name have the colour of the player's league.

- **Bookmarks.** Tongues of leather sewn to leaves, at most three over each
  page (`client-core`'s `profilebook::tab`). They come out from behind the
  pages: `tongue.wesl` draws a tongue with its grain, seam, thickness and its
  shadow on the leather behind, and `leaf.wesl` (`edge`) then draws the pages'
  own painted upper edge over their ends, with the shade the paper throws.
  The edge bows, so each tongue starts from where the page ends above its
  middle (`page_top`) but follows the bow by a third only (`TAB_LEVEL`), so
  the heads stand nearly in a line under the beam (`TAB_TOP`); each has a
  slight tilt and length of its own (`TAB_SEWN`). A word too long for its
  tongue is set smaller before it is cut. The open chapter's is cloth in the league's metal, upright
  and furthest out. Under the pointer or the keys a tongue is drawn out a
  little further and keeps its tilt (`rise`). On a small page they stand in
  their row on a band of leather and end behind the paper's straight edge.
- **The ribbon** lies between later leaves; only its end shows, under the
  right page's foot (`RIBBON_END`, a cut of `book-ribbon.webp`). Nothing lies
  on the paper but what is written, so a row has its page's whole width.
- **Type.** Three weights of the book's face tell what matters
  (`pen::Hand`): `Name` for a name or a key figure, `Strong` for what a line
  is about, `Serif` for plain matter; second lines are the sans, asides
  slanted. A heading is in the league's ink over a double rule. A result is
  a shape with the language's letter in it (`Pen::outcome`: a filled disc
  won, a ring lost, a half-filled disc drawn), and a lost game's Elo is
  lighter as well as red, so neither is told by colour alone. What matters
  less is written smaller and lighter in weight, never paler: every ink
  (`INK`, `FADED`, `RED`, `league_ink`) stands 4.5 : 1 on the paper at its
  darkest, the shade beside the fold (`DARKEST_PAPER`). Only heavy letters
  of 24 units and more (the name's initial, a rank's name) and ornaments
  take the league's metal in more light (`Pen::bright`, 3 : 1, the measure
  for large type), so the league's colour is still seen on the page.
- **Air.** What a column has left under its last row is shared out between
  its groups, at most 30 units each (`breathe`); no group changes its leaf,
  column or order.
- **The story.** Beside the portrait the book tells in one or two whole
  sentences when it was begun and how many games were played and won
  (`overview::story`, `BookStoryBegan`, `BookStoryGames`). Each sentence
  stands by itself and is left out when its fact is not known; the month and
  the numbers stand where no language has to bend them, and the count picks
  each language's plural form. Where a small page has no room for it, the
  short "with us since" line stands there. The story and the figures count
  the same games (`overview::played`): this device's own count, or the
  ranked record where that holds more (a new computer, a visitor), and then
  the sentence says that they are ranked games (`BookStoryRanked`).
- **The name** has its line but for the short tag; it is written smaller
  where it is long (`Pen::fitting`, never under 24 units) and ends in its
  three dots where even that is not enough. What an artificial player is
  stands in a line of its own under the rank.
- **Where it lies.** In the home's picture (`Kind::Home`), over any other page
  of the lobby (`Kind::Over`, with a plate of its own), or as one page in
  leather that fills a small window (`Kind::Page`), with the bookmarks in a row
  that scrolls sideways and a foot that leads back, says which leaf it is and
  names what is on the next. The first page of a guest and of somebody without
  a connection says what the book would hold and leads to signing in or to a
  gateway.
  The reader's own book is one of the lobby's pages (`LobbyState::read_book`,
  `reads`): in the home's picture the top line stays over it, and a small window
  shows the book alone. It belongs to the page it was opened on, and one rule
  says whether it still lies there (`LobbyState::book_open`, `home/book.rs`): it
  closes the moment another page comes up or something else takes the screen,
  whoever brought that up, and does not come back when that goes. The editor and
  a replay lead back to the same leaf, and a sheet lies over it. Every entry of
  `over::OVER` says which of the two it is, so code that leads to a page never
  has to think of the book. While it is open nothing under it answers a key or a
  press (`tests/book_pages.rs` walks every page). Another player's book lies
  over whatever is open. At the table a strip gives the active player,
  the clock, whether an answer is due from the reader and a way back.
  The hand, keyboard and automatic passes wait. With ten seconds or less
  for the reader's answer the book closes and leaves the question open.
  It opens once its paper has loaded (`art.rs`), so its ink is never read
  against the dark.

## Your own book

- **What it says.** `profilebook::facts` gathers it as plain values, each an
  `Option`: a number that is not known is left out and never shown as 0. What
  only a native account knows is told by `ranked_profile::tell` (`Told`), and
  the book asks that module for a format, a season or a sheet (`Ask`). Records
  over games, the Elo curve and the games against AIs are this device's own and
  say so. A visitor reads public results from Central and the signed-in
  gateway. The two-player record appears only after the last page of
  public games has arrived. It counts duels with the reader named in the
  other seat and stays out of the reader's own book and its preview.
  A session remembers up to thirty visits
  and asks again on opening after five minutes. A failed section can be
  read again in place.
- **Rankings.** Each played season has its own spread. The index gives
  the months the season covers. A curve shows the confirmed games available
  for that format in the current season. Its dates and highest point belong
  to those games. The season totals below come from the full standings.
  A deck can appear among the best only with a published cover and an
  exact match on its public board key and format.
- **How it is laid out.** A chapter is a list of groups of rows with fixed
  heights (`pen::Group`). `client-core`'s `lobby::profilebook::flow` puts them
  on the pages, and starts another leaf where a group no longer fits; the same
  groups run in one or two columns on a small page. Every place of the design
  is a constant there, in per cent of the picture.
- **Decks** (`profilebook/shelf.rs`). The left page is the shelf, the right
  one the deck that is pointed at, with its picture, its record, what is wrong
  with it and everything that can be done with it. What matters most comes
  first and larger (play it next, edit), then a grid of the others (rename,
  duplicate, history, favourite, folder and tags, sleeve and playmat), and
  delete alone at the end, with an Undo for six seconds. Leaving the Decks screen, closing the client or
  leaving a phone's screen ends that time and sends the deletion. While it stands
  no other deck can be deleted: a second press where the first one was takes
  nothing more away. Over the list stand the search, the formats
  the shelf has, the colours, favourites, "all cards playable" and the order;
  Collections shows the folders and tags in the list's place, and Templates
  shows the house's decks, which are read, taken and taken to play. The first
  press on a row points at the deck and the second one opens it; the pencil at
  the row's end opens it at once. A house deck's row ends in a plus sign, which
  adds the deck to the player's own, and an eye, which reads it; the right page
  also takes it to play next. A row with a picture names its artist
  at the end of its second line, cut where it is long; a name nobody knows yet
  takes no room, and where there is none for a known one the row goes without
  the picture. There is one form of the list, and no switch between tiles and
  lines. In a single column a row leads to the deck's
  own page behind the list. What cuts the list down is the lobby's
  (`DecksPress`), so it holds while the editor is open.
- **Games** (`profilebook/games.rs`). The reader's games, the newest first
  under their months: this device's records, the gateway's hosted games
  (`GET /replays`) and the ranked games Central has kept
  (`ranked_profile/games.rs`). Central gives a
  game no id. This device's journal names the replay of a ranked game it saw,
  and otherwise the opponent's handle, the day and the result make a hosted
  game and one of Central's one row (`client-core`'s
  `profilebook::story::rows`). Where Central does not name the opponent they
  stay two: a casual game must not show an Elo it never earned. The right page
  tells the pointed game: who played with what, turns, minutes and Elo, whether
  it is known to play the same (exact, checked, unverified), the ways to
  watch it from every seat it offers, archiving, the consent for one's hand,
  and the opponent's own book. Below that stand the figures over all of them
  and the way to the seasons. A page that a
  gateway serves has no session at Central and shows the gateway's games only.

## Reading another player’s book

- **A visitor's rankings** open on the current played season. The edge index
  leads to the others, newest first. Central supplies each standing and
  any known position and field size. Only games confirmed for the current
  season supply its curves. An unplayed season has no leaf.
- **A visitor's decks** are covers. A printing opens large. The public
  board key and format join a cover to its current record. The owner's
  Decks page holds the switch beside each deck and opens a public preview.
  The release switch for publishing is described in `docs/privacy.md`.
- **A visitor's games** come from `player_replays` at the signed-in gateway.
  The reader turns back through the months, newest first. A short or empty
  answer can have a cursor. After five follow-ups without another game,
  the next read waits for a press. Only a public opponent name opens a book.
  Watch asks for the public tape and the viewer returns to the same leaf.
- **What is not public.** Central answers `Rejected` alike for a private, an
  unknown and a deleted account and for a question it does not know, so the
  book never says which. A refused profile leaves the Overview with *This
  profile is not public*; a refused list of games, and awards that are refused
  or empty, are one sentence on their page (`Phrase::BookClosed`,
  `BookGamesClosed`, `BookAwardsClosed`). None of it is an error, and nothing
  goes on waiting; only a read that failed says so, and is made again.
- **A list and its leaves** (`profilebook/leaves.rs`). A list runs over as many
  leaves of its page as it needs; the wheel, Page Up and Page Down and the
  small arrows under it turn them, and what is pointed at follows. The keys
  walk the rows with the arrows and go on at a leaf's end; `/` goes to the
  search, `Enter` or `↓` from there to the first row found. On a small page
  the filters are folded away behind the word *Filters*, so that the list
  begins on the first leaf. The lobby's top line lies under such a page, so its
  foot also has the way back to a table the reader sits at.
- **What a press means** (`profilebook/meant.rs`). A press carries a place in
  the library, and the library may be read anew before it is pressed. The book
  notes which deck or game each place stood for when the page was written; a
  press goes to that one, and nowhere once it is gone. A sheet over the book
  wrote its own presses, and they stay as they are.
- **When it is read** (`profilebook/follow.rs`). Only when something changed that
  the book is read from, and once a minute for the day it names. Of the two
  long lists the open one is read at once, and the other when it has been quiet
  for a moment or somebody turns to it.
- **Awards.** Central's own order and grouping (`own_awards`, `player_awards`;
  `client-core::awards`); names and sentences are the website's, kept alike in
  `locales/*/interface/profile-book.ftl` and Central's `badges.ftl`. A locked
  medal stands there quietly with its first step. "Next up" are the three
  that are closest to their next metal. A Central that does not know the
  question answers `Rejected`: there are no awards to show then, and the
  session is untouched. A read that failed keeps what stood before.
- **Pointing.** What the pointer or the keys rest on gets small brackets in
  ink and is explained at the foot of its page, never in a box over it. On a
  small page a tap opens the note on a slip of paper over the foot, and the
  next tap puts it away.
- **Turning.** `lobby::profilebook::Turner` says what is seen at a time and
  `leaf.wesl` draws it: up to five leaves fly for a far bookmark, a press
  during the turn sends it on or back from where it is, and the ink of the new
  pages comes in line by line. The paper is the picture itself, sampled as the
  home samples it, so that it cannot be told from what it covers. A small page
  slides; with reduced motion the ink only fades. Each turn sounds once.
- **By hand.** `/seed {"profile":"own"}` (`many` for a shelf of eighty decks and
  two hundred games, `house` for the house's decks, `filed` for the shelf's
  collections, `visitor` for six seasons, `visitor-one`, `visitor-none`,
  `visitor-de`, `visitor-ru`, `visitor-ja`, `visitor-loading`, `visitor-failed`,
  `unshown` and `refused` for one who shows little or
  nothing, `new`, `guest`, `offline`, `clear`) lays a sample book out for a
  picture and opens it.

A column of the Elo history selects the matching result with the player's and
deck's Elo changes. The chart and personal records cover only confirmed games
observed here, dated by arrival in UTC. The desktop Watch action appears only
for an exact game and seat in the active gateway's accessible replay library.
Only honours still present in Central's confirmed list can be pinned. A deck
uses the shelf's credited illustration.

The season totals come directly from Central, including older seasons. For
the selected format the client looks up the player's and best deck's league
positions in the all-players board, across divisions. The lookup is limited
to twelve pages per track. Only a verified match on account and published
deck version yields a position. Owned Ranked items earned during the season
open the shared reward dialog from the summary. Opening a reward grants
nothing new.

Avatar discs and social hover cards share a bounded memory cache keyed by full
Central handle. The highest confirmed player standing across formats supplies
the portrait frame. The account hover card adds the player's recorded deck
games, win rate and best streak. Clicking the handle opens account actions,
including copying the full handle and opening the profile or Tower medals
when they are available. Each public reply must match the complete name and tag.
Only one background public read runs at a time, and a confirmed match receipt
refreshes the owner's record. Account changes detach the previous mailboxes.
An unavailable read preserves the last confirmed record, while a rejected
identity removes its cached frame. Replacing the body of an open sheet
preserves its scroll container, header and focus targets.
