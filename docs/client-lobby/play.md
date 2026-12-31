# Playing on a local network or drafting

[Documentation](../README.md) › [Lobby](../client-lobby.md)

**What this is.** How the lobby opens a LAN table or a draft. **Normative.** **For** players and lobby developers.

**In short.** For a LAN game, join the host and use the usual waiting room. In a draft your picks are private. Build from the pool that the host confirms.

## LAN party

People on one network play together without an account
(`docs/play/lan-party.md` is the contract;
`crates/baylee-client/src/lobby/lan/` is the screen). It belongs to offline
play and ends with it: the party is a field of `Offline`, and dropping it
leaves or ends it. There is one party and, today, one table a host opens by
themselves; a guest sees every table of the party they came to.

**The sheet** (`lan/draw.rs`) is the only new surface. The paper on Play's step
opens it while offline (`home/lan.rs`), the account's menu does at every window
size, and in the waiting room the button in the head does. Without a party it
asks for a name and then either opens a party (its name, two to eight seats) or
connects to an address; the six digits are asked for once somebody answered.
Inside, the host reads the address and the code there, chooses the network,
lets nobody else in, makes a new code and sends people away; a guest takes a
seat. Every state of `baylee_party_client::Page` has its sentence in
`lan/words.rs`. There is no search for parties and no password of one's own.
Where Windows lets nobody in yet, the same sheet says before the press what Windows
will ask and why; *Allow* lets it ask, and the switch "Let others on my private networks
join my parties" on the settings' network page (`Row::LanGuests`, on Windows only) takes that
back. `POST /shell {"lan": "firewall, first time"}` shows any page of
`baylee_party_client::samples` on the sheet of an offline lobby.
Where a build opens none (`Lan::hosting`), the sheet says so instead of offering it.

**The room** is the waiting room every table has. `Offline::perform` hands the
room's requests to the party first (`lan/party.rs`), which turns them into its
`Ask`s and `Order`s and answers at once; what came of them is in its next page,
and `Party::advance` tells the lobby. The host's client opens the table, sits
down and opens it again after a game without being asked; everybody brings the
deck that is chosen in the lobby. A guest's client does so once, and only
where it asked for the chair itself. The room gives its host no word but
*Start*, so the host's client says they are ready once their deck is chosen. What was only true alone on this computer
(every other chair is the house's) asks `lan::alone` and no longer
`Lobby::offline`.

**While they play** the host is called to the sheet over the table
(`lan/at_table.rs`) when somebody has been away for six seconds, because no
clock runs at a LAN table, and when a newcomer may be somebody from before. It
stands there as the settings do (`LobbyState::sheet_over_table`), offers to let
the house play the chair to the end of the game, and goes by itself once
everybody is back. An update never restarts a client that is at a party.

`cargo dev e2e lan_party` walks a host and a guest on one machine.

## Booster draft

On a complete set with full-size packs the host can choose Sealed or
Chaos Draft when the gateway offers them. In Sealed each player opens six
boosters and goes straight to the deck builder. Two to eight can play.
With an odd number each player sits out once. In Chaos Draft, add three
different sets in order or leave the choice to the server. Everyone opens
one pack of the same set each round.

Booster draft on the Play page opens the door: the sets on the left, the
chosen set and the open pods on the right. On a narrow window or a phone a
set opens in a sheet. There, and in a window under 800 pixels high, the open
pods have a tab of their own.

*Complete sets* lists what the gateway's build deals with the boosters it was
sold in, newest first. *Baylee packs* deals from every card there is, or from
an unfinished set, which says how many cards are missing. *Cube* takes pasted
deck rows or a saved deck. Search by name or code, or narrow the list to a
decade. The newest set is chosen when the page opens. The chosen set shows up
to five of its cards, which a pointer, a press or Enter shows large, and says
what a pack holds, how many each player opens, which cards were replaced and
which are not built yet. A gateway built before the list offers its two sets,
Baylee packs and cubes, without the cards. One without
drafts (every release up to 0.4.4) is said to have none, and is asked again
when the page is opened again.

Choose two, four, six or eight seats and create the pod. A password typed
under the seats locks it: the list shows a lock beside its name, and Join asks
for the password. A wrong one is said in the question, which stays open. After
eight wrong ones in five minutes only an invite opens the pod.

The waiting pod shows its chairs; the host starts it whenever they like, and
the house fills the open ones. While a chair is open, everybody in the pod can
invite friends: *Invite a friend…* opens the list of friends, where *Invite to
my table* means the draft. The invite comes as one to a table does, as a notice
and in the list of friends, and opens a locked pod without its password if the
inviter set or typed that password in this run; otherwise it is asked for. A
gateway that does not say `doors` in `GET /lobby/draft` has neither passwords
nor invites, and the page shows neither.

Every card of the pack is on the page at once; a phone shows them in one row
that moves sideways. The head says which pack and pick it is, who gets the
pack next and how long there is. Choose a card, then take it with the button,
Enter, a double click or a second tap. Dragging a card onto the pool or the
compact Pool button chooses and takes it in one gesture. The picture goes
once to the last pick or the button, even if the answer is late. A pack that has
already moved on cancels the gesture. The own pool stands beside the pack,
or behind the Pool button where there is no room; a tap or Enter shows a card
of it large. The large picture of a card of the pack stands over the pool and
leaves the whole pack free. While a pick is on its way the button says so and the other
cards step back. When the time runs out the house picks, and the page says
which card it took. If the pack had moved on before a pick arrived, the page
says so and nothing is sent again by itself.

After the last pack the deck builder opens with the suggested deck. What is
not in the deck is the sideboard; the basic lands stand first and never run
out. Drag a pool card into the main deck or a deck card back to the pool
or Sideboard to move one copy. *Suggest lands* fills the deck up to 40 and can be undone for five
seconds. *Suggest* brings the suggested deck back and asks first if you
changed it. *Ready* asks once and is final. Changes stay while you look into
the library, close the page or start the client again. If the time runs out, a changed deck of at
least 40 cards is registered as it stands five seconds before, and the lobby
says so. This also happens with the page closed or in another game, as long as
the client runs and you stay signed in; the table of that game says nothing.
Otherwise the suggested deck is played. A deck the gateway refuses is named
with its reason, in the builder or in the lobby.

The rounds show the standings with every match, and one button for what comes
next: play, return to the running game, or wait. Equal results
share a place. A match nobody has been at for ten minutes is lost for
everybody missing, and the table says so. After a game the client comes back
here. At the end the drafted deck can be saved to your decks.

Leaving the page keeps the chair and the clock running: the lobby says that a
draft is running and leads back to it, and on the return it names what the
house picked meanwhile. While the connection is lost the pack stays on the
page, the clock runs on and nothing can be picked; after three failed tries a
button asks at once. Confirming Leave gives up the seat to a house drafter;
once the draft is over it only closes the table. A
gateway restart ends every draft, and the page says that it is gone. See
[draft lifetime and privacy](../privacy.md) and [commands and
timeouts](../protocol/rooms.md#booster-drafts).
