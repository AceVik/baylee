# Environment variables

## Mobile release

`cargo dev mobile-release` reads these on the signing host
([the steps](../mobile.md#the-android-package-of-a-release)). No server has
any of them, and a workflow only the two secrets named below the table.

| Environment variables | Value |
|---|---|
| `BAYLEE_MOBILE_DEVICE` | The adb serial or registered hardware UDID to train on, instead of `--device` |
| `BAYLEE_ANDROID_KEYSTORE`, `BAYLEE_ANDROID_ALIAS` | Absolute local path to the release keystore and its key alias, for `--sign` |
| `BAYLEE_IOS_TEAM`, `BAYLEE_IOS_BUNDLE` | Team ID and base bundle ID without the training suffix |
| `BAYLEE_IOS_TRAIN_PROFILE`, `BAYLEE_IOS_PROFILE` | Absolute paths to the Development and Ad Hoc mobileprovision files |
| `BAYLEE_IOS_TRAIN_IDENTITY`, `BAYLEE_IOS_IDENTITY` | 40-hex public fingerprints of the Development and Distribution certificates |

`--send` needs none of them. `--sign` lets the SDK's signer ask for the
password, unless `BAYLEE_ANDROID_STORE_PASSWORD` and the optional
`BAYLEE_ANDROID_KEY_PASSWORD` (default: the store password) hold it. Keep
passwords out of command lines and files.

GitHub's environment `mobile-release` has two secrets for `android.yml`, and
no process here reads them
([what protects them](../mobile.md#where-the-android-key-is)):
`BAYLEE_ANDROID_STORE_PASSWORD`, the same password, and
`BAYLEE_ANDROID_KEYSTORE`, which there is the keystore itself in base64 and
not its path.

## Process configuration

The optional workstation dashboard `baylee-monitor` has no service-specific
environment variables; its CLI flags and user unit are described in
[`../workstation-monitor.md`](../workstation-monitor.md).

Every variable a Baylee process reads, by process. A value outside its range
refuses startup where this says so; the normative behaviour behind each is in
the document it names.

Except for the isolated Tower authority described below, servers take their settings from these variables and nothing from the
command line but `--help`/`-h` (and the gateway's `records` and `help`
subcommands; the engine server's `--attach`/`--game`/`--token`).
`--help` prints the usage and exits 0; any other argument prints the reason
and the usage and exits 2. Either way the process reads no setting, dials
nothing and binds nothing (`baylee-gateway`, `baylee-agent`,
`baylee-engine-server`, `baylee-seathost`; `baylee-feedback` takes its
`admin` and `export-reports` subcommands the same way).

## Tower authority (`baylee-tower-service`)

The separate Tower v2 executable reads one strict JSON configuration from stdin,
up to 64 KiB, terminated by EOF. An owning Rust launcher supplies it through a
private pipe from its secret source; never save it to a configuration file, pass
it as an argument or print it. No environment fallback, URL-selected executable,
shell expansion or authorization bypass exists. This is distinct from the older
Central challenge service and is not an automatic production deployment.

- `--check` validates configuration only: no database connection, listener or child.
- `--migrate` explicitly migrates the configured schema and exits. Use separate
  migration/admin database credentials; ordinary startup checks readiness and
  never silently migrates. Migration mode may omit `service`.
- `--check-admin` validates a bounded offline operation without connecting;
  `--admin` executes it with schema-owner database access and then closes the pool.
  These modes read `{configuration, operation}` instead of a bare configuration,
  accept at most 196 KiB and forbid `service`. See [Tower operations](../tower-operations.md).
- No argument starts the HTTP service and its configured verification queues.
  Unknown/extra arguments and unknown configuration fields are errors. Diagnostics
  contain no configuration values. Readiness prints only the bound public address.

Top-level fields are `database_url`, `schema`, `development` (default false), and
optional `service`. Production PostgreSQL URLs require `sslmode=verify-full` and
an absolute `sslrootcert` path, with no other URL query options. Development
permits only literal loopback IP addresses, no DNS aliases or query overrides.
The pool has eight connections maximum and five-second connect/acquire bounds.

`service` contains:

| Field | Meaning |
| --- | --- |
| `listen` | Numeric loopback socket address; production requires a nonzero port. Put the service behind the operator's verified TLS proxy, which must enforce connection/header limits. |
| `origin` | Canonical public HTTPS origin; explicit development uses numeric-loopback HTTP. This must equal Central's configured Tower audience and differ from Central itself. |
| `central` | Omit/null for the compiled live Central; development requires an explicit numeric-loopback Central origin. |
| `record_bytes` | Private raw-record budget, 1–536870912 bytes. Worker byte budgets must cover it. Resource exhaustion is technical recovery, never a fabricated game result. |
| `workers` | At most eight exact cohort workers; at least one in production. Empty development workers support transport tests only and cannot adjudicate games. |
| `awards` | Required in production; optional only for isolated development fixtures. Contains separate lowercase-hex `courier` (local Tower Courier role) and `issuer` (Central award issuer) credentials. No reuse with one another or the verifier/supervisor credentials. |

The award courier sends only immutable independently verified facts, not gameplay
state. It checks Central's exact receipt before acknowledging the durable outbox.
Earlier undelivered ordinals fence later facts of that run; other runs continue.
Central failures back off without stopping HTTP/game verification, and credentials
are rechecked live on both sides. Production startup refuses a missing courier
configuration; development omission never awards anything. Central issuer grants
must be provisioned separately with migration/operator authority, never a normal
gateway, player session or the challenge bridge. Its origin must equal `origin`.
Local shutdown reports only aggregate delivery counters, without account IDs.

Each worker contains a UUIDv7 `cohort`, an absolute native `artifact` path, separate
64-character lowercase hexadecimal `verifier` and `supervisor` credentials, and
optional `resources`. Credentials must already have their respective provisioned
operator roles. Startup probes the artifact and compares its full identity with
the immutable published cohort, including closed cohorts with unfinished runs.
Duplicate cohort workers in one process are refused. Configure every cohort that
still needs adjudication; listing one worker does not discover others automatically.
Retain its exact executable until its outstanding runs and evidence are resolved.

`resources`, when supplied, contains all five fields: `bytes`, `lines`,
`line_bytes`, `events`, `millis`. Defaults are 64 MiB, 250000 lines, 1 MiB per line,
2000000 journal entries and 55000 ms. Hard limits are 512 MiB, 2000000 lines,
1 MiB per line, 8000000 events and 55000 ms respectively. These bound independent
replay; they do not impose a fifty-five-second playing time on a human duel.

The service provides `/health`, `/v2/player`, `/v2/host` and `/v2/host/record`.
`/health` reports completed startup, not Central availability or global cohort
coverage. SIGTERM on Unix or Ctrl-C triggers graceful shutdown: listeners close,
queue workers stop and owned verifier children are reaped before database closure.
Store/configuration failures stop the service; unresolved evidence stays durable.
The gateway execution link has live native-duel and crash-recovery acceptance;
the visible native v2 client flow remains separate work. Each configured cohort
queue also checks expired execution leases, with at most three automatic
restorations of the same retained prefix. Disabled/incompatible hosts or exhausted
retries leave the run quarantined for explicit operator supervision. This is
technical recovery, never an automatic win, loss, refund or new opponent.

The real gateway integration fixture accepts `BAYLEE_TOWER_V2_ENGINE`, an absolute
path to a separately built Tower artifact. With `cargo dev central integration`
this selects the Tower-only scenario (real Central authentication, gateway, native
duel and independent automatic verification), excluding legacy challenge runs.
Copy the Tower executable before a default engine build can replace its output.
The fixture uses synthetic accounts, owns/closes its processes/listeners and removes
the database. This variable is not read by shipped services.

## Neural player and offline evaluation (`baylee-train`)

- `BAYLEE_CHALLENGE_BRIDGE_TOKEN`: the official publisher's Central bridge
  capability, exactly 64 lowercase hexadecimal digits, for `challenge stock`.
  Read into zeroizing memory, never an argument or a log. `--central-dev` selects
  an explicit numeric-loopback fixture; `--live` explicitly selects production.
  The worker keeps only private challenge packages and proof records in its
  state directory, never this credential (`docs/challenges.md`).

- `BAYLEE_EP=cuda` selects the v4 ONNX CUDA provider; unset or `cpu` uses CPU.
  Build with `--features onnx-cuda` and provide the CUDA 13 / cuDNN 9 libraries
  on `LD_LIBRARY_PATH`. A v4 binary without that feature refuses `cuda`, and
  provider initialization failures are errors. TF32 is disabled to preserve
  agreement with the FP32 rollout probability audit. This selects inference;
  Python training chooses its PyTorch device separately.
  With the locked trainer environment, the Linux library directories are
  `tools/trainer/.venv/lib/python3.13/site-packages/nvidia/cu13/lib` and
  `tools/trainer/.venv/lib/python3.13/site-packages/nvidia/cudnn/lib` (resolve
  them to absolute paths for a launch; use the actual Python minor version).
  PyTorch 2.15 no longer installs cuRAND itself; the trainer explicitly depends
  on `cuda-toolkit[curand]` because the ONNX provider requires `libcurand.so.10`.
  `seat4 ranked` (Baylee AI in Ranked) takes any provider `baylee-driver`
  knows (`webgpu`, `migraphx`, `openvino`, … or `auto`) when the binary is
  built with it, strictly and with one net for every match; Baylee AI runs
  with `BAYLEE_EP=webgpu` on the laptop, built with `onnx-webgpu`, with
  `LD_LIBRARY_PATH` naming the directory of the build's `libwebgpu_dawn.so`
  (`docs/trained-ai.md` §"Baylee AI in Ranked").
- `train_ops pipeline --manifest <path>` specifies every stage as a literal
  argument array, including its evaluation binary and `eval4 --threads` limit.
  Each ONNX session uses one CPU
  intra-op thread. Measure whole games before increasing worker counts.
- `BAYLEE_TRAIN_OPS` selects the native `train_ops` executable used by PyTorch
  checkpoint I/O, receipts and policy admission. Otherwise the adapter checks
  `PATH` and this checkout's `target/release`, then `target/debug`. It has no
  Python fallback for hashing, orchestration or admission.
- `BAYLEE_FEEDBACK_ADMIN_PASSWORD`: the password `llm_report_status` signs in
  to the feedback service's UI with (`docs/llm-seat.md` §"Giving the
  reports a status"); read from the environment only.
- `llm_collector4 collect --admin-url http://127.0.0.1:<port>` requires
  `BAYLEE_COLLECTOR_ADMIN_TOKEN`, read once into memory and never passed to
  children. The URL must be a literal loopback IP and port; redirects and
  proxies are disabled. Authentication is checked before collecting games.
  This is the dedicated collection gateway's admin credential, used only to
  abort the exact owned game after failed attempts. A separately verified
  closure does not admit the failed record or manufacture a game outcome.
  `llm_collector4 serve --admin-bind 127.0.0.1:<port>` reuses an explicitly
  supplied `BAYLEE_COLLECTOR_ADMIN_TOKEN`, or generates a random token in memory
  when unset, and passes it only to its gateway child. No token is
  written to status files, logs or command arguments; the admin unset = no admin console: `GET /admin/stats` (counts only), the accounts, card blocks, hosted models, terms and who comes in; `docs/protocol.md` §"The admin console").ener is
  off unless this bind is supplied.

## Gateway (`baylee-gateway`)

- `BAYLEE_TOWER_ORIGIN`: canonical HTTPS origin of the separate Baylee Tower
  authority. Required together with `BAYLEE_TOWER_HOST_TOKEN`; leaving both unset
  disables Tower v2 hosting. No alternate origin or engine fallback is selected.
- `BAYLEE_TOWER_HOST_TOKEN`: dedicated Tower operator credential with the Host
  role, exactly 64 lowercase hexadecimal characters. Supplied only through the
  process environment, never client input or logs. It is not a Central bridge key.
- `BAYLEE_TOWER_DEVELOPMENT`: absent or `0` requires production HTTPS; explicit
  `1` requires numeric-loopback HTTP. Partial configuration, other values, URL
  paths and cross-environment origins refuse startup. This changes transport
  selection only; player identity and host authorization remain enforced.

Enabled Tower hosts publish their connected agents' installed and available exact
artifacts every 20 seconds. The authority expires discovery entries after 60
seconds and only exposes separately approved gateway origins. Holding gateway
admission removes availability while preserving installed compatibility. These
intervals are service policy, not caller-selected leases or rules deadlines.

- `PORT` (default 28766; `0` binds any free port; `BAYLEE_PORT_FILE`, a path, receives the bound port just before serving, which is how e2e helpers find it, #279).
- `BAYLEE_BIND` (the address the TCP port listens on, a numeric IP; unset or empty = `127.0.0.1`, this machine only; `0.0.0.0` or `::` = every interface, which only an operator who means it sets, never a default; anything else refuses startup). A public gateway needs no value: its TLS proxy dials `127.0.0.1:28766` and its agent the unix socket (`docs/releasing.md` §"Where the gateway listens"). With `BAYLEE_ENGINE_URL` unset, engines are told to dial the bound address, or loopback when it is every interface.
- `DATABASE_URL` (required).
- `BAYLEE_DB_POOL` (8 request connections). An official challenge host uses one
  additional dedicated connection for its runtime ownership lock.
- `STORE_PATH` (import-only, not gitignored).
- `BAYLEE_BANLIST_UPDATES`: `off` stops the daily reading of the European Highlander council's page (`docs/banlists-and-formats.md` §"The council's list updates itself"); the list in the store, or the compiled one, stays in force. Every test sets it. Set, it decides and is an administrator cannot change it from the client; unset, they may (`docs/protocol.md` §"More of the administration from the client").
- `BAYLEE_CATALOG_UPDATES`: `off` stops the gateway from filling and refreshing its own card table (`docs/dev/database.md` §"Gateway and catalog"). Unset, it is on. Every test sets it to `off`, and so do `cargo dev stack`, `cargo dev mobile` and the collector unless it is set. Set, it decides and is an administrator cannot change it from the client; unset, they may (`docs/protocol.md` §"More of the administration from the client").
- `BAYLEE_CATALOG_SOURCE`: another origin for the bulk files than `https://api.scryfall.com`, for a mirror or a test's own server.
- `BAYLEE_ART_PATH`/`BAYLEE_DECK_IMAGE_PATH` (`off` disables; empty also refuses uploads; `/art` answers signed-in players only and the wasm client takes art straight from Scryfall, `docs/protocol.md` §"Card art").
- `BAYLEE_REGISTRATION` (`open`, the open beta's setting and what unset means: anybody new; `off`: no Central account new here but an admin's; `invite`, the closed beta's, stops the start since its keys are gone (10.11.2026); `docs/protocol.md` §"Who may come in new"; who a Central account new here may be, `docs/central-login.md`).
- `BAYLEE_AUTH_MODE` (whom the gateway lets in: `guests`, `central` or `mixed`; set, it wins over the console's choice and locks it, unset the console's choice holds, and without one the gateway follows its link: `central` where it is linked to Baylee Central, `guests` where it is not; any other value stops it; replaces `BAYLEE_GUESTS`, which is read no more; `docs/central-login.md` §"Who a gateway lets in").
- `BAYLEE_GUEST_CAP` (live guests, default 1000, `0` = no cap; guests sign in with a display name only, are purged when their last session lapses, 30-day sliding, and may not upload images). Set, it decides and is an administrator cannot change it from the client; unset, they may (`docs/protocol.md` §"More of the administration from the client").
- `BAYLEE_TRUSTED_PROXIES` (comma-separated proxy addresses whose `X-Forwarded-For` the per-address limiters believe, read from the right and over several lines as one list, so a proxy that appends an entry or a line of its own is as good as one that replaces the header; a proxy not on the list makes every client its one address, so on the official gateway all direct reports then share one address's 10 an hour, and every client counts as this machine, which the bound on sockets that have said no hello leaves out).
- `BAYLEE_AGENT_TOKEN` (set = the operator runs the agent; unset = the gateway starts one of its own, next section; unset with `BAYLEE_COMPANIONS=off` = no agent).
- `BAYLEE_REALM_TOKEN` and `BAYLEE_WORLD_TOKEN` opt a development gateway into
  Adventure. Leave both unset to disable it. The first is shared only with
  the trusted coordinator, the second only with approved simulation workers.
  Supply two independent random values of 32–512 printable ASCII bytes each,
  excluding spaces. A partial pair, identical values, or reuse of the
  gateway's other role credentials refuses startup. Pass them in the process
  environment. Use authenticated TLS outside numeric loopback. Restart the
  gateway and affected processes together to rotate. Read
  [Adventure relay](../protocol.md#adventure-relay) and the separate erasure
  requirements in [privacy](../privacy.md) before enabling the realm.
- `BAYLEE_PUBLIC_URL` (what the gateway calls its own address in a bug report; where it is `https`, the gateway also shakes hands with it once a day, hourly after a failure, to tell its administrators until when the certificate holds: no other address is dialled, no redirect followed and nothing sent). The gateway sends no mail since the cutover; `BAYLEE_SMTP_URL` and `BAYLEE_MAIL_FROM` are not read.
- `BAYLEE_ENGINE_URL` (set for a remote agent).
- `BAYLEE_UNIX_SOCKET` (a path: also serve every route on a unix socket, `0660`, a stale file removed; an agent on it is local, and so are its games, `/health` `games.local_running`; `docs/protocol.md` §"On the same machine: the unix socket").
- `BAYLEE_GATEWAY_NAME` (what `GET /info` names the gateway; unset = the client shows the address; over 64 characters or a control/bidi character refuses startup).
- `BAYLEE_SOURCE_URL` (what `/info` and `/source` name as this build's source, AGPL §13; unset = the repository; not `http(s)://`, over 200 characters, or a whitespace/control/bidi character refuses startup).
- `BAYLEE_IMPRESSUM_URL` (the operator's legal notice, `/info` `impressum`, `null` when unset; the client links it with its host on the front door's About, the terms sheet and Settings → Network; not `https://` with a host, over 200 characters, or a whitespace/control/bidi character refuses startup; no privacy URL, the terms carry the privacy notice).
- `BAYLEE_FEEDBACK_URL`/`BAYLEE_FEEDBACK_TOKEN`/`BAYLEE_FEEDBACK_KEY` (`POST /reports` forwards to that service; unset URL = 503; the key makes the reporter pseudonym, unset = derived from the token; `docs/feedback.md`).
- `BAYLEE_DIRECT_REPORT_KEY`: turns on `POST /client/reports` on the official gateway (with `BAYLEE_REPORTS_TO=central` and the bridge) and keys its device pseudonyms; at least 16 characters, else startup refuses; the feedback service's `FEEDBACK_DIRECT_KEY` value keeps a device's reports linkable; 10 an hour per address (IPv6 per /64) and 40 in all, of Central's 120 for the gateway (`docs/feedback.md`).
- `BAYLEE_REPORTS_PER_HOUR`: each account's bug reports an hour, `POST /reports` and a host's chairs' `POST /lobby/games/{id}/chair/report` together; default 64, as the official gateway keeps it. A whole number of at least 1, else startup refuses (`reports configuration rejected: BAYLEE_REPORTS_PER_HOUR …`). The same for every account and every report, never tied to `client.source` (the client's unchecked word). The LLM collector's private gateway sets 2000 for its own seat accounts (`llm_collector4`, `REPORTS_PER_HOUR`), since each seat files one bug report a report (`docs/feedback.md`). Set, it decides and is an administrator cannot change it from the client; unset, they may (`docs/protocol.md` §"More of the administration from the client").
- `BAYLEE_TRAINING_KEY`: the secret the mana streams' player keys are made under (HMAC-SHA256 of the account id, #574, `docs/protocol.md` §"Mana payments for training"). Unset or empty: `POST /games/{game}/mana` answers 404 and no stream is kept. At least 32 characters and none of the gateway's other secrets, or startup is refused. Never change it once streams are kept: a key made under another secret is another player, and an account's deletion no longer finds its streams to untie them.
- `BAYLEE_REPORTS_TO`: `feedback` (default) or `central`, which files `POST /reports` with Baylee Central under the gateway's Central link instead (a reported chat message still goes to the feedback service); `central` without `BAYLEE_FEEDBACK_KEY` or `BAYLEE_FEEDBACK_TOKEN` refuses startup; any other value refuses startup (`docs/feedback.md` §"To Baylee Central instead").
- `BAYLEE_RECONNECT_SECS` (the reconnect window a room gets when it names none, default 180, `10..=3600`). Set, it decides and is an administrator cannot change it from the client; unset, they may (`docs/protocol.md` §"More of the administration from the client").
- `BAYLEE_REPLAY_JOBS` (replay jobs at once, default 4, `0..=64`, `0` = no replays: `/replays` routes `503`, `/info.replays` `null`; `docs/protocol.md` §"Replays").
- `BAYLEE_REPLAY_JOB_SECS` (how long a replay job may take, default 60, `1..=600`, past it `504`).
- `BAYLEE_ADMISSION_HOLD` (an absolute path; while that file exists no new game starts on any agent, `503`, running games go on, `/health` `admission`; a deploy with deploy hooks places it, `docs/deploy-hooks.md`, `docs/protocol.md` §"Holding admission during a deploy").
- `BAYLEE_ROOM_GRACE_SECS` (how long a waiting room keeps the chair of a player whose sockets all closed, default 60, `1..=600`). Set, it decides and is an administrator cannot change it from the client; unset, they may (`docs/protocol.md` §"More of the administration from the client").
- `BAYLEE_WS_TICKET_SECS` (a socket ticket's life, default 45, `1..=600`, anything else refuses startup).
- `BAYLEE_CHAIR_TICKETS=off` (no host may hand a chair to a seat bridge: ticket and redemption `403`).
- `BAYLEE_CHAIR_TICKET_SECS` (a host's chair ticket for its seat bridge, default 120, `1..=600`; the delegate must be named `LLM-…`; the bridge sits on it with no account, so guests off still seat it; `docs/protocol.md` §"A host's chair for a seat bridge").
- `BAYLEE_LAB_ACCOUNTS` (the gateway account ids, comma-separated, that may open lab tables, `POST /lab/tables`; unset, nobody; `docs/protocol.md` §"Lab tables").
- `BAYLEE_WS_LEGACY_TOKENS=off` (refuse the old `?token=` on sockets before its end, 2026-10-31; `docs/protocol.md` §"Opening a socket: tickets").
- `BAYLEE_TERMS_PATH` (a UTF-8 Markdown file ≤ 64 KiB for every language, or a directory of at most four `terms.<lang>.md` such files, `terms.en.md` required as the fallback, all naming one `<!-- version: … -->`; unset = the default terms every gateway ships, `docs/gateway-legal/`; `off` = none and nothing changes; a version an admin publishes in the console, `POST /admin/terms`, wins over both; `GET /terms?lang=` carries the version's `digest`; a Central account's acceptance lives on Central and a Central-bound session that has not accepted gets `403` `terms_required` on all but `GET /terms`, sign-out and `DELETE /account`; e2e helpers set `off`; unreadable, oversize, empty, no `en`, two versions, `draft` or a control character refuses startup; `docs/protocol.md` §"Terms of use (WG-1)"; `docs/terms-placeholder.md` and `docs/terms-placeholder/` are not legal text).
- `BAYLEE_ADMIN_TOKEN` (≥ 32 characters, none of the gateway's other secrets; unset = no admin console: `GET /admin/stats` (counts only), the accounts, card blocks, hosted models, terms and who comes in; `docs/protocol.md` §"The admin console").
- `BAYLEE_ADMIN_BIND` (`127.0.0.1:28767`; loopback only, else startup refuses; never on the public port or the unix socket; `BAYLEE_ADMIN_PORT_FILE` as `BAYLEE_PORT_FILE`). The console refuses `Origin`/`Sec-Fetch-*` and a non-loopback `Host` before the token, compares it in constant time, shuts for 5 min after ten wrong ones, wants `X-Baylee-Admin` on a change and logs each change on `baylee_gateway::audit` without a token or a reason; `docs/protocol.md` §"The admin console".
- `BAYLEE_ADMIN_WATCH` (unset or `on` = this gateway's administrators may follow a running game from the client without the table being told; `off` = nobody may, and the rest of `/manage/…` is as it is; anything else refuses startup; `docs/protocol.md` §"Watching as an administrator").
- `BAYLEE_ADMIN_WATCH_EVERYTHING` (unset or `off` = whoever follows a game that way is shown what a spectator sees; `on` = they are shown every hand, every library, the sideboards and what lies face down as well, and on the administration page the deck lists of finished games and of players, and in its sums what a single deck had (from five decks on otherwise), which the operator's own terms should say before it is switched on; anything else refuses startup; it changes nothing where `BAYLEE_ADMIN_WATCH=off`; `docs/protocol.md` §"What the administrator sees").
- `BAYLEE_ADMIN_ORDERS` (what this gateway's administrators may order from the client: `all`; `play` = bans, card blocks, announcements, lines to a table, taking somebody out of a waiting one and ending a game, and nothing about the gateway itself; `off` = nothing, they only read. Unset it is `all` where a supervisor looks after the gateway's programs and `play` elsewhere; anything else refuses startup; `docs/protocol.md` §"More of the administration from the client").
- `BAYLEE_HOST_ORDERS` (an absolute path, `/run/baylee-orders` on a server with the helper `baylee-orders`; unset = nobody there starts a part anew or a backup for an administrator, and the page says so): the directory with `in`, where the gateway puts such an order, and `out`, where it reads the answer. A gateway that brings its own parts needs none for its restarts; anything but an absolute path refuses startup; `docs/releasing.md` §"Orders from the game client".
- `BAYLEE_BACKUP_STAMP` (a file; unset = the page says nothing of backups): whoever makes the backups writes it when one is finished, and the gateway shows administrators in the client when it was last written (`GET /manage/server`, `GET /manage/database`). An empty file, or any text that is not the following, is a good backup of the moment the file was written. As a JSON object of at most 64 KiB it may also say, each field optional: `ok` (`true`, or anything else for one that failed), `bytes`, `secs` (how long it took), `good_at` (when the last good one was finished, for a failed one) and `tested_at` (when one was last restored and found whole), both RFC 3339. An object that breaks off is never a good backup; within ten seconds of the file's last change it, or an empty file, is one that is being written, and what was said before still holds. The gateway makes no backup. Where the helper of `BAYLEE_HOST_ORDERS` knows how the service that makes them last ended, that is shown, and the stamp adds the size and the last restore of the same run.
- `RUST_LOG` (what the process writes to its output; unset = errors only, and for an agent and its engines `warn,baylee_agent::life=info`: every warning and error, and when the agent and each engine began and ended): in the gateway it does not touch what administrators read in the client, which is always from `info` on and only of this repository's own programs (`docs/protocol.md` §"More of the administration from the client").
- `BAYLEE_MCP_OPERATOR_SHA256` enables `/mcp/operator` on the existing loopback admin listener. Supply the lowercase SHA-256 digest of a separately generated 256-bit bearer written as lowercase hexadecimal. Provision the bearer to its MCP client through a secret store. The digest must differ from the digests of the console, agent, hosted-agent and feedback credentials. See [Gateway operator MCP](../protocol.md#gateway-operator-mcp).
- `BAYLEE_MCP_OPERATOR_EXPIRES_UNIX` optionally sets the positive Unix timestamp at which the operator bearer stops authorizing requests. Update or remove the configured digest and restart the Gateway to rotate or disable it.
- `BAYLEE_MCP_SEAT_HOST` enables Gateway-managed hosted seats. Give the absolute path to the installed `baylee-mcp-seat-host` build. Set `BAYLEE_PUBLIC_URL` to the canonical HTTPS origin routed by a same-host proxy over loopback. A numeric loopback HTTP origin is accepted for development. The optional report permission uses the existing Gateway feedback configuration. See [hosted seats](../history/2026-12-30-proposals/hosted-mcp.md#route-hosted-seats-through-gateway).
- `BAYLEE_CENTRAL_CONFIG_FILE` (the operator's file linking the gateway to Baylee Central: the official gateway's `bridge`, or a registered gateway's `origin`, `credential`, `heartbeat` and `metadata`; read once at start, never logged; it takes precedence over a pasted token; `docs/central-login.md`).
- `BAYLEE_CENTRAL_TOKEN_FILE` (a file, readable by its owner alone, holding the token that links this gateway to Baylee Central; looked at every ten seconds while the gateway runs and used like one pasted into the console, unless the console was used later, to link or to unlink, which holds over a restart until the file is written anew; unset, `central-token` in the state directory of a gateway that starts its programs itself; `docs/central-login.md`).
- `BAYLEE_CENTRAL_ENDPOINT` (where a gateway token pasted into the console talks to: `live` by default, or an explicit numeric-loopback development origin such as `http://127.0.0.1:28790`; anything else refuses startup; `docs/central-login.md` §"Linking a gateway with a token").


A client built with `dev-control` reads `BAYLEE_DEV_SEED` (a number): every game it
starts takes that seed, so a scene plays the same game again
(`cargo tools pgo client`). A shipped build has no such switch.

It also reads `BAYLEE_DEV_DECKS` (showcase deck keys, `;`-separated, such as
`ring-lyra;ring-ryusei;ring-tatyova;ring-sheoldred`): offline, those decks
from `data/decks/showcase/` replace the built-in ones in that order, the
player's chair takes the first and a room's other chairs the next, and a
starting board (dealt with `BAYLEE_DEV_SEAT_*` or laid out by the room's
rules) may hold only cards of its seat's deck, in that deck's printings.
An unknown key stops the client. Published pictures are dealt this way
(`docs/dev/media.md` §"Pictures for publication").

For a picture it reads three more: `BAYLEE_DEV_SEAT_LIFE` (`0:14;1:27`, each
seat's life as the game begins; a bad one stops the client), `BAYLEE_DEV_CLOCK`
(`42`: the seconds each of this seat's questions is given, drawn only, since a
local table is untimed and nothing ends when they do; only the order of triggers
is sent by the client itself just before zero) and
`BAYLEE_DEV_LOOKS` (an absolute directory with a `looks.json`, such as
`data/looks/examples`: the sleeves and playmats `/advent example_gallery` and
`example_table` show).

`BAYLEE_DEV_PLANE` deals a local table its shared planar deck. Separate plane
names with semicolons and leave off the seat number. One name fixes the
opening plane. For offline composition trials a passive client reads
`BAYLEE_DEV_WORLDS`, a directory of 1280 × 720 stills (`01.jpg` through
`40.jpg`, in `planeworld/palette.rs` order) and optional loops of the same
numbers (`.avif` or `.mp4`). The `/seed` fields `plane_world` (1–40, 0 to
restore the deal), `plane_layout` (an arrangement tag), `plane_open`
(show the sheet) and `plane_mats`
(a boolean) change only the picture. The trial uses two landscapes as mats.
`BAYLEE_DEV_PLANE_SEATS` (2–8) opens this table directly with local seats.
`BAYLEE_DEV_PLANE_GAME` chooses `duel`, `free`, `teams`, `giant`, `star`
or `traitor` with the shared deck and five lands. A passive client with
`BAYLEE_DEV_PLANE_PORT` uses that loopback port for the signed files.
The [review driver](e2e.md#planechase) sets it from its local server
and reads `BAYLEE_PLANE_PACK` and the optional `BAYLEE_PLANE_ART`.
`BAYLEE_PLANE_SHOTS` names the output directory for the ignored
`plane_tables` test. Give it a new directory for a fresh run.

`BAYLEE_DEV_GPU=1` has a `dev-control` client time its render passes on the
graphics card, for `/perf` (`docs/perf-client.md`).

`BAYLEE_DEV_NOW` (`2026-12-31T23:59:50`, local time) is the moment at which a
`dev-control` client's clock for the holidays starts; it runs on from there. A
bad one is named in the log and left aside. `POST /season` of the harness sets it while the client
runs (`{"at":"2027-01-01T00:00:20"}`), with `"watched":true` as if that second
came while somebody looked on, and `{}` gives the real clock back.

`BAYLEE_DEV_RENDER_THREADS=many` runs the render world's schedules on Bevy's
pool from the first frame on, as the desktop's are, where a phone's run on one
thread: for measuring what a start costs either way.

A `dev-table` gateway reads `BAYLEE_DEV_SEAT_BOARD` (`0:Card;1:Card`, `baylee_cards::decks::deal_named`) and `BAYLEE_DEV_SEAT_HAND` (the same list; it replaces the opening hand of the seats it names, as in the client); a bad spec refuses startup. Keep board and hand seeding behind the feature.

CORS is `Access-Control-Allow-Origin: *` without `Allow-Credentials`: keep bearer-header auth, never set cookies.

## Gateway: what it brings along

`baylee-gateway` started with nothing but `DATABASE_URL` starts its agent and
engines itself (`crates/baylee-companions`). What the operator set up stays
theirs: `BAYLEE_AGENT_TOKEN` or `BAYLEE_ENGINE_URL` set means the agent is, and
the gateway then serves in its own process and starts, downloads and installs
nothing.

The process that was started is then the supervisor: it starts the serving
gateway and the agent as its children, listens on nothing, and stops them by
closing a pipe, so that neither outlives it. Once a newer release is installed,
it starts that release's own supervisor instead and stays its parent, so the
process number systemd or Docker knows never changes (`docs/releasing.md`
§"Who else takes it"). The agent and the engines are,
in this order, those beside the gateway, where the agent is of the gateway's
own build, and the signed package of the gateway's version
(`docs/releasing.md` §"The server package"). What lies beside the gateway is
started only where nobody else could have put it there: it and its folder
belong to the gateway's user or to root, are no links, and are writable by
nobody else. The group whose number is the user's is excepted: on Debian and
Ubuntu that is the user's own, and new files are writable by it; whoever is
put into it by hand could change the programs. Otherwise the parts
table names the file and the reason, and the package is used. An installation that is to work
without the package needs both engines: `cargo build --release -p
baylee-engine-server` is the one for tables with a loop rule and is put
there as `baylee-engine-standard-loops`; the same with
`--no-default-features` is the one for all others, `baylee-engine-server`.
`RUST_LOG` unset, it says what it fetches, starts and installs, and the
gateway and the agent say errors only.

- `BAYLEE_COMPANIONS=off`: nothing is started beside the gateway. Every test
  sets it, and so do `cargo dev stack`, `cargo dev mobile` and the collector.
- `BAYLEE_COMPANION_AGENT=off`: no agent.
- `BAYLEE_RANKED_HOST=off`: this gateway hosts no ranked match.
- `BAYLEE_PACKAGES=off`: never downloads the release's signed package. Only
  what lies beside the gateway is started, nothing is updated, and a gateway
  that brings its own agent then hosts no ranked match.
- `BAYLEE_UPDATES`: `install` (a newer release is installed by itself; what
  unset means until an administrator chooses otherwise in the client), `tell`
  (it is only named) or `off` (nobody looks, and the program that was started
  runs even where a newer one is installed). GitHub is asked every five
  minutes, and a release is installed as soon as no running game would end by
  it, or once it has waited for 24 hours. Set, it wins and locks the
  client's switch; any other value refuses startup. Only an unchanged gateway
  from a release's package installs; one an operator built is told. Where the
  administrator's choice (`updates.json` in the state directory) cannot be
  read or holds a word this version does not know, a release is only named,
  and the page says so, until somebody chooses again.
- `BAYLEE_STATE_DIR` (where the packages and the record of updates lie, about
  1 GB a version; unset = systemd's `STATE_DIRECTORY`, else for root
  `/var/lib/baylee`, else `XDG_STATE_HOME/baylee` or `~/.local/state/baylee`,
  on macOS `~/Library/Application Support/Baylee Gateway`). It must belong to
  the user the gateway runs as, be no link, and be writable by nobody else;
  otherwise the gateway says so and runs with what lies beside it. One gateway
  a directory: a second one started on it says so and ends.
- `BAYLEE_SUPERVISED`, `BAYLEE_SUPERVISED_STATE`, `BAYLEE_LATER_SCHEMA`,
  `BAYLEE_LAUNCHED`, `BAYLEE_LAUNCHER_KEYS` and `BAYLEE_LOG_MARK` (the word in
  front of each line of a part's log, by which the supervisor knows it) are
  set by the gateway for its own children and are nobody else's to set.
- `BAYLEE_TEST_PACE` (`closes`, `waits_most`, `said_before`, in seconds) is
  read only in such a build too.
- `BAYLEE_TEST_PACKAGES` is read only in a build with the feature
  `test-packages`, which never ships.

## Adventure coordinator and workers

The [local stack](../adventure.md) supplies these automatically. For a
separate development installation provision them per process.

| Variable | Process | Meaning |
| --- | --- | --- |
| `BAYLEE_WORLD_GATEWAY` | both | Gateway origin without credentials, path or query. Use WSS or HTTPS. Plain WS or HTTP is allowed on numeric loopback. Required by the coordinator, defaults to `ws://127.0.0.1:28766` on workers. |
| `BAYLEE_REALM_TOKEN` | coordinator | Match the gateway's coordinator credential. |
| `BAYLEE_WORLD_TOKEN` | worker | Match the gateway's worker credential. |
| `DATABASE_URL` | coordinator and erase utility | Dedicated realm database. See [database](database.md#adventure). |
| `BAYLEE_WORLD_CONTENT` | both | Optional path to the same validated binary or JSON pack on all hosts. Defaults to the bundled twelve-region world. |
| `BAYLEE_REALM_STORY_MODEL` | coordinator | Optional installed Ollama name, `lmstudio:baylee-story`, `deepseek:deepseek-flash` or `deepseek:deepseek-v4-pro` for [NPC dialogue and personal epilogues](../adventure-stories.md). Unset by default. Without it, both use authored text and send no requests. |
| `BAYLEE_REALM_STORY_REMOTE_LIMIT` | coordinator | Maximum DeepSeek attempts per process, default 10, zero disables. A gateway reconnect retains the count. |
| `BAYLEE_ADVENTURE_ENV_FILE` | local stack, coordinator, standalone editor | Absolute path to a private [Adventure.env on Unix](../adventure-stories.md#local-adventureenv-on-unix), for example `$HOME/.config/baylee/adventure/Adventure.env` after shell expansion. Requires an explicit DeepSeek model such as `deepseek:deepseek-v4-pro`. A regular file owned by the user, mode `0600`, no symlinks, at most 4096 bytes. Exactly one unquoted `BAYLEE_ADVENTURE_DEEPSEEK_KEY=` assignment with its value and optional `#` comment lines. An invalid file disables this source without fallback. |
| `BAYLEE_ADVENTURE_KEYCHAIN` | coordinator, editor | Set to `1` with an explicit DeepSeek selection to read the [macOS Keychain entry](../adventure-stories.md#other-credential-sources). No fallback to a process key. Use only one credential source. |
| `BAYLEE_ADVENTURE_DEEPSEEK_KEY` | standalone coordinator or editor only | Process-scoped credential for an explicit DeepSeek selection without Keychain or a credential file. Keep unset for `cargo dev stack` to avoid inheritance by unrelated processes. |
| `BAYLEE_TEST_LIVE_DIALOGUE` | ignored realm test only | `1` permits the explicitly invoked `live_deepseek_greeting` test to send one paid V4 Pro request with fictional context. No effect during normal gameplay. |
| `BAYLEE_DEV_WORLD_GATEWAY` | desktop debug client | The local `--world` launcher sets this to its own numeric loopback origin. Enables a picker shortcut only when it matches `BAYLEE_GATEWAY`. |
| `BAYLEE_WORLD_CAPACITY` | worker | Maximum number of simultaneous zones, 1–12 (default 12). Leave unset on each host to cover the full starter pack during failover. |
| `BAYLEE_WORLD_LOG`, `BAYLEE_REALM_LOG` | worker, coordinator respectively | A single tracing level for service diagnostics, default `info`. |

## Gateway: friends and chat

`docs/protocol.md` §"Friends and chat (beta.8)", `baylee_protocol::social`, gateway `social/`.

- `BAYLEE_SOCIAL` (`off` = every `/social/…` route and the social ticket `403`, `/info.social` `null`; unset or `on` = on; anything else refuses startup). Set, it decides and is an administrator cannot change it from the client; unset, they may (`docs/protocol.md` §"More of the administration from the client").
- `BAYLEE_SOCIAL_KEEP_DAYS` (days an undelivered message is held, 1–30, default 14, a guest's device always 1; anything else refuses startup).

The gateway carries sealed bodies it cannot open, checks a device statement and a reported message with `baylee-seal`, and logs counts and refusal kinds only. A table's chat members are the accounts in its chairs: AI, seat-bridge and spectator seats never receive chat, and the engine never sees a social frame.

## Gateway and seat agent: hosted model seats

`docs/protocol.md` §"Hosted language-model seats", `docs/llm-seat.md` §"A hosted seat".

Gateway:

- `BAYLEE_SEATHOST_TOKEN` (≥ 32, none of its other secrets; unset = no hosted seat).
- `BAYLEE_SEATHOST_BRIDGE_URL` (where hosted bridges dial, default the loopback port).

Seat agent `baylee-seathost` (`scripts/server/baylee-seathost@.service`, one OS user per instance):

- `BAYLEE_SEATHOST_TOKEN`.
- `BAYLEE_SEATHOST_NAME`.
- `BAYLEE_SEATHOST_STATE` (its `hosted.json`, `spend/<id>.json`).
- `BAYLEE_SEATHOST_CAPACITY`.
- `BAYLEE_SEATHOST_BRIDGE_GATEWAY` (required on `unix:`).
- `BAYLEE_SEAT_BIN`.
- `BAYLEE_KEY_STORE=file:<dir>`.

Registered hosts only; keys write-only over the unix socket; tests use in-process launchers, never a real model.

## Agent (`baylee-agent`)

- `BAYLEE_GATEWAY` (`unix:<path>` dials the gateway's unix socket and hands engines the same; `baylee_protocol::unix_socket` reads it).
- `BAYLEE_AGENT_TOKEN`.
- `BAYLEE_AGENT_NAME`.
- `BAYLEE_AGENT_CAPACITY` (0 = unlimited).
- `BAYLEE_ENGINE_BIN` (default `baylee-engine-server` beside the agent).
  Without an explicit override, the agent also probes the two known installed
  siblings `baylee-engine-standard-loops` and `baylee-engine-tower` (with
  `.exe` on Windows) when present. It never scans for other executables.
- `BAYLEE_ENGINE_BINS` (additional installed engine executables, an OS path list:
  colon-separated on Unix and semicolon-separated on Windows). Each executable
  is canonicalized and probed with `--metadata` before registration. Configure at
  most sixteen including `BAYLEE_ENGINE_BIN`; duplicate identities/paths and failed
  probes stop startup. The gateway selects exact metadata; paths stay local.
  An executable of an older build than the agent's, with an older protocol, is
  taken too: the gateway orders it only for a game that build began and that
  goes on after an update (`docs/protocol.md` §"Which side checks the
  protocol"); one of a newer protocol stops startup.
  Setting this variable, including to an empty value, overrides sibling
  discovery. An explicit `BAYLEE_ENGINE_BIN` also disables sibling discovery
  unless additional binaries are explicitly listed.
- `BAYLEE_ENGINE_BUILD` (legacy informational field, default the agent's own
  build). Protocol 48 selects the probed identities, never this override.
- `BAYLEE_FORESIGHT_SLOTS` (a directory the engines take their search slots in; unset = one the agent makes for its own engines, mode `0700`, a random name under systemd's `RUNTIME_DIRECTORY`, else `XDG_RUNTIME_DIR`, else the temporary directory, removed when the agent stops; name one only to share the machine's count between several agents, and then a directory of their user's own with mode `0700`, which the engines check). The agent hands it to every engine it starts, and makes it again (`0700`) first if something swept it away.

Its engines inherit the agent's environment (less its token), so the house's search is set on the agent's unit: `BAYLEE_FORESIGHT`, `BAYLEE_FORESIGHT_WORK`, `BAYLEE_FORESIGHT_SEARCHES` and `BAYLEE_FORESIGHT_WALL_MS` below.

The agent sets `BAYLEE_WORK_REPORT=1` on attached engines and supplies private
stdin/stdout pipes. This is an ownership protocol, not a player or operator
rule switch: stdout carries only Idle/Busy bytes, stderr the log, and stdin stays
open and empty for the lifetime of the owner. EOF stops the engine independently
of its rules thread. Startup has 30 seconds; one unresponsive outer operation
has 60 seconds; idle human thinking has no such deadline. The parent samples
resident memory every 250 ms and interrupts at 2 GiB. This is sampled resource
containment, not an OS memory reservation or a guarantee against transient
overshoot. Hosting capacity and OS/service memory isolation still need to fit
the machine. Limits are technical failures, never an invented win or draw.

Those pipes, `BAYLEE_ENGINE_TOKEN`, `BAYLEE_WORK_REPORT`,
`BAYLEE_FORESIGHT_SLOTS`, the `--attach <url> --game <id>` arguments and the
`--metadata` probe are how an agent starts an engine of any build it keeps,
an older one too: they belong to the engine link and only ever gain
(`docs/protocol.md` §"Which side checks the protocol").

On the server a deploy that keeps games (`BAYLEE_DEPLOY_KEEP_GAMES=1` in
`/etc/baylee/deploy.env`, `docs/deploy-hooks.md` §"Keeping games across a
deploy") writes `BAYLEE_ENGINE_BINS` into `/etc/baylee/agent-engines.env`: this
release's two siblings of `baylee-engine-server` and the two standard engines
of every older build a running game still plays on, under `/opt/baylee/engines/<rev>/`,
with the Tower cohort's pinned engine (`BAYLEE_DEPLOY_TOWER_ENGINE` in `deploy.env`)
in place of this release's Tower engine. The agent's unit reads it with `EnvironmentFile=-/etc/baylee/agent-engines.env`.

## Feedback service (`baylee-feedback`)

`docs/feedback.md`.

- `FEEDBACK_DATABASE_URL` (required, its own database).
- `FEEDBACK_GATEWAY_TOKENS` (`name=token,…`).
- `FEEDBACK_READ_TOKEN`.
- `FEEDBACK_ADMIN_TOKEN` (each ≥ 16 characters, none twice).
- `FEEDBACK_BIND` (`127.0.0.1:28780`).
- `FEEDBACK_POOL` (4).
- `FEEDBACK_WEB_DIR` (the built `web/feedback` UI; unset = `/` is 404).
- `FEEDBACK_TRUSTED_PROXIES` (for the sign-in limiter, the token routes' limiter and the direct allowance).
- `FEEDBACK_INTAKE_PER_HOUR` (2000) and `FEEDBACK_INTAKE_MIB_PER_HOUR` (1024): what one gateway's intake token may file an hour, in reports and MiB of bodies; past either `429`; anything but a whole number of at least 1 refuses startup (`docs/feedback.md` §"Intake").
- `FEEDBACK_DIRECT_KEY` (≥ 16, none of the tokens; unset = `POST /client/reports` is 503).
- `FEEDBACK_CONTACT_ORIGINS` (the landing page's origins, `https://…` or loopback `http://`; unset = `POST /site/contact` is 503; CORS names only these, a filled honeypot is answered 201 and dropped, messages in `feedback_contact` are swept 90 days after done and a year after arrival; `docs/feedback.md` §"The landing page's contact form").
- `FEEDBACK_IMPRESSUM_KEY`/`FEEDBACK_IMPRESSUM_BLOB` (both or neither; the key ≥ 32, none of the tokens, signs proof-of-work challenges; the blob is the file `crates/baylee-tools/src/site/impressum.rs` wrote, server-only, never in the repo; unset = `/site/impressum…` is 503; suspicion only raises the puzzle's difficulty or, beyond doubt or after the honeypot, answers a decoy, never refuses a person; `docs/feedback.md` §"The Impressum").
- `FEEDBACK_GATEWAY_ADMIN_URL`/`FEEDBACK_GATEWAY_ADMIN_TOKEN` (both or neither; the gateway's console and its `BAYLEE_ADMIN_TOKEN`, ≥ 32, none of the service's tokens; `baylee-deploy stage` makes one and writes both env files `0600`): `/ui/api/admin/…` passes a signed-in admin (session, CSRF on writes) on to it, builds each request itself, and answers a refused token `502`, never `401` (`docs/feedback.md` §"The admin console").

The UI's GitHub issue carries only the admin's own summary, a category and the build, never report text or a link back (owner, 08.10.2026). The direct route takes a report from a client signed in nowhere: no credential, a random device id it keeps only as an HMAC, per-address and service-wide hourly allowances in memory, stored `channel = 'direct'`, gateway `(direct)`, its record `record_origin = 'client'`; the only route with `Access-Control-Allow-Origin: *` (`scripts/server/feedback-direct.caddy`). A client's record (either road) is checked for shape only: the service links no engine. Deploy the service before the gateway. The UI (#311) signs in admins made only by `baylee-feedback admin add|remove|list` and talks to `/ui/api/…` with a session cookie (the service's own origin; the gateway's no-cookie rule stays); the token routes are unchanged. `cargo` never needs node: CI's `web-feedback` job and `baylee-deploy` build the UI.

## Engine server (`baylee-engine-server`)

- `--attach/--game/--token` or `BAYLEE_ATTACH_URL`/`BAYLEE_GAME`/`BAYLEE_ENGINE_TOKEN`: all three, or it refuses to start; none at all = listening dev harness (`PORT`, `0` and `BAYLEE_PORT_FILE` as on the gateway; `BAYLEE_BIND`). Never bind it publicly: unauthenticated, every hand leaks.
- `BAYLEE_ENGINE_PUMP_STEPS` (attached transport only, default `128`, integer `1..=128`; invalid values refuse launch). `1` publishes each house-pump slice for local neural-seat experiments. A socket action followed by house work can still share one output batch; this does not expose internal automatic actions or guarantee training-equivalent observations for mixed house/socket tables. Two connected socket seats receive their own filtered view after every explicit answer.

The house's search at the tables an attached engine hosts (`docs/house-ai.md` §"Foresight at a host"; read once at launch, a value out of its range refuses launch; the dev harness never searches):

These ordinary-game foresight settings and `BAYLEE_ENGINE_PUMP_STEPS` do not
configure the compiled Tower v2 attachment. It uses the cohort's frozen Expert
policy, native extensions and a single decision per pump/record barrier. The
agent's process/RSS watchdog still applies; it is never a rules defeat.

- `BAYLEE_FORESIGHT` (`on`, the default, or `off`: every level answers as its heuristics do).
- `BAYLEE_FORESIGHT_WORK` (percent of each level's own bound one search may spend, `1..=100`, default `100`; never more than `expert`'s bound, eight million units, whatever a preset says; below 100 the levels play weaker than measured).
- `BAYLEE_FORESIGHT_SEARCHES` (searches at once on the machine, among every engine of the agent, `1..=256`; default half the cores the process may use, at least one; a search that finds every slot taken is not made, the level answers as its heuristics do, and nothing waits).
- `BAYLEE_FORESIGHT_WALL_MS` (`100..=60000`, default `3000`: a search still running after this much wall time is given up, the level's own answer is given and the engine logs a warning).
- `BAYLEE_FORESIGHT_SLOTS` (the slots' directory, from the agent; unset or not there = no search, said in the log, and the engine plays on; one that is not a directory, not the engine's user's own, or not `0700` (`mode & 0o077` set) refuses launch; slot files are made `0600` and never opened through a symbolic link).

A game's end logs `house searches` (asked, searched, replaced, refused, busy, walled, the slowest in ms, the most work one search spent) at `info`; each searched answer is a `debug` line of `baylee_gamehost` (`house search`, its µs and work).

## Central integration fixtures (`cargo dev central integration`)

Held synthetic demos (`BAYLEE_CENTRAL_DEMO=1`) require a freshly generated,
per-run `BAYLEE_CENTRAL_DEMO_PASSWORD` from their owning process. Pass it only
through the child environment; never write it to readiness files, logs or command
arguments. Ordinary fresh-account checks generate their own password using OS
randomness and keep it in process memory for subsequent authenticated checks.

The Central integration fixture optionally reads `BAYLEE_CENTRAL_TOWER_EVIDENCE`,
an absolute path to a complete, private `challenge tower` evidence directory for
the current week. It then verifies all-node staging/retry and five real Tower
duels without regenerating the graph. This is test-only input; services never
read it. Build the matching `target/debug/challenge` executable first, or select
it explicitly with `BAYLEE_CHALLENGE_BINARY`. The launcher resolves its absolute
path before starting the database and passes it only to the fixture. The owner
and cleanup rules are unchanged (`../tower.md`).

## Engine, card and harness tests (`baylee-engine`, `baylee-card-tests-*`, `baylee-gamehost`)

- `BAYLEE_TEST_RULES_REVISION` (default 0): the rules revision of every test game whose test names none (`engine/testkit/revision.rs`), and of the games `baylee-gamehost`'s harness plays with the acceptance decks. The sweep over the whole pool (`every_implemented_card_survives_a_game_*`) plays the newest revision and 0 unless this names one. A new table plays the current revision, so a change behind `COMPAT(rules_revision N)` is tested only where a test names the revision or the suites run a second time with it: `BAYLEE_TEST_RULES_REVISION=6 cargo test --no-fail-fast -p baylee-engine --lib -p 'baylee-card-tests-*'`, and `BAYLEE_TEST_RULES_REVISION=6 cargo test --no-fail-fast -p baylee-gamehost --lib harness`. A value that is no revision fails the tests. A test about an older revision names it (`bench_at`, `Duel::house_rules`).

## House AI tests (`baylee-gamehost`)

- `BAYLEE_REFERENCE_RERECORD` (set: `reference_profile`'s test plays the frozen `sharp-2026-11` tables and writes their answers to its fixture instead of checking them; only in a commit of its own that says why the reference had to move, `docs/house-ai.md` §"The frozen reference").

## Client (`baylee-client`)

- `BAYLEE_E2E_RANKED_FIXTURE=1` enables the renderer-only private ranked examples in a passive `dev-control` harness. The fixture paints a synthetic queue and promotion without installing credentials or a game host.
- With that fixture, `BAYLEE_E2E_RANKED_RESULT=1` pairs an offline concession with synthetic player and deck Elo for the result and lobby visual tests. The client requires the loopback dummy gateway and an offline seat without an account.
- `BAYLEE_PREVIEW_DICE=1` enables **Roll dice** at a local table in a native `dev-control` client. The preview is off by default and absent from shipped builds. It skips replays and spectators. Its fixed outcomes use no game randomness, trigger no upkeep action and leave the engine decision untouched.
- `BAYLEE_E2E_DICE_SOUND=1` lets the [dice test](e2e.md#upkeep-dice-preview) play game effects with the music muted. Only that test sets `BAYLEE_DEV_SOUND=1` for its own client. By default the test is silent.
- `BAYLEE_E2E_VIDEO=1` records the elimination and lobby return in the offline log assistant test and the first four throws in the dice test. The native recorder saves silent MP4 clips beside the test screenshots. The optional value `dice-study` slows these throws to one eighth speed for sampling.
- `BAYLEE_E2E_COSMETICS` names an absolute directory outside the checkout containing `Sleeve.webp` and `Spielmatte.webp` for the [optional motion test](e2e.md#multiplayer-and-visual-checks). Only the passive, offline desktop `dev-control` fixture reads these files. The harness protocol cannot supply a path.
- `BAYLEE_E2E_VISTA_FETCH=1` explicitly allows the passive offline desktop test client to download the public signed media inventory and vista clips into its isolated cache. By default the offline harness can read cached clips but never requests them.
- `BAYLEE_MEDIA_SIGNING_KEY` is an Actions secret restricted to the signing step in the main-only `media` environment. No server, app build, test runner or deployment job needs it. See [publishing media](media.md).
- `BAYLEE_E2E_SIZES=report` lets [`touch_sizes`](e2e.md) pass with controls that take less than a finger, are drawn too high, or have letters under 11 on a phone; it writes the same `too-small.txt` beside its pictures.
  `BAYLEE_E2E_SIZES=mouse` photographs the same places at the desktop sizes
  under a mouse and measures nothing: pictures to compare with another client.
- `BAYLEE_E2E_UHD` adds a 3840 × 2160 screenshot to that test when set. Use only on a display that fits the full window at scale 1.
- `BAYLEE_E2E_POSTERS_ONLY` selects layout screenshots for still artwork before animation. This run omits video capture and motion assertions.
- `BAYLEE_E2E_CHALLENGES_LATENCY_MS` (default `150`) is how long that fixture session takes to answer a Daily or Weekly page's request (`docs/client-lobby.md` §"Global Daily and Weekly challenges"): raise it to see what a page shows while an answer is out.

- `BAYLEE_GATEWAY` + `BAYLEE_GAME`, `BAYLEE_SEAT_TOKEN`, optional `BAYLEE_SEAT`; a browser is handed none (its page may name a gateway with `?gateway=` and a website with `?website=`, only when it came off this machine).
- `BAYLEE_CENTRAL_DEV_ENDPOINT` (local desktop debug and `dev-control` builds only; ignored in shipped release builds): numeric loopback `http://127.0.0.1:<port>` Central native endpoint (`Endpoint::development`; remote hosts or invalid URLs refuse sign-in instead of falling back to live). `BAYLEE_CENTRAL_WEB_ORIGIN` (same build scope): numeric loopback `http://127.0.0.1:<port>` origin for the front door's website and create-account links (defaults to `http://127.0.0.1:28794` when `BAYLEE_CENTRAL_DEV_ENDPOINT` is `http://127.0.0.1:28790`).
- At build time `BAYLEE_FEEDBACK_PUBLIC_URL` (`option_env!`) names the feedback service (the offline count); `feedback_url` in the settings file overrides it (`""` = off). `BAYLEE_REPORT_PUBLIC_URL` names where a client signed in nowhere sends reports (the official gateway's `POST /client/reports`), `report_url` in the settings file overrides it (`""` = off, and `feedback_url = ""` without a `report_url` is off too, as before there was one); without either, that service; none of them = such a client sends nothing. A `LocalHost` game is recorded and the last 20 kept in `records/` beside the settings (native); a report carries one only when ticked for that report, never remembered.

## Seat bridge (`baylee-seat`)

`docs/llm-seat.md`.

- `BAYLEE_SEAT_CONFIG` (the settings file: model profiles and daily/monthly caps; `--config` wins; unset = `llm-seat.json` in the client's config directory; a named file must exist, none at all = no caps, as before).
- The ranked runner (`baylee-seat ranked`, `docs/llm-seat.md` §"The ranked runner") reads its AI runner token from no variable: `--token-file <path>` (its first line, `bat_…`; under systemd `LoadCredential=runner-token:<file>` and `--token-file ${CREDENTIALS_DIRECTORY}/runner-token`, which the unit expands) or the credential store entry `--token-key <name>` (`{name}@{central host}`, kept with `baylee-seat key set --key-env <name> --host <central>`). Its state is the directories it is given (`--state /var/lib/baylee-ai/<account>/`: `decks/`, `transcripts/`, later `llm-spend.json`). Its reports go to Central only where its unit names the official gateway, `--reports-to https://gateway.baylee.app` (a flag, no variable, no default; no credential: the gateway's direct route takes none, and `BAYLEE_DIRECT_REPORT_KEY` stays the gateway's): then `--state` also holds `report-device` (the account's random device id), `reports-outbox/` (reports waiting to be sent, kept until Central filed them) and `reports-refused/` (reports the gateway refused, each with its answer); without it they stay in the reports file (`docs/llm-seat.md` §"The ranked runner", Reports).

Keys only from the variable a profile names (`key_env`) or the OS credential store (`baylee-seat key set|status|delete`, service `baylee-seat`, account `{key_env}@{host}`; `BAYLEE_KEY_STORE=off` disables), never in the file (refused); tests use `MemoryKeys` or `BAYLEE_KEY_STORE=off`, never the real store. Under a file each game reserves in `llm-spend.json` beside it (`--ledger`) before it sits down and settles after; a killed bridge's reservation counts in full. Tests pass temp paths, never the real config directory. A host's client starts it with `--tethered --chair-ticket`, the chair ticket the first stdin line (never argv, env or a log); it says ready only after `Mind::check` (the cheapest provider call). Lines on paths that can outlive their reader go through `client_core::say!`/`say_err!`, never `println!`. `--mind cli:<tool>` and `provider: cli` are refused (an agent CLI is never started; it pairs over MCP instead, `docs/llm-seat.md` §"An agent over MCP"). Tests reach no real model.

## macOS CI runner (`baylee-macos-runner`)

`docs/releasing.md` §"The macOS runner". Read by `serve`, `batch` and
`prepare`; all four are optional and exist for testing the runner elsewhere.

- `BAYLEE_RUNNER_REPO`: the repository it serves (default `AceVik/baylee`).
- `BAYLEE_RUNNER_IMAGE`: the local Tart image each job clones (default `baylee-runner`).
- `BAYLEE_RUNNER_BASE`: the upstream image `prepare` clones (default: `Settings::base`, pinned by digest).
- `BAYLEE_CARGO_LOCK`: the lock command it holds while jobs are queued (default `~/.baylee-locks/with-cargo-lock.sh`).

The fine-grained token is never a variable: it is read from the login
keychain (service `baylee-macos-runner`) and handed to each `gh` child alone.

## Server deploy (`baylee-deploy`) and the server package (`baylee-server-package`)

Read from the environment first, then from `/etc/baylee/deploy.env` (root's,
readable by the deploy user, no secrets; `docs/deploy-hooks.md`):

- `BAYLEE_DEPLOY_FROM`: `source` (default) builds a tag on the server;
  `release` takes the tag's signed server package, verified against
  `/etc/baylee/server-release-keys` (`docs/deploy-hooks.md` §"Release
  packages"). Any other value stops every deploy.
- `BAYLEE_DEPLOY_KEEP_GAMES=1`: keep running games across a deploy (above,
  and `docs/deploy-hooks.md` §"Keeping games across a deploy").
- `BAYLEE_DEPLOY_TOWER_ENGINE`: the Tower cohort's pinned engine (above).
- `BAYLEE_DEPLOY_ROOM_GRACE` (the environment only, not `deploy.env`):
  minutes a waiting room alone may hold a deploy (60).

`BAYLEE_DEPLOY_ROOT`, `BAYLEE_DEPLOY_ETC` and, only with them,
`BAYLEE_DEPLOY_HOOKS_BIN`, `BAYLEE_DEPLOY_TRUSTED_UID`,
`BAYLEE_DEPLOY_INFO_TRIES` and `BAYLEE_DEPLOY_TOWER_HEALTH` move the deploy
into a scratch tree for its tests; a server leaves them unset. `CARGO`,
`RUSTC`, `RUSTUP`, `NPM` and `TRUNK` name the tools a build here uses.

`baylee-server-package` (`docs/releasing.md` §"The server package") reads
`BAYLEE_SERVER_SIGNING_KEY` in `sign` only: base64 of the 32-byte Ed25519
seed, one a line where a release is signed with more than one key
(`docs/releasing.md` §"Rotating the server key"), the secret of the
`server-release` environment, never printed.
`part` reads `CARGO`, `RUSTC`, `RUSTUP`, `TRUNK` and `NPM` (default: the ones
on `PATH`); `pack` (and `build`, which runs every part, then `pack`) reads
`GITHUB_RUN_ID` for the manifest.

## Builds and the local gate (`baylee-build`, `cargo dev`)

- `BAYLEE_BUILD_STAMP`: `none` builds a debug profile, or the profile `ci-release` (CI's optimized tests, never shipped), without its stamp (commit, branch, build number and date say `unknown` or `0`), so that a commit is no reason to compile `baylee-build` and everything above it again. `cargo dev gate` sets it for its test step (`target/gate`), CI's `test` and `test-release` jobs for theirs; every other release profile (`release`, `dist`, `package-check`) ignores it. Anything else, or unset: the build says what it is.
- `BAYLEE_ACCOUNT_LOCAL`: set, a build of the browser client gets an account's worker that takes the address of a Central on this machine from its page (`docs/dev/commands.md`, `cargo dev stack up --central … --page`). The program says so, and no release is made of it (`baylee_ops::webclient`).
- `BAYLEE_BROWSER`: the Chrome or Chromium `cargo dev account-page` starts, headless and with a profile of its own (`--browser`); unset, one found on the path or in `/Applications`. The command hands its test the built page as `BAYLEE_ACCOUNT_PAGE`.
- `BAYLEE_SCCACHE`: `0` keeps `cargo dev gate`, `gate features` and `land` from compiling through sccache where it is installed.
- `BAYLEE_GATE_ALL`: set, `cargo dev gate` and `cargo dev land` run every test, also the slow ones left out while their crate is untouched (`--all`).
- `BAYLEE_PG_BIN`: optional directory containing `initdb`, `pg_ctl`, `psql` and `pg_isready` for `cargo dev stack` when PostgreSQL 18 is neither in a standard prefix nor on `PATH`.
- `BAYLEE_FIXTURE_POSTGRES`: the PostgreSQL 18 that `cargo dev central gate` and `cargo dev central integration` own for a run: `docker` (the pinned image in a container, bounded in memory and data), `native` (a cluster of this machine's PostgreSQL 18, as `cargo dev stack gate` runs it: a fresh private directory under the temporary directory, a free loopback port, removed at the end; found as `BAYLEE_PG_BIN` says). Unset: Docker where its daemon answers, else native, so a machine without Docker (the owner's laptop) runs them too. Anything else is refused.
