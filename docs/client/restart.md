# Coming back after an update

[Documentation](../README.md) › [Client](../client.md)

**What this is.** When to offer a restart and how a game resumes. **Normative.** **For** players and update developers.

**In short.** A ready update can wait. Only offer to return to a game when the next client can use the saved state. Do not promise a seat that the host controls.

## Restarting into an update

Closing the native window or application is a disconnect, including macOS
Quit's direct `World::clear_all`: it never sends `POST /lobby/depart`.
There is no shutdown resource retaining a second session-token copy and no
global restart exception flag. The hosted game's reconnect policy applies
to both ordinary shutdown and updater relaunch; explicit table actions
remain separate. Native lobby tests exercise the real window-close systems
and direct world teardown against a bounded loopback HTTP recorder.

**The offer.** `Shown::Ready` (staged and verified) draws the ready card
("Restart now and carry on right where you are – or later: it installs when
you quit", **Restart to update** and **Later**; `update.md` §"Updating"): in
the lobby's corner, and over a table's result once the game is over, at the
top of the window. During a game nothing stands and nothing restarts (before that the offer stood at the table between two questions):
the table's menu has a line, "Update X ready – installs when you quit". A
download, a failure or a link never stands over a table either.

**A networked game holds it back.** A table speaks its engine's protocol to
its end (`docs/history/2026-12-30-proposals/games-survive-restarts.md`), and
an update does not say which protocol it speaks. A client that installed one
on the way out of a networked game could come back and be refused its own
seat, in ranked a forfeit. So while this player has such a seat a quit
leaves the update staged, no restart is offered, and the line reads "Update
X ready – installs when you quit after your game". The rules are
`client-core::updating::games`, the lobby's part is `lobby/resume/games.rs`:

- A game counts from the moment its table opens (`Opening`, `Playing`),
  whatever its connection does, and until its result. A house game in this
  client does not (it resumes from its record), nor does watching one, nor a
  table that refused this client's version already.
- It is written to `games.json` beside the staged update, so that a client
  that was killed at the table, one closed at the front door and another one
  on the same installation wait too. With an update ready the lobby asks the
  gateway for the account's own seats (`GET /lobby/seats`) after the
  sign-in, after every table and once a minute while it waits. Ranked
  matches are not in that list: Central's queue says whether one goes on.
- A seat this client has not sat at for 24 hours holds nothing. An empty
  table is held for as long and then ends (`HOLD_SECS`).
- `restart_keeps_a_networked_seat`: away from the table the update goes in
  all the same when the seat's gateway already runs that very release and
  still speaks this client's protocol. Never for a ranked match, whose
  gateway Central chooses, and never at the table itself.

**Leaving** (`lobby/resume.rs`, `restart_on_request`). "Restart to update"
writes where the player is to `resume.json` beside the settings (`0600`,
atomically), leaves the relaunch helper behind with the handoff on its
pipe (`update::native::restart`, `baylee_update::relaunch`), and quits; the
staged update installs on the way out exactly as on any quit (`Updater`'s
`Drop`). The helper is the client's own executable run with
`--baylee-relaunch` (`main` returns before anything else for it): it reads
its stdin to the end, which is the old client ending, waits for the
installation's lifetime lock (the old launcher gone too; the launcher is
permanent in every package and refuses a second launch, so an older one
cannot be taught to wait), then starts the package's launcher with
`--resume` and the handoff on its stdin, and exits. The launcher passes
both to the runtime it starts, every launcher ever shipped included. A
client the launcher did not start (a development build) is started again
directly. `crates/baylee-update/tests/launcher.rs` runs the whole chain
through the real launcher, installed update included.

**What crosses** (`client-core::resume`). The file holds no secret: the
gateway, the username or that it was a guest, the lobby's screen, the
hub's tab, the open settings section, the deck open in the builder (its
unsaved rows are the builder's own draft, restored when the same deck
opens), a waiting room, the game (hosted: its id and seat; the house's:
its record file, the seat, the seat names and the engine's hash), and how
the table was being looked at (this game's arrangement, the visited seat,
the hand drawer, the question's fold, the zone dialog). The handoff holds
the file's nonce and the session, and travels only through pipes; never a
file, an argument, the environment or a log. A hosted seat's own token
does not travel at all.

## Restoring a seat or a screen

**Coming back** (`take_resume`, `drive`, `restore_the_look`). Only with
`--resume` is the file read; it is deleted as it is read, taken or not, and
a leftover file of a start without `--resume` is removed. It is taken only
with a handoff carrying its nonce and while it is ten minutes old at most
(`resume::accept`); anything else is a normal start with "Could not
continue where you left off". Then:

- **The house's game** is rebuilt from its kept record
  (`records::read_kept`, `host::install_resumed`,
  `Session::resume_recorded`): every recorded input applied through the
  live answer path (log, counters, policy windows), every hash the record
  wrote checked, and the end compared with the hash the restart wrote
  down; a difference refuses it ("The game could not be rebuilt exactly as
  it was"), and the offline lobby opens instead. The record goes on in the
  same file. The house's answers are replayed, not asked again; what it
  plays from there on is its own. Local games are untimed, so no clock
  crosses.
- **A hosted game**: the gateway is chosen again, the session taken up
  again (a guest's from the settings, as ever; a Central account's bearer
  renewed on the first frame, its gateway found by the session that crossed
  since its list comes with the sign-in, and the old client leaving without
  signing out at Central, which would end the session here; Central itself
  asks for the password again, so chat stays locked and the session ends with
  its gateway token), and the first listing asks
  for the chair (`Lobby::resume_seat`, before any other chair, listed or
  not): `POST /lobby/games/{id}/seat`, which hands the signed-in account a
  fresh ticket for its own chair and only to it (`docs/protocol.md`; no new
  route). The engine held the chair meanwhile (`Deadline::StandIn`, the
  reconnect window, 180 s by default; the house stands in only after it,
  and only while another player is at the table: alone with the house the
  game was paused; `docs/protocol/seat-socket.md` §"Leaving, and losing the
  connection"), and the table says "Back at your table – your seat was held
  while you restarted" for eight seconds, or, where the seat's own view says
  the house stood in (the window had run out), that the house played for the
  player meanwhile. The lobby's screen is not put back under a game. A
  waiting room comes back as the room.
- **The lobby**: the hub's tab, the settings section and the builder with
  its deck, once the lobby has settled (at most 30 s).
- **The table**: once it has a view, its arrangement switch, the visit,
  the drawer, the fold and the zone dialog, written once and only where
  they differ.

**What it does not do.** A browser or phone build replaces nothing and so
has no restart. A restart the player starts by hand (not through "Restart
now") comes back to the normal start; a hosted chair is then still found
by the listing as before (`reclaim_a_seat`). Windows hands the pipe through
a launcher started with `CREATE_NO_WINDOW` by inheritance, which is
untested on a Windows desktop as of this writing; a lost handoff is only a
normal start.

**Tests.** `client-core::resume` (the file's round trip, stale and foreign
files, the offer's timing), `gamehost::session::resume` (a record resumes
to the same game and goes on as one record; a lost line refuses),
`host::tests::a_house_game_restarted_in_process_resumes_to_the_same_hash`
(through the kept file, a lost step refuses), `lobby::tests::seating`
(the restart's chair first, a room as a room, the house's table offline),
`update::tests::the_restart_offer_never_interrupts_my_pending_decision`,
the launcher chain above, and the gateway's
`e2e_resume::a_restarted_client_takes_its_chair_back_with_its_session`
(socket closed mid-game, the chair handed back to the session, a stranger
refused, the old token dead, the same table).
