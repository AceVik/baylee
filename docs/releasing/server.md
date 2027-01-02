# Packaging the server

[Documentation](../README.md) › [Releasing](../releasing.md)

**What this is.** The server artifact, its signatures and consumers.
**For** maintainers of the pipeline and gateway updater.

**In short.** The version push builds and tests the package. The tag
verifies the run, signs the manifest and publishes the package once
Central is ready. Keep the signing format readable by installed gateways.

## The server package

When `SERVER_PACKAGES` is on in both workflows, the server gets a separate
pre-release tagged `server/<tag>` at the version commit,
never "latest", with three assets:

- `baylee-server-<version>-x86_64-unknown-linux-gnu.tar.gz` contains
  every executable in [`PROGRAMS`](../../crates/baylee-package/src/lib.rs)
  as a plain file at mode 0755, and two static trees
  (`package::TREES`) as plain files at 0644 under their names: `play/`, the
  browser client trunk builds, and `feedback-web/`, the feedback service's
  web UI; dated 1970;
- `….manifest.json`: kind and schema, repository, tag, version, commit,
  target, the glibc the programs need at most (2.35), the workflow run,
  `rustc -vV`, the archive's and every program's and tree file's SHA-256 and
  size, and each engine variant's merged profile by SHA-256 and size (the
  profiles' identities; the profiles themselves are not published);
- `….manifest.json.sig`: an Ed25519 signature over the manifest's exact
  bytes, in the client `.sig`'s format.

**A release of its own**, so the server can take the package while the
client rows still build, and no player is shown a half-filled release. Its
tag is neither a version nor one plain segment: the client's updater reads
a tag as a version or skips it (`a_server_package_release_is_never_offered`
in baylee-update pins that), and Central's download page and changelog
(`crates/central-web-server/src/fetch.rs`, `pick` and `notes`) take only a
tag of letters, digits and `.-+_`, below `…/releases/tag/` in one segment,
and only assets with a client's name. The server releases do take places in
the lists those read (the updater's ten, Central's twelve):
`engine-prepare`'s search for a reusable engine skips them and looks at 24.
The deploy never takes `server/…` for a release tag (`git ls-remote` matches
`v*` against the tail after any `/`).

## Building and checking the parts

The version push runs `server-build` independently of the desktop rows.
`baylee-server-package` uses the same builder as `baylee-deploy stage`.
Each of these five parts can build independently.

- `programs`: one `cargo build --release --locked` of the server's packages
  and the Tower's, then Adventure's programs in a cargo run of their own;
- `engine-standard`, `engine-standard-loops`, `engine-tower`: one variant
  each, trained, built and proven from its own profile of the commit
  ([engine profiles](profiles.md)). On the server too each variant is cargo runs
  and target directories of its own, so building them apart changes nothing
  of them;
- `trees`: the browser client (`trunk build … --public-url /play/`, trunk
  0.22.3) and the feedback UI (`npm ci`, `npm run build`, node 26). Since 0.4.4
  the browser client is a supported product: a compiler warning fails the part
  (`CARGO_BUILD_WARNINGS=deny`, since `RUSTFLAGS` would replace the target's
  own flags and with them wasm SIMD), so does a build over its size budget
  (`baylee_ops::webclient`), and `server-package` starts it in headless Chrome
  (`cargo tools web smoke`) before it packs anything. Its first picture is
  drawn in software there, which says that it runs and not how fast.

No `RUSTFLAGS`, no target CPU, as on the server. Each part refuses a
checkout that is not the commit with nothing tracked changed, so every
program's build stamp names the commit, built clean (which a deploy checks
on the new gateway's `/info`); `programs` also checks that the gateway's
stamp names it. `server-package` then checks the glibc floor of every
program (`cargo tools release glibc-floor 2.35`), packs the parts (each
program, profile and tree once, all of this commit, all built by one
compiler) and puts the package through a deploy's whole check with a key
made for the moment (`selftest`), against the tag the version names
(`v<version>`). A dispatch of `ci` with `release` does all of this and stops
there. On the tag, `release.yml`'s `server-package` proves the version
commit's run first (`release verify-run --server`: a successful main push
of this repository at the tagged commit, every release job green, each
`server-build (<part>)` and `server-package` passed on GitHub's runners or,
for the parts, the approved 22.04 container), takes its package and packer and
puts the package through the same check against the tag itself before
`server-sign` sees it: the manifest must name this tag, version and
commit, and `run` names the CI run that built it. In the version commit's
run no client job needs the server's, and one failed part cancels the
others (`fail-fast`) rather than leaving them hours on the laptop's one jammy
runner ahead of the Linux client row. Its failure fails the run, and
`release verify-run` passes over exactly that for the client release:
a run that failed, in which every job that neither passed nor was skipped
is a server package's, still serves the tag's clients, whose jobs are each
required by name. The tag's `--server` check wants every server job passed.
`baylee-server-package build` does the five parts one after the
other on one machine.

### Build environment

Link on Ubuntu 22.04 to keep the glibc requirement at 2.35. The workflow
uses GitHub's image or the approved 22.04 container when
`SERVER_RELEASE_RUNNER` selects self-hosting. Keep the runtime libraries
for libsecret and GLib on the deployment host.

**A key of its own.** The package is not signed with the client's update key:

- that key is compiled into every installed client; a second job reading it
  widens where it can leak, and replacing it takes a release cycle and
  players who update. The server's public key is pinned in one root-owned
  file and replaced in minutes;
- one key over two kinds of file would make a server archive a validly
  signed `.tar.gz` in the updater's eyes, and a client archive one in the
  deploy's. Two keys make that question moot;
- `release` admits `main` too, so that a dry run signs client archives. The
  server key lives in its own environment `server-release`, which admits
  `v*` tags only: no branch and no dispatch can make a package a server
  takes.

`server-sign` runs on GitHub's image, checks nothing out and compiles
nothing (the signer is built in `signer`, where no secret is). It checks the
package against the tag and `GITHUB_SHA` first (the manifest's fields, the
archive's digest, every file unpacked and hashed), then signs the manifest
with `BAYLEE_SERVER_SIGNING_KEY` and holds the signature to the public keys
in `scripts/server/server-release-keys`, which the signer is compiled with:
a secret without the seed of every listed key fails the server package, not
every deploy. The seed is read from the environment, never printed and never
written to disk. `crates/baylee-ops/tests/release_workflow.rs` holds this
wiring.

**Publishing.** `publish-server` runs as soon as `server-sign` has and the live
Central is new enough ([Central first](cut.md#central-first)), whatever
the client rows are doing, and creates `server/<tag>` with the three files
(`gh release create` uploads to a draft and then publishes it whole), so a
deploy that finds the manifest finds the others. A re-run clears away a draft
that broke off, and only compares a release that is out: other files there
stop it, and the next version follows
([why](cut.md#a-published-release-stays-as-it-is)). The client release does not
wait for it, and a server package that failed holds no client back: the
server then waits for it, or builds the tag itself by hand.

To take the package, set `BAYLEE_DEPLOY_FROM=release`. For a source build
use `baylee-deploy stage <tag> --from-source`. See
`docs/release/deploy-hooks.md` §"Release packages".

### The joint test

`cargo dev joint` (Linux with Docker) tries the self-updating gateway with the
real programs. It builds the server's programs twice from `HEAD`, as
`0.6.0-t1` and `0.6.0-t2`, signs the packages with a key made for the run,
serves them on loopback and runs the gateway's ignored `e2e_joint::` tests,
each with a database and a folder of its own: first start, an update under a
running casual table, refused packages, a version that does not come up, the
update switch, the supervisor killed during a switch, and root in a container.
`--work <dir>` keeps the builds (keep the path short, a socket lies under it);
a word as argument runs only the scenarios whose name holds it. A failed
scenario leaves its folder under `<dir>/r` with the gateway's log. It starts a
gateway with its test-only variables (`BAYLEE_TEST_PACKAGES`), which only a
build with `test-packages` reads. The waits of hours it shortens with
`BAYLEE_TEST_PACE`. The compose file and the image are not covered.

`cargo dev central integration --across` is the ranked part, against a real
Central and its PostgreSQL: two players at home on different gateways, the
match on two further ones, a standby and a leader killed, Central away, a
player dropping while the leader restarts, a move made while the standby is
down, and a host of the release before (`BAYLEE_E2E_OLD` names its programs,
its loop-rules engine among them). `--goes-on` holds the cases of a host that
does not come back or keeps a match waiting, `--more` those of two hosts that
vote differently, of Central's own gateway going on alone and second runs.
Use a Central build that supports continuing with one host. The joint
sets run three cases beside each other, each with a database of its own.
A `--next` folder for
the other ranked scenarios needs the loop-rules engine as
`baylee-engine-server`.

### Who else takes it

A gateway started with nothing but a database (crate
`baylee-companions`) takes this same package: its agent and engines come from
the package of its own version, and it installs a newer one as soon as the
plain release `v<version>` is published, on machines we do not know. What
that asks of every release from now on:

- **The manifest stays readable for older gateways.** They refuse another
  `kind` or `schema`, an unknown field, and a package without `baylee-gateway`,
  `baylee-agent`, `baylee-engine-server` and `baylee-engine-standard-loops`.
  A change to any of these reaches nobody who runs an older gateway: they stop
  being updated, and say why in their log.
- **`baylee-gateway schema`, `--metadata` of the agent and the engines, and the
  lines between supervisor and gateway** (`baylee_companions::wire`) keep their
  meaning; a field may be added, none renamed or removed. The old supervisor
  asks and starts the new programs.
- **A migration says which release can still read what it leaves behind**
  (`readable_by`, the full version, `0.6.0-beta.o1`; a pre-release sorts below
  its number). Where the installed release cannot, nothing is installed by
  itself: the administrator is asked for a backup and a yes.
- **A release that turns out bad** is followed by a higher version; taking the
  GitHub release back stops those who have not installed it yet. A new one is
  on trial on each machine until it has run four hours and carried a game, or
  a day. If its first start ends, if two in a row are cut off, or if it dies
  three times within a day after it was up, the release before it runs again,
  the bad one is never tried again there, and the page and the log say why.
  An agent or engines that end by themselves three times within ten minutes
  count as one such end. What is not its fault counts against nobody: a
  database that is not to be had (exit code 69), an order to stop, a closed
  terminal, a machine that was restarted or switched off meanwhile (the
  record names the boot), a second start beside it, and a full disk. Three
  starts that went down with the machine and not in order count as one end,
  since a release may be what takes the machine down. After a release with no
  way back there is nothing to go back to, so it has no trial.
- **One gateway a state directory.** The operator's program holds `.alone`
  there, and a second start says so in one sentence and ends. `.at-work` is
  held by the supervisor and the gateway it started until the last game is
  stored, and nothing else is started before both are gone. A release on trial
  holds `.came-up` from when it has come up, so whoever judges it knows even
  where the disk is full. The system lets go of all three when their holder
  ends, however that is.
- **Every release brings its own supervisor** (`launch.rs`), so a fault in the
  updater can be mended by an update. The program the operator starts stays
  their first process and starts the newest proven release's `baylee-gateway`
  as the supervisor, watches it and judges it; it hands over to nothing older
  than itself. `BAYLEE_LAUNCHED`, `BAYLEE_LAUNCHER_KEYS` (the public keys it
  knows), the three locks above, the pipe on standard input whose end is the
  order to stop, and the exit codes 77 (*start what the record names*) and 69
  are the contract between the two, and `install.json` is their record: a field
  may be added there, none renamed or removed. What an operator's first program
  does cannot be changed from here.
- **Every release also carries a signature that the oldest first program in the
  field knows.** That program checks what it starts with the keys it was built
  with, and nobody but its operator replaces it. The signature file holds a
  signature a line, and one known key is enough (§"Rotating the server key").
  A release without one is never installed there: the installed one goes on
  and is not restarted for it. Page and log say once that this release needs a
  newer program from the operator, but only where the installed release knows a
  key that signed it. Where it knows none either, the release may be anybody's:
  it is called not signed by Baylee, and nothing is asked of the operator. A
  signature that is missing, cannot be read or does not fit is called damaged.
  Either way the manifest and its signature are read again at every look, so
  files that are mended, or signed with one key more, are taken without a
  restart.
- **An update waits, but not for ever.** It waits for games a restart would end,
  for tables with a language model, for a replay being made and for a ranked
  match no other host plays. After two hours none of the first three is begun
  any more, after 24 hours it is installed all the same, and the tables it
  touches read so a quarter of an hour before. Nobody loses by that end: a
  Daily or Weekly attempt becomes void after two minutes
  (`docs/play/challenges.md`), and a Tower run is taken up again from its kept
  record, or waits in quarantine where the new release cannot play it, and no
  life is spent (`docs/play/tower.md`).

### What operators need in the release notes

- A gateway that is not linked to Baylee Central lets guests in by default from
  this version on, until it is linked or somebody chooses otherwise.
  `BAYLEE_AUTH_MODE=central` keeps the door as it was.
- Started with nothing but a database, it brings its agent, its engines and its
  card table itself and installs newer releases by itself. A gateway with
  `BAYLEE_AGENT_TOKEN` or `BAYLEE_ENGINE_URL` set stays as it was.

One key, held in GitHub's environment `server-release`, stands between a
download and every such machine: it protects against a forged, swapped, cut or
older package, from whoever controls the network, a mirror or the release's
files. It does not protect against somebody who controls the repository's
tags and workflows or that environment, since GitHub then signs for them.

### The gateway image

`release.yml`'s `server-image` puts the same signed
programs on a Debian (`deploy/gateway/Dockerfile`, its base pinned by digest)
and pushes `ghcr.io/acevik/baylee-gateway:<version>` and `:latest`, on a tag
only and after `publish-server`; nothing waits for it. The package must be
made public once, by hand, in GitHub's package settings after the first push.
`deploy/gateway/compose.yaml` starts it with a PostgreSQL that has no TCP
port. The gateway in it installs newer releases into its state volume, so an
old image is only where a first start begins. The base's digest is raised by
hand for Debian's security fixes.

**Not built: other systems.** There is one package, for x86_64 Linux; elsewhere
a gateway starts what lies beside it and says so.

- *aarch64 Linux*: the target in the package's names and in what a gateway
  expects; the five build parts on `ubuntu-22.04-arm`; the engine profiles
  trained there; and the twin-engine digest test across both processors,
  before such a host may be paired for a ranked match.
- *Windows*: the programs' `.exe` names, build parts of its own, a state
  directory whose rights are checked by its own rules (`state.rs` refuses
  there today), the agent on loopback behind its token alone since there is
  no socket, and a decision about code signing.

### The server key, once

The owner does this once, on their own machine, before the first tag with
`SERVER_PACKAGES` on:

1. `cargo run -p baylee-ops --bin baylee-server-package -- key` writes a new
   seed to `~/.config/baylee-release/server-signing.key` (mode `0600`, never
   overwritten) and prints the public key.
2. The public key in front of `scripts/server/server-release-keys`, landed
   on `main` before the tag.
3. The environment `server-release`, made by hand first (Settings →
   Environments → New): deployment branches and tags *Selected*, one tag
   rule `v*`, no branch (not `main`). Only then
   `gh secret set BAYLEE_SERVER_SIGNING_KEY --env server-release < ~/.config/baylee-release/server-signing.key`:
   an environment that does not exist yet when a workflow first names it is
   made without any rule, and any branch could then use the key.
   A required reviewer there makes every signing wait for an approval; that
   holds the server package, not the clients.
4. On the server, the same public key in `/etc/baylee/server-release-keys`
   (`docs/release/deploy-hooks.md` §"Release packages").
5. The seed backed up offline. A lost seed is replaced, never recovered:
   rotate as below.
6. `SERVER_PACKAGES: 'on'` in `release.yml` and in `ci.yml` (a test holds
   the two together, and `cargo tools release preflight`'s), landed before
   the version commit, whose run then builds the package. It is `off` until
   then, so nothing of this runs: with it `on` and no secret or no listed
   key, a tag would still publish its clients, but fail in `server-sign`. A
   dispatch of `ci` from main with `release` builds, packs and self-tests the
   package without any key.

### Rotating the server key

Every key of the repository's list signs every release, a signature a line.
`sign` refuses a server package where the secret lacks the seed of a listed
key, and a seed whose key is not listed yet signs nothing. So a second key
comes into the secret first and into the list second, and no tag in between
fails.

**The form of `<manifest>.sig` is for good**, since first programs in the field
read it (`baylee_package::check_signature`, whose tests pin each rule):

- A line is `<signature> <public key>`, both in base64. The original key
  alone signs without its name: the `baylee-deploy` of 0.5.4 reads one bare
  signature and nothing else. A line without a name is held to that key only.
- A name earns no trust. The line has to fit a pinned key, and one such line is
  enough, whatever stands beside it. So a line may always be added, in a form
  no old program can read too.
- A line that is longer than 133 bytes, has a third word or is not base64
  cannot be read, and only that line. No more than eight lines are read.
- Where no line fits a pinned key: if every line names another key and fits
  that one, the release is by an *unknown key*. Anything else is *damaged*.

1. A new key: `baylee-server-package key --out <new file>`; its seed backed up
   offline like the first.
2. The server runs the `baylee-deploy` of 0.6.0 or later (an earlier one reads
   one signature only), and its `/etc/baylee/server-release-keys` holds both
   public keys, one a line.
3. Both seeds into the secret, one a line. GitHub does not give a secret back,
   so the old seed comes from its backup:
   `cat <old file> <new file> | gh secret set BAYLEE_SERVER_SIGNING_KEY --env server-release`.
4. The new public key in front of `scripts/server/server-release-keys`; land
   it. From the next tag on both sign.
5. Once such a package has been deployed, the old line may go from the server's
   own file. **It stays in the repository's list, and its seed in the secret**,
   for as long as a gateway may be running whose first program knows the old
   key alone (§"Who else takes it"). Those operators cannot be reached from
   here, so that is as good as always.

A key leaves the list in two cases only. Either way its line goes from
`scripts/server/server-release-keys` and its seed from the secret in the same
step. The gateways whose first program knows no other key stay on their version
until their operators fetch a newer program, so put that into the release's
notes and wherever operators read. They ask for it themselves only where the
installed release already knows a key that still signs. One that knows none
cannot tell the new key from a stranger's, and says that what is published is
not signed by Baylee. A second key that is listed before it is needed is what
spares them that.

- **Lost**: the secret and the backup are both gone, or the secret has to be
  set anew and there is no backup. Make a new key, and list it instead of the
  old one.
- **Stolen**: the same, and at once, and the line leaves the server's own file
  first: from then on the server refuses every package that key signed. Until
  the new one is in place, deploy with
  `baylee-deploy stage <tag> --from-source`. Gateways in the field go on
  trusting a stolen key until their operators act. They take packages from this
  repository's releases alone, so whoever has the key needs the right to publish
  here as well: check the releases and who may write to the repository.

### What the server trusts now

Building every tag itself, the server trusted the tag (with
`release-signers`, the owner's signature on it), its own toolchain and the
crates `Cargo.lock` names. Taking a package, it trusts instead the machine
that built it (the laptop's container, or GitHub's image), GitHub Actions (its
artifact store and the signing job's image) and whoever can use
`BAYLEE_SERVER_SIGNING_KEY`. The signer checks that a package is what its
manifest says, not how each byte was compiled: a compromised build machine
can make bad programs that are then signed honestly. What bounds that: the
runners' job guard (main pushes, `v*` tags and dispatches only), a fresh
build directory for every job, signing only on GitHub's image in a tag-only
environment, and on the server the pinned key, the commit the manifest must
name and every digest. With `release-signers` set up, that commit comes from
a tag the owner signed, so a stolen server key alone cannot make the server
take anything but a signed tag's commit. The `server/v*` tags of the
packages' own releases fall outside the admin-only rule for `refs/tags/v*`:
anyone with write access could make, move or delete such a release. That
can hold a deploy back (a package that does not verify is refused, one that
is missing is waited for), never slip one in; extending the ruleset to
`refs/tags/server/*` is the owner's call, and the workflow's token then
needs leave to create them. Building here again is one line
(`BAYLEE_DEPLOY_FROM=source`) or one flag (`--from-source`); the server keeps
its build toolchain for it (`docs/releasing.md` §"What the server builds with").
