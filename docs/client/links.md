# Opening Baylee from a website

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How the application handles links, pairing and invitations. **Normative.** **For** players and platform developers.

**In short.** A link can bring the window forward. Check whom it concerns before accepting it. It must leave an active game and the saved list of gateways alone.

## Links from the website

A gateway link can open the client whether you are signed in or not.
Ask before taking an action on the player’s behalf. See also
[signing in from the website](#signing-in-from-the-website).

**The links.** `baylee://open` starts the client or brings it forward.
`baylee://signin` does that, and opens Baylee Central's sign-in where
nobody is signed in. `baylee://gateway/add?origin=<origin>` proposes a
gateway: the origin percent-encoded, `https` and a DNS name with an
optional port, nothing else (a `dev-control` build also takes a numeric
loopback `http` origin, for tests). `baylee://pair?h=<handle>&s=<S>` signs
in from baylee.app (below). `baylee://invite/<code>` takes up a friend
invite (§"Taking up an invite from a link"). `client-core::deeplink::read`
reads a link strictly: anything that is not exactly one of these, a link
over 2 KiB, a second or unknown parameter, is dropped without a word to
the player. A link carries no text the client shows, and only the pairing
link and the invite link carry a secret; the website puts nothing else
into one. The log names a link's
kind, never its text.

**How a link arrives** (`src/links.rs`). Windows and Linux start the
launcher with the link as its argument (the setup's `HKCU\Software\Classes\baylee`,
the desktop entry's `MimeType=x-scheme-handler/baylee;` and `%u`). With no
client running, the launcher passes it to the client it starts. With one
running, the second launcher meets the lifetime lock and, instead of
refusing, knocks on the running client's **door** (`baylee_update::link`:
a Unix socket in a `0700` directory of the state root, a named pipe
refusing remote clients on Windows, one per installation, named after its
state directory; its frame is frozen because the launcher is permanent),
hands the link over and ends: no second window. On Windows it first lets
the client take the foreground. macOS sends the link to the running client
itself as an Apple Event, on a cold start too (`src/links/macos.rs`;
winit owns the app delegate, so the event is asked for from
`NSAppleEventManager`, before the event loop runs and again on
`willFinishLaunching`). A client started without a launcher (`cargo run`,
a terminal) with a link as its argument knocks on its own door first,
named by its program and settings folder, and ends if a client took it.
A [staging desktop client](start.md#a-staging-client) neither registers the scheme
nor opens a door. It ignores links in its arguments and listens for no Apple Events.

**What the client does** (`lobby/links.rs`). At most ten links a minute
are read; the latest waits (`links::Arrived`) and the window comes
forward, never in a passive dev-control run. The lobby follows it only
at rest: not in a game or replay (the lobby's systems do not run there),
not over another question (the report form's and the administration's
included), the terms or About, not while a request or an address check is
under way. `open` does nothing more. `signin` opens
Central's sign-in when nobody is signed in anywhere, with `‹` back to the
device's gateways, and no gateway is entered after it: the account's list
is shown. A gateway link:

- signed in at Central: asks at once, and the gateway joins the account's
  list (`sync_gateways`, `Account::save`; refused when it holds 128);
- signed out: opens Central's sign-in, unless it stands already (the form a
  launch opens), and keeps the link; after the sign-in (and Central's terms)
  it asks for the account's list;
- past that form without an account, back from it with `‹`, playing offline,
  or signed in at a gateway with its own accounts: asks for this device's
  list. Offline play leaves Central's form open behind it; the gateway joins
  the device's list all the same (`gateway_answered`);
- already in that list: says so and asks nothing.

**The link on the sign-in form** (`lobby/front/waiting.rs`). While a gateway's
link, an invite's or a challenge's waits, Central's form names it in one line
under the sign-in: "Sign in, and Baylee asks whether to add
https://gateway.example.org to your account." The cross beside it ("Not now")
drops the link. The line is no status: a refused sign-in leaves it standing.
Each link is asked about once; a newer link replaces the one that waits. The
line never carries an invite's code, and neither does `/state`.

The question (`confirm::Destructive::AddGateway`) shows the address in
full as it would be saved, says that gateways are run by other people and
that the Central password never goes to one, and which list it joins.
"Not now" is what `Esc` and a tap beside the panel do; "Add gateway" needs
a press. Nothing contacts the address before the yes; then it is asked
about itself exactly as a typed address is (`ask_gateway`,
`http::probe_gateway`), and saved only when a gateway answers. Nothing is
selected or entered by itself.

**This device's list stays the device's.** `keep_gateways` writes
`state.device_gateways()` to the settings file: while Central is signed
in, the list on screen belongs to the account. Never save it over
the device list.

**On Android** a link is an intent, which starts the activity or comes to the
one that runs (`src/activity.rs`; [mobile.md](../mobile/session.md) §"Links and
files"). A verified `https` link would be the safer road there, because any app
may claim `baylee:`, and is not built.

**Not yet.** iOS (no release build), and Wayland raising the window (the
launcher carries the activation token; winit 0.30 cannot apply it to a window
that exists).

### Signing in from the website

A person signed in on baylee.app starts the client signed in, without
typing the password again ("Jetzt bauen und dem Client
beibringen"). The contract is
`docs/history/2026-12-30-proposals/deep-links.md` §"Protocol specification:
pairing, key check, vault key, rotation"; Central's half is baylee-central
`central:docs/accounts/pairing.md` §"Pairing"; the account's side is
`docs/central-login.md` §"Signing in from the website".

**The link.** `baylee://pair?h=<handle>&s=<S>[&origin=<origin>]`, written
exactly so: `h` first, then `s`, each 43 characters of URL-safe base64 without
padding, optionally followed by `&origin=<origin>` naming a target gateway
origin (validated as for `baylee://gateway/add`) to save into the account's
gateway list and enter once pairing completes
that decode to 32 bytes (no bit set past the last byte), read as written
and never percent-decoded. `S` is the page's one-time secret, a bearer for
the two minutes the pairing may be claimed in, so the link is the one that
carries a secret: `deeplink::PairLink` wipes both values when dropped and
prints `[REDACTED]`, the inbox's texts are wiped once read, and a pairing
link that waits for the lobby (a game, a question) is dropped after those
two minutes (`links::PAIR_WAIT`). The ten-a-minute pace is the other
links'. A link read is printable ASCII only (no space, tab or line break,
which a URL parser would strip), for every link. A pairing link this
client claimed already is dropped without a word (a second click on the
page, or the link again after the sign-in it gave), since a second claim
would read at Central as another program's: the last sixteen claimed
handles are kept in the lobby (`central::pairing::Claimed`), across
sign-in and sign-out. A link only read, or refused because someone was
signed in, is not used up. A pairing link that comes while a pairing runs
is dropped: one pairing at a time.

**Who it is for.** The lobby follows it at rest, only while nobody is
signed in (not at Central, not at a gateway, not offline): Central's
sign-in comes up as for `signin`, with `‹` back, and the pairing starts
over it. Signed in anywhere, the client says so and drops the link; the
pairing then runs out on the page.

**The pairing** (`lobby/central/pairing.rs`, on a worker of its own;
`baylee-account`'s `Account::claim_pairing`, `PairingClaim`,
`PairedSession` over Central's SDK):

1. The claim, sent once: the SDK makes the key pair and verifier, and a
   second claim would be another program's to Central.
2. While the page is asked (about once a second, at most five minutes), a
   panel shows the comparison code the page shows beside its Approve, and
   says to approve only that code. Central out of reach is asked again
   until the five minutes are over.
3. Approved, the pairing is redeemed once: a native session (which, as any
   sign-in, ends the account's other native session) and the master key
   opened from the seal under the link's secret.
4. The panel asks "Sign in as `Name#tag` (`username`)?", the username alone
   without both, with the names Central's redeem gave. Only the Sign in
   button says yes, and only once the question has stood 0.7 s (the page's
   approval brings it up when the page likes, under a pointer that may be
   on its way to Cancel); Cancel, `Esc` and a tap beside the panel say no,
   and no key says yes.
5. Yes restores the account as a password sign-in does (document, restore
   confirmed, Central's terms, a waiting move) and the lobby is signed in
   at Central, the form's name the account's username. The header's
   `Name#tag` comes from the redeem: Central's export, which a password
   sign-in reads it from, wants a password proof of the last 30 minutes.

Every ending is said on Central's sign-in form: cancelled, out of time,
claimed by another program first (with "do not approve it on baylee.app"),
ended at Central (cancelled on the page, used, expired), refused at the
redeem, Central out of reach, or an update required. The pairing lives in
Central's state (`central::State::pairing`): whatever ends the form ends
it, and its worker reads the dropped channel as a no and signs out a
session it redeemed. A client that quits while the question stands sends
nothing; that session runs out at Central, as a password session does. While the panel stands it takes every press and key
but its own (`clicks::run`, `keyboard`, `over::modal_by`), and other
links wait. dev-control's `/state` names its stage (`pairing-waiting`,
`pairing-question`, …), never the code or the name. A unit test's Central
is a loopback port nobody answers on (`central::endpoint`), so no test
reaches the live one.

### Taking up an invite from a link

Someone signed in at Baylee Central opens a friend's invite (`contacts.md`
§"Inviting friends") and takes it up in the client. The
invite's page on baylee.app offers "Open in Baylee" beside its own actions,
signed in or out (baylee-central `islands/invite.rs`).

**The link.** `baylee://invite/<code>`: the code exactly as Central writes
it, 22 characters of canonical URL-safe base64
(`central_api::social::valid_friend_invite_code`), read as written and
never percent-decoded; no query, no other path. Whoever holds the code can
take the invite up, so it is the second link that carries a secret:
`deeplink::InviteLink` wipes it when dropped and prints `[REDACTED]`, it goes
to Central and nowhere else, and neither the log nor `/state` names it.

**What the client does** (`lobby/invites/link.rs`), never on arrival:

- Signed in at Central, at rest: it reads the invite's public preview from
  its own Central (`Account::friend_invite_preview`, the answer the
  invite's page reads; a link names no address, so nothing else is asked).
  An open invite of someone else who is not a friend yet brings the
  question (`confirm::Destructive::FriendInvite`): "Mara#002a wants to be
  friends with you", their disc, until when the invite holds, what being
  friends means, and their greeting in quotes as plain text; "Not now" and
  Accept. `Esc` and a tap beside the panel say no, no key says yes, and
  Accept is held while Central takes it up. The question waits, as a link
  does, while anything else is open.
- Used, withdrawn, expired (by Central's word or past its end), the
  player's own, or a friend's already: one sentence, nothing asked and
  nothing spent. A code Central does not know: "This invite link does not
  work."
- Accepted: Central makes the two friends (`RedeemFriendInvite`, never
  linking an address), and "You and Mara#002a are friends now." The
  contacts follow from Central's push as any new friend does.
- Signed out: Central's sign-in comes first and names what waits, as for a
  gateway's or a challenge's link, and the question comes after it. Past that
  form, for a guest, with a gateway's own account or offline: "Sign in with
  your Baylee account to accept a friend invite", said once and not again to
  a player who read it on the form. The link waits on, and the question comes
  after the next sign-in at Central, within ten minutes
  (`links::ACCOUNT_WAIT`) and unless somebody signs out in between: an
  invite's code is worth something, and whoever signs in later is not asked
  about a link they did not open. A challenge's link goes the same way.
