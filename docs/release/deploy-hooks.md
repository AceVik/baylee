# Deploy hooks

[Documentation](../README.md) › Releases

**What this is.** How to run a local program during a server deployment.
**For** operators updating another service alongside Baylee.

**In short.** `baylee-deploy` has three places to attach a command. All
three are optional. Pick the point where the other service needs to change
and decide what a failed command should mean for the deployment.

## The contract

```text
/etc/baylee/deploy-hooks.d/<hook> PHASE FULL_TARGET_COMMIT
PHASE = prepare | before-switch | after-switch
```

- **Arguments.** Exactly two: the phase and the full 40-character lowercase
  commit id being deployed. Nothing else, ever: no token, no path, no option.
- **Environment.** Cleared, then `PATH=/usr/sbin:/usr/bin:/sbin:/bin` and
  `LANG=C.UTF-8`, nothing more. A hook that needs a setting reads it from a
  root-owned file of its own.
- **Working directory** `/`; **standard input** `/dev/null`; **umask** `022`.
- **User.** root.
- **Output.** Standard output and standard error go to
  `/var/log/baylee/deploy-hooks.log` (root, `0600`; the directory is made
  `0750` if missing), with a stamped line before and after each hook. They
  never reach the deployer's log or the journal: the deployer says only the
  phase, a hook's place ("hook 2 of 3") and its exit status. Rotate the file
  with logrotate if your hooks are chatty.
- **Order.** Every hook runs once per phase, one at a time, in byte order of
  the file names (the C locale's order: `10-a`, `20-b`, `9-c`, `Z-x`).
  A hook's place is its index in that order.
- **Names.** Only names matching `^[A-Za-z0-9][A-Za-z0-9_-]*$` run. Every
  other entry is ignored: dotfiles, `name~`, `name.bak`, `name.dpkg-old`,
  `name.dpkg-new`, anything with a dot or a space.
- **No hooks.** A missing `/etc/baylee/deploy-hooks.d`, or one with no name
  matching the pattern, means no hooks: the deploy is the one described in
  `baylee-deploy` (crate baylee-ops) without this page.

### What a hook must be

The dispatcher checks all of it before it runs anything, and a phase in which
one check fails runs **nothing** and refuses the deploy (exit 77). A file that
matches the name pattern is never skipped silently.

- `/`, `/etc`, `/etc/baylee` and `/etc/baylee/deploy-hooks.d` are
  directories owned by root and not writable by group or others. None of them
  may be a symbolic link (the walk is `openat` with
  `O_DIRECTORY | O_NOFOLLOW`, one directory below the other).
- Each hook is a regular file (not a link, directory, FIFO or device), owned
  by root, not writable by group or others, executable by its owner.
- A script's interpreter (its `#!` line) is an absolute path, and it and
  every directory above it (after resolving links such as `/bin` →
  `/usr/bin`) are root's and not group/other-writable. So is every directory
  of the hooks' `PATH`.
- The hook is opened once with `O_NOFOLLOW`, checked with `fstat` on that
  open file, and that same file is executed (`/proc/self/fd/N`). Replacing
  the file after the check changes nothing about what runs.

Set it up as root:

```sh
install -d -o root -g root -m 0755 /etc/baylee/deploy-hooks.d
install -o root -g root -m 0755 ./10-example /etc/baylee/deploy-hooks.d/10-example
```

## The phases

| phase | when | what is guaranteed |
| --- | --- | --- |
| `prepare` | the target is resolved to its full commit and built, or its release package fetched and verified (§"Release packages"); nothing has been staged, stopped or installed | the old system runs untouched and keeps admitting games |
| `before-switch` | admission is held, the agent is stopped, and **no game is running on any agent** (unless the deploy was forced); a deploy that keeps games (§"Keeping games across a deploy") has stopped the gateway too, with every running game stored | the old gateway still runs (keeping games: is stopped, and starts again if the hook stops the deploy); the new seat bridge, gateway and browser client are not installed yet |
| `after-switch` | the new gateway answers `/info` with the target commit and `dirty: false`; where `baylee-tower.service` is installed, the Tower has been switched to the target too, or said why not (`docs/play/tower-operations.md` §"Production on one server", step 9) | admission is still held; the agent and the seat agents have not started; nothing is recorded as deployed |

After `after-switch` passes, the hold comes down, the agent starts, every
`baylee-seathost@*` instance is restarted, and the target is recorded as
deployed. Each phase may run more than once for one target (see
§"Retries and recovery"), so a hook must be safe to run again.

A hook says:

| exit | meaning | what the deploy does |
| --- | --- | --- |
| `0` | done | the next hook, then the deploy goes on |
| `75` (`EX_TEMPFAIL`) | not ready yet | stops this run; the next timer run (every minute) asks the same phase again for the same target. At `prepare` nothing has changed; later the hold stays up |
| anything else, a signal, or the phase's time running out | failed | stops; the next timer run does **not** retry. `baylee-deploy finish` by hand runs `prepare` again and continues |

The hooks after a hook that did not exit 0 do not run in that phase.

### Time

All hooks of a phase together have **15 minutes** for `prepare`,
**180 seconds** for `before-switch` and **120 seconds** for `after-switch`.
`prepare` is where to fetch and verify; the other two run while no game can
start. Each hook runs in its own process group. Past the budget the whole
group gets `SIGTERM`, five seconds later `SIGKILL`, and the phase has failed.
Whatever a hook leaves running in its group when it exits is killed too, so a
hook that needs something to keep running starts it as a systemd unit, not in
the background. A process that leaves the group (`setsid`) is not tracked.

## The dispatcher's exit codes

`/usr/local/lib/baylee/run-deploy-hooks` (crate `baylee-deploy-hooks`):

| exit | meaning |
| --- | --- |
| `0` | every hook exited 0, or there are none |
| `1` | a hook exited non-zero (not 75), was killed by a signal, or ran out of time |
| `64` | the arguments were not a phase and a full lowercase commit; nothing ran |
| `70` | the dispatcher could not do its job (the log, starting a hook); nothing more ran |
| `75` | a hook said not ready |
| `77` | refused: a check above failed, or it is not running as root; nothing ran |

The deployer treats `75` as "not ready" and every other non-zero status as a
failure, and logs `deploy hooks: <phase> for <commit> passed | is not ready |
failed (status N)`. The binary reads no environment and has no option or test
switch; its tests build a scratch layout through the library instead.

## Holding admission, and the drain

`before-switch` may stop something a running game needs: a bridge of a
hosted seat, or a service an engine elsewhere talks to. `/health`'s
`games.local_running` counts only this machine's agent, so with hooks the
deploy waits for **every** running game (`games.running`), and keeps new ones
from starting on any agent while it waits:

- In `/etc/baylee/gateway.env`, set `BAYLEE_ADMISSION_HOLD` to a path root
  owns and the gateway's user can read, for example
  `/var/lib/baylee-deploy/admission-hold`, and restart the gateway once.
  While that file exists the gateway starts no game from any agent (`503` to a
  new game, a room's start and a rematch; running games go on), and
  `/health` says `"admission": "held"` (`docs/protocol/hosting.md` §"Holding
  admission during a deploy"). Not under a `RuntimeDirectory` the gateway's
  unit removes: the hold has to survive the gateway's restart.
- The deploy reads the path from `gateway.env`, checks before `prepare` that
  the running gateway reports `admission` at all, puts the file up (as root,
  `0644`) right after `prepare`, keeps the owner agent alive, and checks that
  `/health` then says `held` before it counts games. It takes the file down
  only after `after-switch` passed. Only after games have drained does it
  stop and replace the owner, before calling `before-switch`. Stopping an
  owner ends its games; systemd's `KillMode` cannot preserve them.
- Without the setting, or with a gateway too old to report `admission`, a
  deploy with hooks refuses before `prepare` and changes nothing.
- `--force` skips the wait for games (it ends them, as without hooks); it
  never skips a hook, and a failed hook stops a forced deploy too.
- Rooms that are only waiting block for at most `BAYLEE_DEPLOY_ROOM_GRACE`
  minutes, as without hooks; while the hold is up none of them can start.

Without hooks, graceful deployment also requires a configured, verified
admission hold. It waits for local games rather than all agents' games and
keeps the owner alive until that drain completes. A missing or mismatched
hold leaves the release staged and never stops the owner. Agent, engine and
maintenance binaries come from that staged release, even if another build
has since changed `target/release`. Old incomplete stages must be rebuilt.

The hold is one gateway's: every agent's games pass through it. Another
gateway on another machine is not held by this file.

Replay jobs (`docs/protocol/replays.md` §"Replays") are no games: the drain
does not wait for them, so a deploy that replaces the engine binary can end
a projection in flight, and that request is answered `502` (a client retries
once). The hold refuses new jobs as it refuses new games (`503`).

## Keeping games across a deploy

Off unless set (`crates/baylee-ops/src/deploy/keep.rs`,
`docs/history/2026-12-30-proposals/games-survive-restarts.md`). A gateway that stops stores every
running game's record and keeps the game in its database, and started again
resumes each on the engine build that began it. With `BAYLEE_DEPLOY_KEEP_GAMES=1`
in `/etc/baylee/deploy.env`, and an agent unit that reads
`/etc/baylee/agent-engines.env` (`EnvironmentFile=-/etc/baylee/agent-engines.env`;
the deploy asks `systemctl show baylee-agent` and keeps no game without it), a
deploy does not wait for running games while every one is kept:

- **When.** `/health` counts every running game, on any agent, as kept
  (`games.kept` equals `games.running`), none with a seat bridge
  (`games.bridged`, since bridges are replaced with the release and speak its
  protocol), each on the deployed build or one still kept in
  `/opt/baylee/engines/<rev>/`, each an ancestor of the release (a rollback
  keeps nothing: the older agent would refuse a newer engine and start none),
  and the current build and the kept ones fit the agent's sixteen engines.
  A ranked duel this gateway plays alone counts as kept since 0.6.0, once its
  engine can resume it. One mirrored on two gateways counts while its other
  host is connected and goes on without this one meanwhile
  (`docs/protocol/ranked.md` §"An update and the ranked matches that run").
  Otherwise it waits as before and says why. Waiting
  rooms are not kept: they hold the deploy as before, for at most
  `BAYLEE_DEPLOY_ROOM_GRACE` minutes.
- **Order.** It copies the engines now installed to
  `/opt/baylee/engines/<deployed rev>/` when a game plays on them (the two
  standard ones: a Tower run is never kept, and an older Tower build beside
  the current one could be given a new run), checks the stage, stops the
  gateway first (so the games are stored before the agent's engines go), then
  the agent, installs the release, writes `agent-engines.env`
  (`BAYLEE_ENGINE_BINS`: this release's two siblings of `baylee-engine-server`,
  the Tower one replaced by the official cohort's pinned engine where
  `BAYLEE_DEPLOY_TOWER_ENGINE` in `deploy.env` names it, since this list
  overrides the agent's `tower-engine.conf` (`docs/play/tower-operations.md`
  §"Production on one server"), and every kept build's two), starts the gateway, which restores the
  games, and the agent, which resumes them. Once the switch passed it removes
  every kept build no game plays on.
- **With hooks.** `before-switch` runs with the gateway and the agent stopped
  and the games stored, before anything is installed. A hook that stops the
  deploy (or answers `75`) has the old gateway and agent start again, and the
  games go on where they were; so does a failure while the agent is
  replaced. The release then waits for its games as without keeping, so the
  gateway is not stopped again every minute. After the switch nothing goes back: an
  `after-switch` that fails leaves the agent off as always, and the kept games
  wait for it `RESTORE_WAIT_SECS` (5 minutes) and then end. The wait is longer
  than `after-switch` may take, so a deploy that goes through starts the agent
  in time.
- **`baylee-reboot`** reads the same setting: while every running game is
  kept it does not wait for them, and stops the gateway before it reboots.
- `--force` keeps nothing it would not have kept: it ends what is running,
  as before.

## Retries and recovery

Where a deploy is stands in `/opt/baylee/state/transaction` (`target`,
`phase`, `failed`, `tag`), written beside and renamed over. `baylee-deploy
status` shows it.

- `prepare` not ready: the target stays pending, the next `watch` tries the
  same target again without a new release tag. A newer release replaces a
  target that has not got past `prepare`.
- Once anything has changed (`staged`, `draining`, `switching`, `switched`),
  only that target goes on; a newer release is noticed after it is done, and
  `baylee-deploy stage <other>` is refused.
- After a failure the timer only reports where the deploy stopped. Fix the
  cause and run `baylee-deploy finish` (or `stage <same>`): it runs `prepare`
  again, waits for games again (the hold is still up, so there are none), and
  runs `before-switch`, the switch and `after-switch`.
- A run that died past the gateway's restart starts again from `prepare` on
  the next timer run.
- A failed `after-switch` leaves the new gateway up with admission held, the
  agent and seat agents off, and nothing recorded as deployed. Nothing is
  rolled back: no database of Baylee's is touched by a deploy.
- Removing every hook while a deploy is under way: the next deploy that goes
  through without hooks takes the hold down and forgets the transaction.

## Installing

1. Deploy a release that contains this once **without** hooks. That deploy
   installs the dispatcher root-owned `0755` at
   `/usr/local/lib/baylee/run-deploy-hooks` and, where `visudo -c` accepts it,
   `/etc/sudoers.d/baylee-deploy-hooks` from
   `scripts/server/baylee-deploy-hooks.sudoers`; every later deploy installs
   that release's dispatcher the same way after it went through. With hooks
   but no dispatcher, a deploy refuses at `prepare` and changes nothing.
2. Set `BAYLEE_ADMISSION_HOLD` in `gateway.env` and restart the gateway.
3. Add the hooks.

The deploy user calls the dispatcher with `sudo -n`. The sudoers rule allows
only that binary, only as root, only with a phase and a 40-hex lowercase
commit (`^(prepare|before-switch|after-switch) [0-9a-f]{40}$`, which needs
sudo 1.9.10 or newer), with `env_reset`, `!setenv` and a fixed
`secure_path`. Where sudo is older the file does not validate and is left
out; the dispatcher's own argument check (exit 64) is what stands then, and a
deploy user with a broader rule can still call it.

## Writing a hook

```sh
#!/bin/sh
# /etc/baylee/deploy-hooks.d/10-example (root:root 0755)
set -eu
phase=$1 commit=$2
case $phase in
    prepare)
        # Fetch and verify what this release needs; exit 75 to be asked
        # again in a minute, anything else non-zero to stop the deploy.
        ;;
    before-switch)
        # No game is running and none can start: stop what must stop.
        ;;
    after-switch)
        # The new gateway is up: start what has to run with it.
        ;;
esac
```

What the dispatcher cannot check is the operator's to keep:

- **Run nothing that a non-root user can write.** No script, binary,
  library, configuration or working directory under a home directory, `/tmp`,
  a deploy user's checkout (`/opt/baylee/src` belongs to the deploy user) or
  anything else writable by someone other than root. `PATH` is fixed for this
  reason.
- **Verify every artifact before installing it.** A private artifact is
  checked against a pinned checksum or a signature whose key or digest lives
  in a root-owned file, before it is used, in `prepare`. Install the result
  root-owned and not group/other-writable. Never `curl | sh`.
- **No secrets in arguments or the environment.** Read them from root-only
  files.
- **Be idempotent.** Every phase may run again for the same commit.
- **Use `75` for "not yet"** (an artifact for this commit is not published
  yet), not for errors.
- **Keep `before-switch` and `after-switch` short**; do the slow work in
  `prepare`.

### The gateways Baylee's own page may reach

A server that serves `play.baylee.app` writes its line of gateways anew with each
deploy, from Central's registry. Only an operator's program can: the printer is
Central's and reads Central's own document. As a hook:

```sh
#!/bin/sh
# /etc/baylee/deploy-hooks.d/40-page-gateways (root:root 0755)
# Most deploys have nothing to do with the page, so none waits for this: whatever
# fails here, the old line stays and the log says so.
[ "$1" = prepare ] || exit 0
line=$(/opt/baylee-central/bin/central-service --page-gateways-stdin \
    < /etc/baylee-central/migrate.json) &&
    printf '%s\n' "$line" |
    /opt/baylee/bin/baylee-deploy page-gateways /etc/caddy/baylee-page-gateways ||
    echo "the page keeps its old line of gateways: Central gave no better one" >&2
exit 0
```

Put in the paths of your Central, its program and the document `--migrate-stdin`
takes. `page-gateways` takes one line of gateways and nothing else, not an empty one
either, and replaces the file whole or not at all. Caddy reads it with each request
and needs no reload. Whether the page is then sent as it should be, the deployer asks
by itself (`docs/central-login.md` §"Baylee's own page").

## Signed release tags

`watch` deploys the newest `v*` tag, and `baylee-deploy stage <tag>` a named
one. Either can be required to carry a signature by a key the operator
allows:

- `/etc/baylee/release-signers`: an SSH allowed-signers file
  (`git config gpg.ssh.allowedSignersFile`), and/or
- `/etc/baylee/release-keyring.gpg`: an OpenPGP keyring (`gpg --export`).

Each must be root's, not a link and not group/other-writable, and so must
`/etc/baylee`. When one exists, a tag is deployed only if `git verify-tag`
accepts it against exactly those keys: git runs with an empty GnuPG home (or
one holding only that keyring) and with none of the deploy user's own git
settings. A refused tag is logged, not built, and not tried again every
minute (`last-release` moves on); once the keys are right, `baylee-deploy
stage <tag>` deploys it. With neither file, every tag is taken as before and
the log says it was not verified. A commit id given to `stage` by hand is the
operator's own choice and is not checked.

`baylee-deploy` and `baylee-reboot` (crate baylee-ops) read the gateway's
JSON themselves. Malformed or missing counts are "unknown" and continue to
block switching and rebooting.

## Release packages

From 0.4.2 the server may take the programs the release pipeline built and
signed instead of building a tag itself (owner, 16.12.2026; the pipeline's
side, the key and the trust this changes are `docs/releasing.md` §"The
server package"). One line in `/etc/baylee/deploy.env` chooses:

```sh
BAYLEE_DEPLOY_FROM=release   # the tag's signed server package
BAYLEE_DEPLOY_FROM=source    # build the tag here: the default, as before 0.4.2
```

Any other value stops every deploy until it is one of the two, so a typo
never decides it. `baylee-deploy status` says which (`from:`).

**The key.** `/etc/baylee/server-release-keys`: one base64 Ed25519 public
key a line, `#` lines and blank lines ignored (the repository's copy is
`scripts/server/server-release-keys`). It must be root's, not a link and
not group/other-writable, in an `/etc/baylee` that is the same, as
`release-signers` must be. Missing, loose or malformed, it refuses every
package before anything is downloaded: a server set to `release` takes
nothing unsigned.

```sh
install -o root -g root -m 0644 scripts/server/server-release-keys /etc/baylee/server-release-keys
```

**What a deploy of a tag does.** `watch` (or `stage <tag>`) resolves the tag
in `/opt/baylee/src` as before, verified against `release-signers` or
`release-keyring.gpg` where they exist, so with them both the owner's tag
key and the pipeline's key are needed. Then, before the checkout moves, it
downloads `baylee-server-<version>-x86_64-unknown-linux-gnu.manifest.json`,
its `.sig` and the `.tar.gz` from the package's own release, `server/<tag>`:
`https://github.com/AceVik/baylee/releases/download/server/<tag>/` (curl, HTTPS
only, also after redirects, each file size-bounded, written beside as
`.part` and renamed once whole) into `/opt/baylee/state/package/`, and
holds them, in this order (crate baylee-ops, `package.rs`):

1. the signature over the manifest's exact bytes, by a pinned key
   (`verify_strict`), before a byte of the manifest is read;
2. the manifest: its kind and schema, the repository, the tag, the version,
   the commit (equal to the one git says the tag names), the target, a
   glibc no newer than this machine's (`getconf GNU_LIBC_VERSION`) and
   every program this deployer installs;
3. the archive's size and SHA-256, before any of it is parsed;
4. every entry: a plain file the manifest names, once (a program at the
   top, a tree's file under `play/` or `feedback-web/`, no `..`, no link),
   written out as a new file and held to its size and SHA-256.

Then the programs are the stage's, as a build's were; the browser client
is staged from the package's `play/` and the feedback service's web UI
installed from its `feedback-web/`, so neither trunk, npm nor cargo runs on
the server. Everything else goes on unchanged: the catalog's preparation,
`prepare`, the hold, the drain, `before-switch`, the switch,
`after-switch`. The checkout still moves to the tag, for the hooks'
sudoers rule.

**Not yet.** No manifest on the release (`404`), a manifest without its
signature or archive yet, or a download that failed on the way: nothing
changes, the log says it waits, and the next run asks again. The release
`server/<tag>` is published whole (`gh release create` uploads to a
draft), as soon as the package is signed: built at the version commit since
0.4.2, it is signed minutes after the tag, whatever the client release is
doing, and [not changed
afterwards](../releasing/cut.md#a-published-release-stays-as-it-is).
A signature or archive that does not fit the manifest is fetched against
the manifest once more: gone or another, the release's files were being
replaced while they were read (GitHub allows it where a release is not
immutable), and that too is a wait, not a refusal.

**Refused.** Anything else that does not verify (a set that stays as it
was included) is logged once with its reason (`refusing the server package
of <tag>: …`), kept for `status` (`refused:`), and not tried again every
minute (`last-release` moves on);
with hooks the transaction stops at `package`, before `prepare`. Nothing is
built in its place. Once the cause is fixed, `baylee-deploy stage <tag>`
tries the package again; `baylee-deploy stage <tag> --from-source` builds
the tag here.

**Building by hand.** `--from-source`, or `stage` of a commit rather than a
tag (as `cargo dev deploy` does), builds here whatever the setting says, and
says so. Where a deploy's programs come from is decided where it starts and
kept in the stage (`staged/from`, `staged/tag`) and the transaction (`from=`,
`tag=`): a transaction stopped after `prepare`, or by a hook's `75`, is
staged again from its package, never rebuilt from its commit, and one that
was to take a package but lost its tag refuses.

**From a folder.** `baylee-deploy stage <rev> --from <dir>` takes the three
files from a folder on the machine, in either setting, for a tag or a commit,
and holds them to all of the above ([staging](../staging.md)). They are copied
into `/opt/baylee/state/package/kept/` first. The transaction keeps
`from=folder` and the manifest's SHA-256 (`manifest=`), so a deploy staged
again takes that copy and no other. A refusal is final until someone stages
again. While another deploy runs, the command ends with `75`.

**Going back.** `watch` never stages a tag older than the release deployed
last (`/opt/baylee/state/deployed-tag`), in either setting: a newer release
taken away, or an older one offered again, waits for an operator's
`baylee-deploy stage <tag>`. Going back by hand stays where it went:
`last-release`, the newest tag `watch` has seen, never moves below it, so
a `stage v0.4.2` while v0.4.3 is out is not undone by the next timer run.

**Adventure.** Where the `baylee-realm` unit is installed
(`docs/play/adventure.md` §"On the production server"), its programs come
with the release in either setting (from the package, or built here in a
cargo run of their own): staged with the rest, installed root-owned to
`/opt/baylee-world/bin` right after the gateway and the Tower switched, and
restarted with `systemctl try-restart baylee-realm 'baylee-world@*'` (a unit
an operator stopped stays stopped), before the agent starts again. Like the
Tower's, a world that did not switch never stops the deploy; the log says
why.

### Switching on: 0.4.2

The deployer that stages a release is the one the release before installed
(one deploy late, as with the engine's profile): 0.4.1's knows nothing of
packages and would build 0.4.2 itself a minute after its tag. So for 0.4.2
the timer is stopped, 0.4.2's `baylee-deploy` is built from the tag and
installed by hand, and 0.4.2 is staged from its package. As the deploy user,
with the owner's go, on the production server.

On GitHub first (`docs/releasing.md` §"The server key, once"): the key's
public half in `scripts/server/server-release-keys` in the release commit,
the environment `server-release` with its secret, `SERVER_PACKAGES: 'on'`.

Before the tag:

1. Nothing under way, and the timer known:
   `baylee-deploy status` (`deployed:` is 0.4.1's commit, `staged: -`, no
   `hooks:` target) and `systemctl is-active baylee-deploy.timer`.
2. Stop the timer, and wait for a run in flight to end:
   `sudo systemctl stop baylee-deploy.timer`, then
   `systemctl is-active baylee-deploy.service` until it says `inactive`.
3. The setting, which 0.4.1's deployer does not read:
   `echo BAYLEE_DEPLOY_FROM=release | sudo tee -a /etc/baylee/deploy.env`,
   then `grep -c '^BAYLEE_DEPLOY_FROM=' /etc/baylee/deploy.env` says `1`.

Then the tag is pushed. Once the release workflow's `publish-server` has
run (the release `server/v0.4.2-beta.o1` exists):

4. The key, compared with the public key the owner's `key` printed, out of
   band:
   ```sh
   git -C /opt/baylee/src fetch -q --tags https://github.com/AceVik/baylee.git
   git -C /opt/baylee/src show v0.4.2-beta.o1:scripts/server/server-release-keys > /tmp/server-release-keys
   grep -v '^#' /tmp/server-release-keys        # the owner's public key, and nothing else
   sudo install -o root -g root -m 0644 /tmp/server-release-keys /etc/baylee/server-release-keys
   stat -c '%U:%G %a %F' /etc/baylee /etc/baylee/server-release-keys   # root:root 755 directory, root:root 644 regular file
   ```
5. 0.4.2's deployer, built from the tag in a directory of its own (a few
   minutes: `baylee-ops` and `baylee-pgo` only; `/opt/baylee/src` is not
   touched):
   ```sh
   d=$(mktemp -d /tmp/baylee-deploy-0.4.2.XXXXXX)
   git -C /opt/baylee/src worktree add --detach "$d/src" v0.4.2-beta.o1
   (cd "$d/src" && CARGO_TARGET_DIR="$d/target" ~/.cargo/bin/cargo build --release --locked -p baylee-ops --bin baylee-deploy)
   sudo install -m755 "$d/target/release/baylee-deploy" /usr/local/sbin/baylee-deploy
   git -C /opt/baylee/src worktree remove --force "$d/src"; rm -rf "$d"
   baylee-deploy status        # from: release packages, signed by a key in /etc/baylee/server-release-keys
   ```
6. Stage 0.4.2 from its package: `baylee-deploy stage v0.4.2-beta.o1`. It
   says `server package of v0.4.2-beta.o1 verified: 18 programs of …` and
   `browser client staged from the release package`, runs `prepare`, puts
   the hold up and waits for the games, as always. Refused: `baylee-deploy
   status` says why (`refused:`); fix it and run the same line again, or
   build as before with `baylee-deploy stage v0.4.2-beta.o1 --from-source`.
7. The timer again: `sudo systemctl start baylee-deploy.timer`. Its `watch`
   finishes the stage once the games are over (started before step 6, it
   would also have taken the package by itself, once published).
8. After the switch: `baylee-deploy status` (`deployed:` the tag's commit,
   no `refused:`), `curl -s http://127.0.0.1:28766/info` (the commit, not
   dirty), and where Adventure runs, `systemctl status baylee-realm
   'baylee-world@*'` restarted on the new programs in `/opt/baylee-world/bin`.

From 0.4.3 on, the timer does all of it by itself.

**Back to building here.** `BAYLEE_DEPLOY_FROM=source` in `deploy.env` (or
the line removed); for one release only, `baylee-deploy stage <tag>
--from-source`. The build toolchain stays installed for that
(`docs/releasing.md` §"What the server builds with").

## Priority on a live host

The gateway and the agent run above everything else on a live host (owner, 6.11.2026),
and the engines the agent starts inherit that from it. Their units are installed on the server
and are not in this repository, so this is a drop-in beside each unit:

```ini
[Service]
Nice=-5
CPUWeight=500
IOWeight=500
```

Background units keep their own low settings, such as `Nice=10` for `baylee-deploy.service`.
