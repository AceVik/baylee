# Conversations and presence

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** social socket and HTTP routes.
**For** clients and gateway developers.

**In short.** A device opens its own socket. The gateway checks who
belongs to the conversation at send time. Lobby chat is public.

## Friends and chat

For Central accounts, the native adapter routes personal contacts, direct messages,
key lookup and personal groups to Central's authenticated `operation: social` API.
The pinned `central-api::{social, chat, groups}` enums specify that transport. The
browser uses the same API with its separate cookie-session gate. Durable inbox
reads have a Central-only cursor and no destructive ACK. Personal key pins and
confirmations are separate from game/gateway pins. See
[Central chat synchronization](../accounts/central-chat-sync.md) for identity
derivation, retained history, migration and quota boundaries. The gateway
protocol below continues to serve legacy accounts, public/game chat, presence
and table invitations.

Friends, presence for friends, whispers, groups and table chat, every
message body end-to-end encrypted, and one public lobby chat that is not
(below). The types are
`baylee_protocol::social` (`crates/baylee-protocol/src/social.rs`), the
gateway's side `crates/baylee-gateway/src/social/`, the crypto
`crates/baylee-seal`.

- **Nothing here touches the engine** or the protobuf `Envelope`, so
  `PROTOCOL_VERSION` does not move. The social socket still states it and is
  refused like a seat socket on a mismatch, and it states its own
  `social::SOCIAL_VERSION` (1) too.
- **The public identifier is the tag** (`af03`). Account ids never leave the
  gateway.
- **The gateway never sees plaintext** of a whisper, group or table
  message. It carries sealed bodies as opaque base64url, checks only shapes,
  sizes, membership and that a send wraps the message key for exactly the
  current devices of every recipient, and never logs a frame, ticket,
  ciphertext, key, tag or handle.
- **The lobby chat is public and not encrypted** (`Up::Global` →
  `Down::Global`, `Conv::Global`, `global` in a report). Its body is plain
  text (at most `MAX_BODY_BYTES`, under the same send allowance as a
  message); the gateway passes it to every other open social socket, keeps
  the last 50 in memory (never on disk, gone with a restart) and sends them
  after `snapshot` to a socket that opens. The default terms and the privacy
  template say so (`docs/gateway-legal/`); the client says it where the lobby
  chat is empty.
- `GET /info` says `"social": {"version": 1, "keep_days": 14}`, or `null`
  when the gateway has `BAYLEE_SOCIAL=off`. An older gateway sends no key,
  which means no chat.

### The socket: `GET /social/ws`

Buy a ticket with `POST /ws-ticket {"socket":"social"}` (the session in
`Authorization`), then open
`/social/ws?ticket=…&protocol=<PROTOCOL_VERSION>&social=<SOCIAL_VERSION>`,
built only by `baylee_protocol::social::social_socket_path`. JSON text
frames, tagged by `"t"`: `Up` from the client (`hello`, `send`, `ack`,
`presence`), `Down` from the gateway (`welcome`, `snapshot`, `msg`, `sent`,
`refused`, `presence`, `friend`, `group`, `members`, `keys_changed`,
`invite`, `draft_invite`, `invite_gone`, `notice`).

The client's **first frame is `hello`** `{device, presence}`, naming one of
its account's registered devices; nothing else is accepted before it, and a
device that is not this account's is answered `refused {why:"device"}` and
the socket closes (the client registers again). The gateway answers
`welcome`, then a whole `snapshot` (friends with their presence, requests
both ways, blocks, groups, group invites, the table and team conversations
the account is in, open invites to tables and to drafts, settings), then up to 256 pending
deliveries.

- **One socket per device.** A second `hello` for a device closes the older
  socket with code 4001; a device removed (or a guest's replaced) closes with
  4003 (4002). An administrator who switches friends and chat off closes them all
  with 4004.
- **Bounds.** A client frame over `MAX_SOCIAL_FRAME` (48 KiB) closes the
  socket with 1008 (over 64 KiB the transport drops it); 40 frames at once,
  then 10 a second, and past that 1008; a binary frame 1003. Pings as on
  the lobby feed (20 s, 50 s of silence ends it). A deleted account's
  sockets close.
- **Presence**: the social socket counts the account online
  (`GET /lobby/stats`, the room grace) as a lobby socket does.

Device statements bind both public keys to the current account tag. After
a tag change, registering the same device with a new verified statement
updates only its signature. The device keeps its original registration
time and pending deliveries. The gateway broadcasts `keys_changed` so peers
can fetch the current statement. A concurrent tag change invalidates the
registration before it can store a signature for the old tag. The account's other
devices from before the change count no more: `GET /social/keys` leaves them out,
completeness asks nobody to write to them, and the next registration removes them.

### Conversations and who is in them

| kind | id | members, computed at send time |
| --- | --- | --- |
| whisper | `dm:<tagA>:<tagB>`, tags in numeric order (by length, then text) | the two accounts, if friends, or if both have a chair at one table now and the recipient's `whispers_from` is `friends_and_tables` |
| group | `grp:<uuid>` | `group_member` rows |
| table | `tbl:<game_id>` | the accounts in a chair of that lobby game (waiting, playing or over until the lobby sweeps it) |
| team | `team:<game_id>:<n>` | the accounts in a chair with `team == n` |

A table's members are read from the lobby's chairs, so **an AI chair, a
seat bridge's delegate chair and a spectator are never members**, and the
engine never sees a social frame: no view, agent view or game record can
contain chat. A rematch is a new `tbl:`. `members` frames are pushed to the
accounts in a table or team conversation whenever it changes (and to one
who left it). Every refusal of membership is `not_member`, whether the
reason was not being friends, a whisper setting or the conversation not
existing.

### Sending: `send` → `sent` or `refused`

`{"t":"send","req":7,"conv":"dm:0012:af03","sealed":{hdr,n,ct,epk,sig,wraps:[{d,k}]}}`,
every value base64url without padding. The gateway checks, in this order:

1. shapes: `hdr` ≤ 512 bytes and JSON, `n` 24, `epk` 32, `sig` 64, `ct` at
   most 4096 + 16, each wrap a device id and 48 bytes, no device twice
   (`bad_sealed`, `too_large`);
2. the header: `v` 1, `from` the socket's tag, `dev` the socket's device,
   `conv` the frame's, `id` a `UUIDv7`, `kind` `text` (`bad_sealed`), `ts`
   within ten minutes of the gateway's clock (`stale`);
3. membership (`not_member`);
4. the send allowance: 8 at once then 1 a second, a guest 4 then 1 every
   3 s (`rate`; retry after a second);
5. **completeness**: the wraps name exactly the current devices of every
   member except the sending one (those whose statement holds for the account's
   tag, as `GET /social/keys` lists them), blocked recipients included (`devices`,
   with `missing` and `extra` device ids; refetch the keys and seal again).
   An additional wrap for the sending device is allowed; new clients include
   it so a crash before `sent` can recover the message from their own inbox;
6. the per-device cap of 5000 undelivered slots, of which one sender may hold
   half of another account's device (`recipient_full`, both), a
   duplicate `id` (`duplicate`), then storage: the message once
   (`chat_message`, without its wraps) and one slot per recipient device
   (`chat_delivery`, that device's wrap), in one transaction.

A recipient who **blocks the sender** is wrapped for like anyone else and
given no slot, so the sender sees `sent` and learns nothing. The sending
device gets a slot only when its self-wrap is present; older clients without
one remain compatible. The account's other devices receive their own slots.
Self-delivery uses the ordinary durable-history, deduplication and acknowledgement
rules, so a successfully sent line is not shown twice.

A member whose directory lists **no device** has no chat at this gateway. At a
table or a team the client leaves that member out: the message goes to the others,
and the conversation says once per member that this one won't see it. Completeness
asks nothing for a member without devices, so the gateway accepts it. A direct
message to such an account would reach no one but the sender, and a group waits for
all its members: both wait, the line says that this one has no chat yet, and the keys are
asked for again every minute until there is one.

Clients take a peer's devices from this directory: a new or changed device of a contact
the player never verified by hand is written to and read at once, and the conversation
says so in one line. A contact verified by hand is written to again only after the
player agreed to exactly the displayed set; the question stands under the waiting line.
Reading goes on, marked (`docs/accounts/central-chat-sync.md` §"The rule of trust"). A device whose
statement does not hold for the account's tag is left out by the gateway and by the
client. A device that goes leaves fewer recipients and pauses nothing. Ambiguous or
duplicated directories never replace known keys.
Central-backed clients additionally restrict their own-account recipients to public
keys restored from their authenticated Central archive, including the active device.
A gateway cannot add an own-account recipient through first-use trust or a UI click.
At a game gateway such a client asks every other own device listed there to go
(`DELETE /social/devices/{id}`): its one gateway identity is the account-derived
one, so any other is left from before Baylee Central. A send the whitelist still
stops then fails visibly instead of waiting.
TOFU does not authenticate a peer's first directory against a malicious gateway;
an independent safety-number comparison remains necessary for that guarantee.

Which directory a conversation relies on depends on where it is carried. At a table or
in a team, the keys of the people there come from the directory of the gateway that hosts
the table. Private chats and groups between Central accounts take theirs from Baylee
Central and never from a gateway. The client keeps the two apart; only what the player
verified by hand among their contacts also holds at the table.

### Delivering: `msg`, `ack`

`{"t":"msg","seq":41,"at":…,"conv":…,"from":{tag,handle,device},"sealed":{hdr,n,ct,epk,sig,k}}`
carries only that device's wrap `k`. `from` is the gateway's word for who
sent it; the client checks the header's `from` and `dev` against it.
`{"t":"ack","upto":41}` deletes the slots up to 41 **that this socket sent**;
a slot never sent is never deleted by an ack, so `seq`s may arrive out of
order (a later-committed message can carry a lower `seq`) and a client
de-duplicates by the message `id`, never by `seq`. Up to 256 deliveries are
in flight per socket; more follow as acks come. A slot not acked is sent
again on the next connection (at least once). The client shows none dated more
than 30 days before or 10 minutes ahead of the service's clock (one ahead stands
as a message that cannot be shown yet), and takes at most a day of difference
between its own clock and the gateway's from the `Date` of an answer. Undelivered slots expire
after `BAYLEE_SOCIAL_KEEP_DAYS` (14 unless set, 1 to 30), **1 day for a
guest's device**; a message goes with its last slot (the sweep runs at start
and every ten minutes, logging counts).

### Presence

Memory only, shown **to accepted friends only**, never logged:
`{"t":"presence","tag":…,"presence":{"status":"online|away|dnd|offline","place":{…}}}`.
`invisible` reads `offline`. The place is the waiting room, running table or
watched table from lobby memory, else `building`/`house` as the client says
(`{"t":"presence","status":…,"activity":…}`), else `lobby`. A place names its
`game` only when the friend has `share_table` on and the room has no
password. A playing seat also needs `friend_watch` and an open spectator
door or a confirmed ranked offer. For a ranked duel the seated client
reports the confirmed game and format through Central's friend presence.
The gateway keeps the offer with the online account. A ranked visitor
has no table membership or watching presence. Without an offer or an open
table the playing place has no name, seats, time or game id.
See [Watching a friend](watching.md#watching-a-friend) for the social frames.
Pushed on a change, at most once a second per account (the running
time of a game is not a change); an account's last socket closing pushes
`offline` at once.

### HTTP routes

Each request carries `Authorization: Bearer <session>`.

Types in `baylee_protocol::social` (`DeviceRegistration`, `KeysAnswer`,
`PlayerLookup`, …). With `BAYLEE_SOCIAL=off` every route is
`403 {"error":"this gateway has no chat"}`. A guest has no friends list,
groups or table invites (`403 guests have no friends list`); it may register
its one device, fetch keys, block, set its settings and report.

| Call and body | Answer and refusals |
| --- | --- |
| `POST /social/devices` · `{ik, dk, dsig, label}` | `201 {id}` (the same device again: `201`) · `400` a bad key, label or statement (`baylee_seal::verify_device` for the account's tag); `409` five devices already, or a key another device has (a guest's new device replaces its old one); `429` past 5 a day |
| `GET /social/devices` | `{devices:[{id,label,added_at,seen_at}]}` |
| `DELETE /social/devices/{id}` | `204`; its socket closes · `404` |
| `GET /social/keys?tag=a&tag=b` (or `tag=a,b`; up to 60) | `{keys:[{tag,handle,devices:[{id,ik,dk,dsig,label,added_at}]}]}` · only tags the caller may write to (itself, friends, group co-members, players at its tables); any other is left out, and so is a device whose statement does not hold for the tag. `429` past 20 at once then 1 a second |
| `GET /social/players/{handle}` | `{tag,handle,friend,incoming,outgoing,blocked,guest}`, `guest` only when true, never an id · `400` without `#`, `404` |
| `POST /social/friends/requests` · `{handle}` | `201 {state:"pending"\|"friends"}` · `403` a guest either side, or requests off; `404`; `409` already friends, or 300 friends / 50 open requests; `429` past 20 an hour. A request to someone who blocks you looks sent and never arrives |
| `POST /social/friends/requests/{tag}/accept` · `…/decline` | `204` · `404` |
| `DELETE /social/friends/requests/{tag}` | `204` (cancels your own) · `404` |
| `DELETE /social/friends/{tag}` | `204` · `404` |
| `POST /social/blocks` · `DELETE /social/blocks/{tag}` · `{tag}` | `204`; a block ends a friendship and requests both ways · `404` |
| `PUT /social/settings` · `{whispers_from, requests_open, share_table, friend_watch}` | `204` · omitting `friend_watch` keeps the saved value. A Central client sends both switches after the first snapshot on each connection. Until it does, the gateway shares no table for a newly connected Central account. |
| `POST /social/groups` · `{name}` | `201 {id}` · `400` a name that is not 1–48 characters or hides characters (`names::group_name`); `409` in 20 groups; `429` past 10 a day |
| `PATCH /social/groups/{id}` · `{name}` | `204` · `403` anyone but the owner |
| `POST /social/groups/{id}/invites` · `{tag}` | `204` · `403` unless a member inviting a friend; `409` full (50 members and invites) or already a member; `429` past 30 an hour |
| `POST /social/groups/{id}/join` | `204` · `404` no invite; `409` in 20 groups |
| `DELETE /social/groups/{id}/invites/{tag}` | `204` (the invitee declines; its inviter or the owner withdraws) · `403`, `404` |
| `DELETE /social/groups/{id}/members/{tag}` | `204` (leaving, or the owner removing) · `403`, `404` |
| `POST /social/groups/{id}/owner` · `{tag}` | `204` · `403`, `404` |
| `DELETE /social/groups/{id}` | `204` · `403` anyone but the owner |
| `POST /social/invites` · `{tag, game}` | `201 {id}` · `403` unless friends and the caller sits in `game`: a waiting room with an open person's chair (`join`) or a running table that allows spectators (`watch`); `429` past 30 an hour |
| `POST /social/invites/draft` · `{tag, draft}` | `201 {id}` · `403` unless friends and the caller sits in `draft`, a waiting one with a free seat; `429` past the same 30 an hour; `405` from a gateway without invites to drafts (`doors` of `GET /lobby/draft` says so before) |
| `DELETE /social/invites/{id}` · `{"answer":"declined"}` or nothing | `204` · `404` |
| `POST /social/reports` · `{conv, sealed, mk, body, note}` | `201 {report_id}` · `400`; `429` past 10 an hour; `503` without reports configured |

Group changes reach every member as `group` frames (`joined`, `updated`,
`left`, `invited`, `invite_gone`, `deleted`) and, for joins, departures,
renames and new owners, as `notice` lines the client draws as server
notices. An `invited` frame names its `inviter` (a `Person`), so the
invitee's client lists the invite in its drawer at once,
an older gateway sends none, and that client lists it from its next
`snapshot`. An owner who leaves or is deleted hands the group to the member who
joined first; a group nobody is left in is deleted.

**Table invites** live ten minutes in the gateway's memory. They are for
players without a Central session: a client with one invites by a private
message (`docs/accounts/central-chat-sync.md`), and the gateway sees only
the join. `POST /lobby/games/{id}/join` takes an additive `invite: "<id>"`:
a live `join` invite for the caller and this room stands in for the room's
password and is spent by the join (`invite_gone {answer:"accepted"}` to
both). Any join, with or without one named, also spends every other live
`join` invite the caller holds to that room, each answered the same way.
`watch` invites and invites to other rooms are left as they are. An invite
also ends with what it stands on, as `invite_gone {answer:null}` to both
ends: a room's `join` invites once it starts or is given up, those of a
player who gives up their chair in it, on purpose or because their client
stayed away, and every invite between two players, both ways, when their
friendship ends or one blocks the other. A `watch` invite is only a pointer:
watching uses the spectator door as always.

An invite to a **draft** follows the rules of a `join` invite, with `Join` at
`POST /lobby/draft` in place of the room's route. It is a message of its own,
`draft_invite` (`DraftInvite`: `draft`, `table` and in `opens` what the packs
are of), and a list of its own in the snapshot, `draft_invites`, absent when
empty. It is never an `invite` or in `invites`: a client up to 0.4.4 passes
over a message it does not know, but would lose the whole snapshot over an
unknown `kind`, and would join a game that is none. That client's player is
not told of the invite. `invite_gone` ends both sorts.

### Reporting a message

The reporter sends the message as delivered, its message key `mk` and the
body it decrypted to (base64url). The gateway looks the header's `dev` up,
checks it is the account the header's `from` names, and runs
`baylee_seal::verify_report` (the signature, then that `mk` opens `ct` to
exactly `body`). It forwards to the feedback service as `kind: "chat"`, the
text being the reporter's note and the message's text, with
`client.chat = {verified, conversation, sender_tag (the sender's public
tag, only when `verified`), sent_at, message, note}`. A device removed since cannot be checked: the report goes
on with `verified: false`. Revealing `mk` reveals that one message.

### What the gateway logs

Counts at `info` (the sweep, a report taken), refusals at `debug` by kind
only. Never a frame, ticket, ciphertext, key, tag, handle or conversation id.
