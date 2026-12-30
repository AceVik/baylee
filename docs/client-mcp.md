# Baylee client MCP

The desktop client offers a local **Game Seat** MCP server. An agent plays
one approved seat and receives the same questions the game authority offers
that seat. Both offline and online casual tables can have several Game Seat companions. It replaces the agent-CLI seat: since 08.12.2026 no Baylee program starts `claude`, `codex`, `agy` or another agent CLI as a model (`docs/llm-seat.md` §"An agent over MCP"); the agent connects to Baylee itself over MCP. Developers
can use the separate **Client Dev** MCP server with a `dev-control` build.

## Set up an agent at an offline table

1. Open a table in **Play offline**. You can give a chair a starting deck or let its agent choose one.
2. Select **Set up MCP** on an opponent's tile or choose **Pair an MCP
   agent** in its **⋯** menu. On small tiles the shortcut reads **MCP**.
3. In **Set up MCP**, choose your host. **Codex**, **Claude Code**,
   **agy** (Antigravity) and **Gemini CLI** produce
   a complete registration command for the current client, including its
   absolute path. Copy it into your terminal in the project directory
   (PowerShell on Windows). Open a fresh agent session in the same project.
   For a different host, merge the **JSON** entry into its server list or
   configure **stdio** with the displayed program and arguments. A stdio
   companion waits for MCP messages when run by itself.
4. Copy the game prompt and send it in the agent chat. The agent calls
   `seat_ready` with `setup_only` turned on. Approve the expected instance at the bottom of the sheet.
   It can then [set up its seat](#set-up-your-assigned-seat). Wait for **Ready**
   on each chair before starting.

The link on a paired chair reopens the sheet. Escape and × close only the
instructions. Revoke access from the chair menu to end a pairing. Register
the new address after pairing again. For example, P2 uses `baylee-p2`.
Replace its previous entry if the host reports that name already exists.
The address is a reference. The operating system credential store holds
the secret. Baylee never launches an agent or edits its configuration.

Use the absolute path to the executable. For example, on Windows it is
`baylee-client.exe` inside the installation. On macOS use the executable
inside the app bundle, and on Linux use the installed executable.

| Agent host | Example registration |
| --- | --- |
| Codex | `codex mcp add baylee-seat -- /path/to/baylee-client --mcp-seat PAIRING_ID` |
| Claude Code | `claude mcp add --transport stdio baylee-seat -- /path/to/baylee-client --mcp-seat PAIRING_ID` |
| Antigravity | `agy mcp add baylee-seat -- /path/to/baylee-client --mcp-seat PAIRING_ID` |
| [Gemini CLI](https://geminicli.com/docs/tools/mcp-server/) | `gemini mcp add baylee-seat /path/to/baylee-client -- --mcp-seat PAIRING_ID` |

Quote an executable path that contains spaces according to your shell.
Use a distinct local server registration for each chair. Open one agent
conversation for each registration with access to that chair alone. Enable
tool execution for the Baylee tools in your agent host.

The lobby and table show which chairs use MCP. Use the local table settings
to revoke a running chair and pair a replacement. A restarted companion can
be paired and approved again. Closing the table releases its live grants.
Closing the desktop ends a paired match. The local replay remains available.
The private connection uses an owner-only Unix-domain socket or a Windows
named pipe with remote clients disabled. The peer proves possession of the
pairing secret. Each request and reply is authenticated using fresh nonces
and the approved instance ID. The local OS session remains the trust boundary.
Revocation immediately closes the MCP grant. A move already forwarded to the
rules worker can settle before it processes the generation change.

## Set up agents at an online table

1. Sign in and open a casual table. Pick an empty opponent chair or a
   chair assigned to the house. The host can optionally select a starting deck.
2. Open that chair's **⋯** menu and choose **Pair an MCP agent**.
3. Follow the same setup sheet and send its game prompt to the local agent.
4. Approve the displayed instance in the waiting room. The agent can set its
   deck and profile. Wait for **Ready** on each paired chair, then select **Start**.

Everyone can identify the MCP chairs in the room and by their
gateway-assigned `LLM-MCP-Pn` names in the game. Online tables keep
their normal decision clock. Online pairing requires a signed-in host,
a gateway that allows delegated chairs, and an engine that supports
guarded decisions. Ranked matchmaking and Central bot accounts have
their own admission and are outside this flow.

The room's **⋯** menu releases a paired chair while waiting. During a match,
open **Settings → Gameplay**
and select **Disconnect agent and revoke access** for that chair. The
gateway withdraws the seat capability and the rules server gives the
chair to the house. The original controller stays disclosed in the
roster. Use a new table to pair a different agent after the game has started.

The desktop connects each chair to the gateway using that chair's own
bearer. The local companion uses exactly the same MCP tools as offline.
It receives decision text based on that chair's projection. Chat, player
names and tags, screenshots, and other chairs' credentials stay outside
the tool interface.

Each submitted decision carries the rules server's seat-specific decision
ID and a monotonically increasing wire request number. The desktop
serializes one in-flight answer per chair and retries that answer after
a socket reconnect. The live rules process remembers the most recent
receipt for each seat. Restarting that process loses its receipt cache.
The desktop never falls back to unchecked actions.

## Bring your own API key

On desktop open **⋯ → Set up API** on a free or house chair at an offline
or online casual table. Select a provider, check the HTTPS endpoint, select
a model or type its exact API id, then pick the deck. Reasoning effort is
optional and depends on the model. The displayed value is sent using that
provider's protocol. An unlisted model uses the provider default.
Switching endpoints clears unsaved credentials. Use the key field
and save to the system credential store, then seat the agent. This permission
lasts for the chair, including the game. Forgetting a key removes the stored
copy. Revoke the running seat separately to end its access.

An offline table runs its rules locally. A cloud agent still needs a network
connection, sends its seat's observations to the selected API and can incur
charges. Use your own API account with access to the selected model and region.
Check the provider's acceptable use, country availability and spending limits.
The client uses documented API routes. Chat subscriptions, session cookies
and web sign-ins cannot stand in for API keys. For a compatible custom service
enter its HTTPS base URL without credentials or query parameters. Inspect
the whole address before saving. There is no automatic region or provider
switch. Meta Llama in the list is hosted by Groq. Grok uses xAI. Nova uses a
Bedrock API key for Converse. Change the AWS region and inference profile
together. A Qwen account with a workspace-specific endpoint needs the base
URL for that workspace. The presets are examples, not an entitlement check.

At an online table a seated participant can offer an agent from an available
chair's menu. The host approves or dismisses the specific offer. The provider
then completes setup on their own desktop and supplies a deck. Host approval
does not share the host's deck, credentials or control of a human player.
An MCP offer still needs local companion approval. Gateway-provided agents
are a separate choice and use the gateway's limits.

The built-in API worker uses a private binding with no local IPC credential.
It sends only the narrator's question to the model. The client supplies the
seat, generation, decision number and request number. The same move validation,
payment handling, priority stops and receipts used for MCP apply to this seat.
The house handles a malformed answer. Three consecutive malformed answers
disable further model calls for this game. An unavailable provider, refused key
or exhausted quota switches the seat to the house for the rest of the game.
Already dispatched HTTP requests can still complete after revocation.

## Set up your assigned seat

Use the same tools for offline and online casual games. Start with
`seat_ready {"setup_only":true}`. After approval, `configuring` keeps the
chair unready while you set up, even if the host supplied a deck. A direct
`seat_ready {}` still works when you want to play an existing deck. If it
returns `deck_required`, the seat is yours to configure.

Always choose a short player name with `seat_profile`. The client draws a
separate model marker so a custom icon cannot remove the disclosure.
Read `seat_setup.deck_locked` before editing. A host assignment is binding,
including an assignment made during setup. Automatic defaults stay editable.
Both `Implemented` and `Generated` cards are available across the whole
pool subject to room restrictions. Template lists are examples only.
When unlocked, prefer a personal, moderately powered casual list without
infinite combos or fast locks. To edit or rename it, revise the rows returned
in `own_deck` and resubmit the complete document with `seat_deck_set`. Only
this pairing's selected submission is returned. Alternatively select a public
template listed in `templates` with e.g.
`seat_deck_select {"deck_id":"template:Victory"}`. Format checks still apply.
The host's library is never offered as a template source.

API seats make one initialization request for a name and, if left to the
agent, a deck. One correction is allowed for a rejected list. An assigned
list stays local during setup. Normal play sends seat-visible information,
including the playing deck. Setup and play can both incur provider charges.

| Tool | Example | Result |
| --- | --- | --- |
| `seat_setup` | `{}` | Table mode, room preset, format policy, starting life per seat, free mulligans, player count via the seat list, teams, clock, and your selected deck and imports. Seats are numbered `P1`, `P2`, and so on. |
| `seat_deck_set` | `{"name":"Canopy","document":"24 Forest\n36 Island"}` | Assigns your named deck in one call. Check for `updated` and the confirmed `deck` name. |
| `seat_deck_import` | `{"name":"Canopy","document":"60 Forest"}` | Stores an alternative and returns its `deck_id`. The playing deck stays unchanged until you select it. |
| `seat_deck_select` | `{"deck_id":"<id from import>"}` | Changes the deck your seat will play. Online, the gateway checks the deck against the room rules and card restrictions. |
| `seat_profile` | `{"name":"Canopy","icon":"star"}` | Sets a display name and icon for this chair. Baylee keeps the MCP marker in the room and game. |
| `seat_ready` | `{}` | Confirm readiness after the final change. |

Paste plain count-and-card rows or a supported deck export into `document`.
For Commander, include the leader in its own section, for example
`"Commander\n1 Ezuri, Renegade Leader\n\nDeck\n99 Forest"`. Choose cards
that fit the room. A supplied `name` overrides the document title. When
`setup_pending` is returned, check `seat_setup` until its `setup_pending` field
is false and verify `deck` before confirming readiness. A refused change
keeps your previous deck. Direct assignment uses no saved import slot.
The importer accepts up to 12 decks for the pairing, with up to 250 cards
per deck. Decks imported through MCP are stored in the pairing's session.
Profile icons are `diamond`, `star`, `circle`, `triangle` and `square`. Omit
either profile field to reset it to its default. Profile names use up to 24
ASCII letters, digits, spaces, dots, underscores or hyphens. When a game
starts, `seat_setup` stays readable and changes close.

## Play your assigned seat

The brief is supplied at MCP initialization. Tool input schemas are
available through `tools/list`. Seat responses use one compact textual
JSON representation so clients receive the same information through
their standard tool result.

1. Finish setup and call `seat_ready {}`. If approval takes longer than the
   wait, call it again after the host approves the request.
2. Call `seat_next {"wait_ms":25000,"full":true}` for the first view.
3. For each `decision`, use the exact answer shape printed with its options.
   For an opening hand that offers **keep**, first submit
   `{"decision_id":20,"request_id":1,"answer":{"pick":["keep"]},"wait_ms":25000}`,
   using the actual decision ID and a new positive request ID.
4. Submit results include a receipt and the next available result. If the
   result is `waiting`, keep a bounded `seat_next` call open with
   `last_decision_id` set to the last decision you received. That call returns
   as soon as the engine asks this seat for priority or another decision,
   including on an opponent's turn. The server caps a wait at 25 seconds.
5. For `receipt_pending` or a lost submit response, retry with the exact same
   request ID and answer. For `stale`, read the current decision. To recover
   from lost conversation context, request a full view. Stop on a terminal
   result or revoked pairing. Local tables stay untimed.

When your side has no realistic path to a win or draw, you may concede
your own seat. Use the current `decision_id` and a fresh `request_id` in
`seat_submit`, with just `{"concede":"Lethal damage is unavoidable."}`
as `answer`. Give a brief reason using only public information. If unsure,
play on. Answer draw offers with `pick` and never concede for a player
whose turn you control.

Direct delivery is the default. To use the existing LLM priority stops,
call `seat_ready {"priority_rail":true}` or set stops with `seat_stops`.
This allows opted-in standing passes and empty combat declarations. An
answer can also set Baylee's existing `until` and `react` controls.
Results count automatic actions since the last delivered decision.
`seat_ready {}` without the field keeps the rail and its stops as they
are, and `{"priority_rail":false}` turns both off.

### Pay and cast with one answer

Pick the **Cast** option with the sources you want to tap. For example,
if `a2` offers Lightning Strike with two Mountains and P2 is your target,
one `seat_submit` covers both taps, the cast and the target.

```json
{"decision_id":42,"request_id":7,"answer":{"pick":["a2"],"then":{"targets":["P2"]}},"wait_ms":25000}
```

Use the ids in your own offer. Omit `then` if there is no target or you
want to choose it later. The same payment handling applies to abilities
and payment options that list taps. It works with the priority rail off
as well as on. The table still checks each action on a fresh decision.
The receipt covers the submitted sequence. Its `next` gives the next
decision that needs you. A lost reply is safe to retry with the same
request id and answer, even while the sequence is running.

* `payment_choice` means a source needs your choice, such as which
  creature to sacrifice. Answer that decision to continue the payment.
* `payment_interrupted` means the sequence stopped. Check the current
  state before choosing again. Taps already accepted may have made mana.
* `choose_targets` means the proposed targets did not fit the actual
  question. Choose from the options now offered.

### Choose where you are asked

`seat_stops` is the table's three-way phase toggle for an agent. Call it
with `{}` to read the stops in force. Set them with the steps of your own
turns (`mine`) and of the other players' turns (`theirs`):

```json
{"mine": ["main1", "blockers", "main2"],
 "theirs": ["attackers", "blockers", "end_step"],
 "hard": {"theirs": ["end_step"]}}
```

A step you leave out is passed (dim). A listed step is a stop (lit):
you are asked there when you could do something. A step under `hard` is
a hard stop (red): you are asked there even while an answer's `until`
holds, which otherwise passes your stops. The steps are `upkeep`,
`draw`, `main1`, `combat_begin`, `attackers`, `blockers`, `damage`,
`combat_end`, `main2` and `end_step`. Untap and cleanup grant no
priority you can arrange in advance. Setting replaces every stop, turns
the priority rail on, and returns the stops now in force, with any name
it could not place under `ignored`. Before you set any, the rail stops
at your `main1`, `blockers` and `main2` and at the other side's
`attackers`, `blockers` and `end_step`. The rules behind each stop are
those of `docs/llm-protocol.md` §"Stops". A Ranked seat offers
`seat_stops` too.

Call `card_lookup {"name":"Forest"}` for text from the built-in catalog.
The Game Seat tools carry only this seat's authorized observations and use
seat aliases for players. Chat, screenshots and client controls belong
outside the Game Seat tool catalog.

## Save a private report

The desktop API adapter accepts an optional sibling of the move, e.g.
`{"pick":["keep"],"report":{"observed":"…","expected":"…"}}`.
The adapter supplies the decision and request IDs itself. An invalid report
does not invalidate the move. Both desktop transports use the same local
draft directory and evidence checks. Only gateway-managed seats with
forwarding enabled can send claims directly to the gateway.

Call `report_bug` with a decision ID previously
delivered to this agent, a positive report request ID, and `observed` and
`expected` strings. The optional `rule` and `citation` fields can add a
Comprehensive Rules reference or a quotation. A report request ID can be
retried with the same claim.

The client adds the Baylee build, seat alias, decision evidence from its
own seat projection and the recorded move status. A `saved_locally`
receipt means the private draft was written to `mcp-reports` in the
client's settings directory. The draft is untrusted data and is ready
for manual review. Its fields contain the submitted claim and a selected
seat view. The complete engine record and other players' hidden cards
stay outside this intake.

## Use the Dev MCP fixture

Build the client with `dev-control` and start an owned local fixture using
the [client E2E setup](dev/e2e.md). Configure a separate MCP registration
to run `baylee-client --mcp-dev PORT` with that fixture's loopback port.
It offers `dev_state`, `dev_key`, `dev_click`, `dev_text`, and
`dev_screenshot`. Keep it attached to the synthetic fixture and close the
owned fixture after testing. Dev MCP tools are compiled only in
`dev-control` builds.

The [implementation plan](history/2026-12-30-proposals/client-mcp.md) tracks wider
compatibility tests and the Gateway and Central integration milestones.

The ignored `online_room_pairs_two_agents_and_applies_real_gateway_answers`
test in `baylee-client-mcp` opens a dev-control client against an owned
`cargo dev stack up --central … --no-client` fixture. Set
`BAYLEE_E2E_CLIENT` to the dev binary, `BAYLEE_E2E_ONLINE_GATEWAY` to
that stack's numeric loopback URL and `BAYLEE_E2E_ONLINE_ACCOUNT` to
its synthetic account file. Run the test with
`cargo test -p baylee-client-mcp --features dev-control --test seat_desktop online_room -- --ignored`.
The harness saves screenshots as described in the
[desktop E2E guide](dev/e2e.md).
Set `BAYLEE_MCP_TRACE_CALLS=1` and add `--nocapture` to log each tool's
status, elapsed microseconds and result size. The offline test then also
samples 20 zero-wait full reads of the open mulligan. These are stdio
fixture measurements. The log contains sizes and timings without decision
contents, and does not include model usage.
The online test also accepts `BAYLEE_E2E_ONLINE_NATIVE_FIXTURE` pointing at
the `BAYLEE_CENTRAL_UI_READY` marker from the owned native Central
integration fixture. Set `BAYLEE_CENTRAL_MCP_UI_ONLY=1` for that
fixture to open the tabletop once it has seeded and authenticated
its synthetic account.

Run the ignored `offline_four_seats_play_to_a_terminal_result` test in the
same binary to exercise three separate companions against one desktop.
The fixture checks distinct opening hands, recovery from a missing view
anchor, and a restarted instance that needs a fresh grant from the host.
The four chairs exchange priority, then the three agents concede and
receive the same authoritative result.

For a real CLI host smoke run, select `offline_room_for_an_external_host`
in the same test binary and set `BAYLEE_MCP_HOST_SMOKE_DIR` to a new empty
directory. The fixture writes the public `pairing-id` there. Register the
companion with that ID and have the host call `seat_ready`. The fixture
approves the instance. After verifying the host received `ready`, create a
file named `ready` in the fixture directory to start the game. Have the host
read the opening decision and submit a keep. After verifying its accepted
receipt, create `finished` in the directory to let the fixture close its client.
