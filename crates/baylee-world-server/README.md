# Operating a zone worker

The worker opens one outbound WebSocket to the gateway. A home host needs
outbound connectivity only. Run a trusted worker under a dedicated service
account. Keep database access and the realm's credential on the authority.
For local development the [stack](../../docs/dev/commands.md) manages the
processes together.

| Environment | Meaning |
| --- | --- |
| `BAYLEE_WORLD_GATEWAY` | Gateway origin. The local default is `ws://127.0.0.1:28766`. Use `wss://` for remote hosting. |
| `BAYLEE_WORLD_TOKEN` | Worker credential matching the gateway. Supply 32–512 printable ASCII bytes without spaces through the process environment. |
| `BAYLEE_WORLD_CAPACITY` | Maximum simultaneous regions, 1–8. Leave unset for the default of 8 so one worker can cover the entire starter pack during failover. |
| `BAYLEE_WORLD_CONTENT` | Optional [content package](../baylee-world-engine/README.md). Defaults to the embedded regions. |
| `BAYLEE_WORLD_LOG` | `error`, `warn`, `info` (default), `debug` for admissions and invalid destinations, or `trace` for per-frame counts. |

Use the gateway origin alone. The worker adds the versioned
`/world/worker` route and the bearer header during the upgrade. Plain
WebSockets are accepted only on numeric loopback. Keep the token out of
files, URLs, command arguments and logs. A worker shares a trust boundary
with other hosts holding that credential.

Run `baylee-world-server --check-content` first and compare the SHA-256
digest against the realm's copy. Start the service with
`baylee-world-server`. A connected worker waits for the realm to assign
whole regions. Each assignment starts with an empty roster. Only a
checkpoint from the current assignment admits a player. The worker
reports position changes and has no access to accounts, decks or saves.

## Diagnosing lost assignments

* The gateway and realm must both be online. A temporary outage triggers
  a reconnect after 1 second, doubling to a maximum of 30 seconds. A stable
  connection resets the delay.
* A heartbeat goes out every 2 seconds. After 8 seconds without a realm
  message the worker drops its assignments. WebSocket pings alone cannot
  keep them alive. On reconnect the realm restores its latest checkpoints.
  Unfinished walks and patrol progress are transient.
* HTTP 400, 401, 403 or 426 during admission stops the worker. Check the
  gateway origin, worker credential and protocol compatibility before
  restarting. Errors omit payloads and transport headers.
* An online worker with no assignments may be spare capacity. Check the
  realm logs for content mismatch or another active host. Stop a worker
  with Ctrl+C or, on Unix, SIGTERM.

Run `cargo test -p baylee-world-engine -p baylee-world-server` for content,
movement, fencing and loopback transport coverage. The process test drops
a live socket during a walk and checks recovery on a fresh generation.
