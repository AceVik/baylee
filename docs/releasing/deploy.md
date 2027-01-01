# Deploying a release

[Documentation](../README.md) › [Releasing](../releasing.md)

**What this is.** The steps between finding a release and admitting
players on it. **For** operators using `baylee-deploy`.

**In short.** Stage the programs, check which games can survive a
restart, then switch. Keep a matching browser client available.
For a standalone gateway see the [operator guide](../guide/gateway.md).

## Server deploys

The server deploys itself: a timer runs `baylee-deploy watch` every minute
(crate baylee-ops, run by `scripts/server/baylee-deploy.service` and `.timer`), stages the newest
`v*` tag the first time it sees one (built there, or with
`BAYLEE_DEPLOY_FROM=release` from the tag's signed server package,
[server package](server.md)), holds admission while the owner agent
keeps playing, and replaces the agent, engine and gateway only after no game
of this machine is running;
`BAYLEE_DEPLOY_HOST=user@host cargo dev deploy [--force]` does the same for a
commit by hand (the repository names no server; the host is the operator's).
A staging machine takes a commit built and signed elsewhere, out of a folder
(`baylee-deploy stage <rev> --from <dir>`, [staging](../staging.md)).
`crates/baylee-ops/src/deploy/mod.rs` describes the two halves. With
`BAYLEE_DEPLOY_KEEP_GAMES=1` it replaces them while games run, as long as every
one is kept across the restart, and keeps the engine builds they play on
(`docs/release/deploy-hooks.md` §"Keeping games across a deploy", off unless
set).

An operator can run local programs at three fixed points of that deploy
(`prepare`, `before-switch`, `after-switch`) to keep another service on the
same machine in lockstep, and can require release tags to be signed by a key
of their choosing: `docs/release/deploy-hooks.md` is the contract, including
the admission hold (`BAYLEE_ADMISSION_HOLD`) every graceful deploy requires,
the wider drain of every agent's games when hooks run, and the dispatcher's
exit codes. A missing or unverified hold leaves the owner running and the
release staged. `--force` explicitly skips the drain and may end games.
When upgrading an installation whose deployer still stops the owner during
staging, install the corrected ops commands before invoking a deploy, or
hold admission and drain manually first. An old running deployer cannot
acquire the corrected ordering merely by building the new release.

The reboot timer uses the same admission setting. It keeps the owner alive
through the drain, verifies a fresh held-admission health response before
rebooting, and releases only its own hold when the night window closes.
An existing hold from another operation is never adopted or removed.
It also waits while a backup runs. The separate backup service holds
`/run/baylee-backup/run.lock` on each run.
`baylee-reboot` takes that lock before it holds admission and keeps it
until it has asked for the reboot (`BAYLEE_REBOOT_BACKUP_LOCK` moves the
path for the reboot's tests only). That service also brings a deploy hook,
`50-baylee-backup` (`docs/release/deploy-hooks.md`), that takes a
`vor-deploy` snapshot in `before-switch`: with it installed, a deploy does
not switch without one.

### When a release changes the page's site block

Baylee's own page is served by a block an operator installs, and the run that deploys a
release then holds the page to that release's block (`docs/central-login.md` §"Baylee's
own page"). So the block is installed while the release waits staged, before the switch.
See whether it changed with
`git diff <deployed>..<staged> -- scripts/server/play-app.caddy`, then as root, from the
staged release's checkout:

1. `install -m644 scripts/server/play-app.caddy /etc/caddy/sites/play-app.caddy`
   (on staging, install what `cargo tools web block --staging` prints under that name)
2. `caddy validate --config /etc/caddy/Caddyfile`
3. `systemctl reload caddy`

An hourly check that falls between this and the switch still asks for the running
release's block: it fails that one run and says that the block is another release's. So
write a change to the block such that the page of the release before runs under it too.
The gateway's copy of the page has a block of its own (`play.caddy`), which the deployer
does not check: install that one in the same step.

On staging `/etc/baylee/deploy.env` says `DEPLOYMENT=staging`. The deployer then asks
for staging's page and holds it to staging's addresses.

### Orders from the game client

An administrator can start the gateway or its agent anew, and start a backup,
from the game client. A gateway that brings its own parts does the first two
by itself. On a server under systemd a small program does it, because the
gateway faces the internet and starts none: `baylee-orders`
(`crates/baylee-ops/src/orders.rs`), installed into `/usr/local/sbin` by every
deploy, as `baylee-reboot` is. It does nothing until its units are there:

```bash
cd /opt/baylee/src/scripts/server
sudo install -m644 baylee-orders.path baylee-orders.service \
  baylee-orders-state.timer baylee-orders-state.service /etc/systemd/system/
sudo install -m644 baylee-orders.conf /etc/tmpfiles.d/     # put the gateway's user for <user>
sudo systemd-tmpfiles --create /etc/tmpfiles.d/baylee-orders.conf
sudo systemctl daemon-reload
sudo systemctl enable --now baylee-orders.path baylee-orders-state.timer
```

Then `BAYLEE_HOST_ORDERS=/run/baylee-orders` and `BAYLEE_ADMIN_ORDERS=all` in
`gateway.env`, and the gateway's unit has to let it write to
`/run/baylee-orders/in`. The helper's own unit may write the admission hold to
`/run` and `/var/lib/baylee-deploy`; for a `BAYLEE_ADMISSION_HOLD` anywhere else add
its directory to `ReadWritePaths=` there. To take it away again: `systemctl disable --now
baylee-orders.path baylee-orders-state.timer` and take `BAYLEE_HOST_ORDERS` out;
the page then says that nobody here does it.

The gateway writes one order into `/run/baylee-orders/in`, where only it can
write, and reads the answer in `/run/baylee-orders/out`, where only root can. An
order is one of three words. The helper checks it all again, since the gateway
may be what was taken over:

- it takes only a small regular file of the user whose directory it lies in,
  opened without following a link, and removes whatever else lies there;
- it makes at most six restarts and three backups an hour, counted in
  `/var/lib/baylee-orders`, which only root reads;
- it waits for nothing. While a deploy or a backup is at work it says no. It
  restarts by `baylee-reboot`'s rules: under an admission hold of its own, with
  no table waiting, and with no game running or every one kept
  (`BAYLEE_DEPLOY_KEEP_GAMES=1`, `docs/release/deploy-hooks.md`). To restart a
  busy gateway, an administrator plans a maintenance first;
- it stops the gateway before the agent, so that the games are stored before
  their engines go, and opens admission again when the gateway answers. Where it
  is cut off, `ExecStopPost=` does that.

A backup is a systemd service of the server's own, started as its timer starts
it. It is `baylee-backup.service`; another one is named by root in
`/etc/baylee/orders.env`, a file only root may write to:

```bash
BAYLEE_ORDERS_BACKUP_UNIT=baylee-backup-<name>.service   # letters a to z
```

No order can name one, and a name of another form starts nothing. Such a service
is `Type=oneshot`, runs `pg_dump` (or whatever makes the backup) and ends with an
error where that failed: how its last run ended is what the page shows. The
gateway cannot ask systemd, so `baylee-orders-state.timer` has the helper write it
down once a minute, in `/run/baylee-orders/out/backup.json`: whether there is such
a service, since when it runs, and when it last ended, ended well and how long it
took. It is remembered in `/var/lib/baylee-orders`, because systemd forgets it
when the machine restarts. Without such a service the page says so.

Updates are only shown: a release comes to a server by its
signed package and `baylee-deploy`.

### Clients between the gateway and their own update

The gateway may be live before the client's packages are published. Its
clients learn the new version as they connect again and look for theirs until
it is there, within a quarter of an hour for the first two hours and half an
hour after that (`docs/client/update.md` §"Updating"). So nothing has to be announced or
pressed, and the order stays free. A platform whose package joins the release
later (Android's) is waited for in the same way, for a day after the release.
A release that takes longer than a day is found by the hourly look.

### Where the gateway listens

The gateway binds `127.0.0.1:28766` unless `/etc/baylee/gateway.env` names
another address (`BAYLEE_BIND`, [environment](../dev/environment.md)).
The standard deployment uses loopback or a Unix socket.

- Caddy proxies the public name to `127.0.0.1:28766`
  (`scripts/server/play.caddy`, `scripts/server/site.caddy`).
- The agent and its engines dial `BAYLEE_UNIX_SOCKET`
  (`/run/baylee/gateway.sock`); a seat agent's bridges dial
  `http://127.0.0.1:28766` (`scripts/server/baylee-seathost@.service`).
- `baylee-deploy` reads `/health` and `/info` at `http://127.0.0.1:28766`
  (`crates/baylee-ops/src/gateway.rs`), and the feedback service reaches the
  admin console on its own loopback port (`BAYLEE_ADMIN_BIND`).

A server where something else dials the gateway's TCP port from another
machine (an agent elsewhere without a proxy in between, for instance) sets
`BAYLEE_BIND=0.0.0.0`, or that one interface's address, in `gateway.env`
before the release that brings this default is deployed, and keeps the port
closed to everybody else in its firewall.

The gateway's unit starts it with no argument, as `baylee-feedback.service`
and `baylee-seathost@.service` start theirs: an argument it does not take
now stops it with exit status 2 and the usage, where it was once ignored, and
`--help` prints the usage and exits 0. Neither reads a setting or binds a
port.

### The house's search

The engine runner sets the host's [search limits](../house-ai/search.md#foresight-at-a-host).
Check the [environment reference](../dev/environment.md) before tuning a machine.
Record the number of skipped searches alongside time per answer so a
faster result does not hide a change in playing strength.
