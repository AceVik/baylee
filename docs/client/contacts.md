# Contacts and invitations

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How a friend sees you and how to invite them. **Normative.** **For** players and social feature developers.

**In short.** Choose your availability in the drawer. Being at a table is a separate fact. Check who can see it before offering a way to join.

### The contact status

A player chooses how friends see them,
**Online**, **AFK** or **Offline**, and the client says on its own whether
they are **playing** or **at a table**. Baylee Central keeps the choice, for
every device and gateway of the account, and never stores what the account is
doing (Central's `central:docs/website/push-socket.md` §"Status"; types in
`central_api::presence`, re-exported as `client_core::social::presence`).

- **The choice** is made in the drawer's status menu (`DrawerPress::Status`:
  three rows with a check on the chosen one) or by `/online`, `/away` (`/afk`)
  and `/offline` (`/invisible`). `Social` shows it at once and hands the
  bridge `Effect::Choose { choice, was }`; `social/central/status.rs` sends
  one request at a time on the account's worker, the latest choice winning.
  Central's answer is the stored choice. A refusal puts back what Central last
  kept and says so in a toast (`ToastStatusRefused`; `ToastStatusTerms` when
  Central's terms changed under a running session: no chat session starts
  while terms wait at a sign-in, so only then can the choice meet them, and
  the toast does not open their sheet, which stands at the next sign-in).
  The choice is also kept in the chat's state file, so the menu is right
  before Central has answered.
- **Until Central has said the choice** after a sign-in (`Social::await_choice`;
  it comes as the push socket's `me`, or from `presence_choice`, asked again
  a minute after a failure), the client tells its game gateway `invisible`:
  an account that chose Offline on another device is never shown by a
  gateway in between.
- **Offline is offline everywhere.** Once its push socket has said who is
  online, Central alone decides whether a friend
  is shown and whether as away (`contacts::shown_by_central`); a game
  gateway's presence only adds the table's name where it agrees with what
  Central says the friend is doing, or Central says nothing. A friend Central
  does not list is offline whatever a gateway says. Until the socket has
  spoken (it is down, or a Central without one), the gateway's word stands as
  before the status: a friend who chose Offline tells its gateway so too.
  The gateway is told the
  choice as its own `Status` (`Social::status`): Online → `online`, AFK or
  ten idle minutes → `away`, Offline → `invisible`. An older Central whose
  frames carry no `states` reads every listed friend as online; one that
  rejects the reading of the choice while the session still stands
  (`check_active`) keeps none, so what this device kept stands and the
  account is uncovered (a choice sent there is refused). A rejection alone
  is no answer: an ended session is rejected too.
- **What the client reports** (`social::doing::doing`, said by
  `Session::report_presence`): `Playing` from the moment a seat is handed
  over, online or against the house AI, until the result stands; `Table`
  while the player has a chair at a table that has not started; nothing while
  watching, in a replay or in the deck builder. With it goes whether ten
  minutes passed without input (`AWAY_AFTER_MS`). It is said after every
  `ready` of the push socket, since Central forgets it with the socket, and
  then only on a change, at most once in 2.5 s (Central takes 30 a minute).
- **The table goes with it** (a friend sees which table a
  friend sits at through Central; Central's
  `central:docs/website/push-socket.md` §"Tables").
  For a waiting table `social::doing::shared_table` reads the listing.
  For a running game the seated client asks its gateway over the social
  socket (`central/following.rs`). A reply for the current seat names the
  game even if a search hid it or a house game began before the listing
  arrived. It carries the gateway origin, game id, table name (at most
  64 visible characters), seats and how many are taken. A game on this
  computer has no spectator socket. A password, a host who closed the
  table, a private game without a ranked offer or a reply outside `presence::Table::valid` leaves
  only “Playing”. A running game also needs `friend_watch` on. The bridge sends
  it (`central/status.rs`, `shared`) only once the account's `share_table`
  is known and on. On sign-in and reconnect the bridge combines Central's
  two sharing preferences with the gateway's other chat settings and sends
  them back. A setting the player changes reaches the merged snapshot at once
  (`central::request`), so a report without the table follows within 2.5 s
  and a later snapshot cannot put back the gateway's earlier word. And only
  after the socket's `ready` said `"tables":true`: Central's requests refuse
  unknown fields, so an older Central would refuse the whole report, activity
  and all; there the client sends none and friends read "At a table" as
  before. A taken seat, a rename, a password set or the player getting up
  changes the report and is said again.
- **A friend's row** reads "Playing" or "At a table" where only Central knows
  (`PlaceInGame`, `PlaceAtTable`; an unnamed place is `Place` with an empty
  name, read through `contacts::place_name`), and the table's name where the
  friend shares it. The push socket's `table` frames (`lobby/central.rs`,
  `take_frame`) keep each friend's table in `Seen::tables`, only within
  Central's bounds, forgotten when a frame clears it, a `presence` frame no
  longer lists the friend or the socket goes, and at most 300 at once.
  `contacts::shown_by_central` takes, in this order, the game gateway's own
  place of the friend where it agrees with Central, then the shared table,
  then a place without a name; the shared table gives the place its name,
  seats and taken, and its game (to join or watch) only when its origin is
  the gateway this client is signed in to. For a game elsewhere the client
  checks the separate origin and id in Central's report. Both sides spell the
  gateway's address as `gateway_list::moved` does before taking its origin,
  so once the live gateway's former address is listed there friends at
  its old and new address meet; an address that list does not know counts
  as another gateway (the safe side).
- **Join table and Watch game** appear in the friend's menu, on their
  player card and in the chat menu. The row can ask `friend_table::Visit::offered`
  for the same action, words and icon. In chat, type `/watch <name>`.
  Both actions need an online lobby outside a duel. An open menu tracks
  changes and the press checks the same friend, game and action again.
  A waiting table needs a free human chair (house chairs count as occupied)
  and the player must have no seat. A running game offers Watch. A local
  listing can rule out a locked, finished, full or already held table, a
  reserved rematch chair or a game closed to spectators. A filtered page
  may omit a shared table entirely, so the gateway still decides access.
  Joining uses `ChatJoins`. Watching asks for a [friend ticket](../protocol/watching.md#watching-a-friend).
  The ranked seat asks its own gateway for an offer even without a lobby
  row. The friend's row shows **Ranked** and the format. A ranked visit
  needs a named ticket on every connection. An older version or a duel
  hosted by two servers gets an explanation.
- **Watch at another gateway** asks once before switching. The address must
  come from the account's own list or Central's directory. A friend's report
  alone never starts a connection. With a chair held, or a client bound to
  one gateway, there is no switch. After admission the client checks the
  account, origin and game again. If the game ended, it says so.
- **At the game** an eye marks a matching public tag and the spectator line
  names the friend. At a ranked duel the line also says **Ranked**. There is
  no table chat or next-game action for a ranked visitor.
  Only that friend gets a quiet arrival notice. Leaving restores the previous
  lobby page and open chat or drawer and returns to the previous gateway if
  it is still saved. The result stays on screen. “Watch next game” appears
  when the friend plays again and the gateway confirms the new game belongs
  to this table. It needs a fresh ticket.
- **An invite** to a table and one to a booster draft are one
  `social::HeldInvite`, told apart by `Invited`; the notice, the drawer's row
  and the answer are the same. An accepted draft invite goes through
  `ChatJoins` to the draft's page (`drafting::join_invited`). With a Central
  session it is a friend's private message
  (`docs/accounts/central-chat-sync.md`, "Inviting a friend to a table"), and
  `social::Door` says what opens the table: nothing, a gateway's invite, the
  password that came with it, or the question for one.
- **Do not disturb is no status** (a mute switch). It is
  the menu's fourth row and `/dnd`, kept on this device (`Social::quiet`):
  the chat's pop-ups and sounds rest, friends see nothing of it. `/busy` is
  gone, and the client no longer tells a gateway `dnd`.
- **Without a Central session** the three choices go to the gateway alone, as
  its `online`, `away` and `invisible`.

### Inviting friends

A single-use link a player hands
to someone, who becomes their friend by opening it, also while Central's
registration is closed (its wire is `central_api::social`'s `FriendInvites`,
`CreateFriendInvite`, `RevokeFriendInvite`, `RedeemFriendInvite` and the
public `FriendInviteInfo`). The account's calls are `baylee-account`'s
(`account/invites.rs`); the sheet's words and decisions are
`client-core::social::invites`; the sheet is `lobby::invites`.

- **The door.** The contacts drawer carries "Invite a friend…" beside
  the search, in the lobby and only while Baylee Central
  is signed in: the invites are Central's, and their sheet is the lobby's.
  Where invites reach, the empty contacts list (`drawer::nothing_listed`)
  names the link beside a `Name#tag` and a name in the chat
  (`ContactsEmptyHintInvite`). The search row carries the button, and the empty
  state does not repeat it.
- **The sheet** (`SheetWidth::Small`, a fixed height whose body scrolls, so
  nothing in it moves as rows arrive). The head names it and says what an
  invite is. The form: how long the link holds (1, 3, 7 or 14 days, 7 to
  begin with), a name only the player sees, a greeting for the invite's
  page and, where Central says it can mail (`mail_available`), an address
  Central mails the invite to; where it cannot, a quiet line stands in the
  address's place, the same height. Create stays held while every invite
  the account may have open is open (`active_limit`, "All 10 invites are
  open…"), and a refusal is said in the line under it, which is always
  there. The fields are the kit's (`ShellField`), capped at Central's own
  bounds, and the first takes the keys when the sheet opens; Enter in a
  field makes the link.
- **The link, once.** Central keeps only a digest of the code, so the link
  is shown once: over the form it came from (the form is hidden, not
  removed, so the list under it never shifts), with its QR code
  (`shellkit::qr`), the address in full, Copy link, Make another, until
  when it holds and that it is shown only this once; with an address, that
  the mail went out (or did not). It pops in on the kit's curve; "Copied"
  fades in under Copy and out again in its own line. The link is the
  website's invite page in the player's language
  (`invites::share_url`: `{website}/{lang}/invite/{code}`), which anyone can
  open with or without an account or the client. It lives only while the
  sheet shows it and is wiped when it goes (`Zeroizing`).
- **The list** under the form: the account's invites, newest first (Central
  lists at most 100), filtered Open, Accepted or All, with how many are
  open of how many may be. An open one shows its name (or the day it was
  made), how long it still holds and Withdraw; an accepted one wears the
  disc of who took it up and says who and when; a withdrawn or expired one
  is quiet. Withdraw asks first ("Withdraw this invite?", Cancel and
  Withdraw; `Esc` and a press beside it are Cancel) and holds Withdraw while
  Central withdraws it. A skeleton stands until the first list came, a line
  with Retry if it could not be read, and an empty state otherwise; a list
  read before stands while it is read again.
- **Requests.** One at a time on the account worker (`central::Handle`),
  never through the chat's bridge: the list when the sheet opens and after
  every change. A worker that stopped is an answer (unreachable). Signing
  out or another account closes the sheet and forgets the list.
- **Keys.** The sheet's focus order is `invites` (close, validity, the
  three fields, Create, Copy, Make another, the filter, each Withdraw), the
  question's `invites-withdraw`; while the sheet stands it holds the keys
  (`KitHolds`). `Esc` closes the question, then clears a field with text,
  then closes the sheet. Entering a game closes it.
