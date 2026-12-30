# Central native login integration

The native client signs in at `https://central.baylee.app` for a gateway that
takes Central sign-ins: `central: true` in its `GET /auth/config`, which a
gateway with `BAYLEE_CENTRAL_CONFIG_FILE` and a mode that takes Central's
accounts answers (§"Who a gateway lets in"). Choosing one turns the
account form into Central's; the sign-in restores the account's gateways and
admits the player to the one chosen. Since the cutover (§"Cutover") nobody
registers or signs in with a password at any gateway.

A native launch starts at Central's sign-in (`LobbyState::new`), and signing
out comes back to it; the account's gateways load once signed in. A player
with no account registers at baylee.app, plays offline or presses *Continue
without an account* (`central::without_account`), the door under that form:
it turns Central off and opens the device's own gateways, so nobody stands
before a closed door, least of all while Central is down. Nothing typed for
Central stays behind it, and it stands still while a sign-in is out. Only then
are the device's addresses asked about themselves: Central's form keeps them
to itself. A gateway chosen from that list lets in whom its mode lets in (§"Who
a gateway lets in"), a guest through the gateway's own guest face and terms
sheet, never by anything the door accepted. The door is the player's own press:
`‹` and Esc do nothing on this form.

A gateway that does not take Central's accounts (no `central`) has no sign-in and
no sign-up to offer, so its face shows neither (`Lobby::guests_only`): the guest
door where it takes guests, offline and the way back are the face. That rests on
nothing else a gateway says, because a form there would be a hostile gateway asking
for a password, and the client refuses every route that would carry one: a password
goes to Central or nowhere.

The same list is where a session that ends without signing out lands: Later on
Central's terms, a failed move, or Central ending the session. Wherever it
stands with Central off, *Sign in with an account*
(`central::back_to_sign_in`) goes back to the form a launch opens. `‹` on
Central's form goes back to the device's list only on a form opened for a chosen
gateway or a link, which has no door because it needs no second way off.

The official gateway is bound to Central through its bridge since
beta.8a (22.10.2026): new accounts register at baylee.app, and an account from
before moves to Central at its first sign-in in the client (§"Legacy
migration"). `baylee-account` wraps the pinned Central SDK using a
transport that always verifies TLS, rejects redirects, bounds responses and
discards remote diagnostics. Passwords and central sessions are never forwarded
to arbitrary saved gateways. OPAQUE and authenticated client encryption are in
the reusable Central libraries, not a client-defined password hash scheme.

## Central's protocol

Every native request to Central names the protocol it speaks in the
`Baylee-Central-Protocol` header (`central_api::PROTOCOL_HEADER`), and the
client, the gateway, the Tower service and the ranked runner all send
`central_api::PROTOCOL_VERSION`, so the pin decides it. Since the AI players' pin
Baylee speaks Central protocol **3**: it reads AI players' badges (the
`ai` and `opponent_ai` fields), a search says which AI opponents it accepts
(`SeatRequest::Join.ai`, `AiOpponents::None` until the search card asks),
and a board says whom it lists (`Request::Board.players`). Central serves 2
and 3 (`central_api::PROTOCOL_VERSIONS`) and leaves out of a caller of 2's
replies what 3 added, so a client of 2 is never seated against an AI
(baylee-central `docs/ai-players.md` §6). This is not the game protocol:
Central's relay names that one itself (`GAME_PROTOCOL` in central-http's
`ranked_socket/upstream.rs`, 70, the same as `baylee_protocol::PROTOCOL_VERSION`),
and a step of either needs the other repository in the same move.

`deny.toml` and the audit job exclude this advisory only under that reviewed
scope. The required `shipped-features` job and local feature gate run
`crypto-bigint-scope`: Cargo metadata resolves all features, including inactive
optional consumers, without compiling them. It must name the exact registry versions
above and the exact Central source revision. Reverse dependencies must remain
`crypto-bigint ← elliptic-curve ← opaque-ke/voprf ← central-crypto`, with no
additional consumers. Changed sources, versions or consumers fail the gate
and require re-review or removal of the exception. The guard checks the
resolved dependency graph without building the client or changing crypto.

Sources reviewed: Central's pinned `crates/central-crypto/src/opaque.rs`;
`opaque-ke`'s `key_exchange/group/ristretto255.rs`; `voprf`'s
`group/ristretto.rs`; and `elliptic-curve`'s hash-to-field message-expansion
and domain implementations. The lasting upgrade path is a compatible
upstream SDK migration to a fixed bigint dependency, with protocol and
stored-credential compatibility checked before changing the suite.

