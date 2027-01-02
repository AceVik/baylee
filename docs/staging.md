# Staging

[Documentation](README.md) › Staging

**What this is.** How a commit gets onto a test server within minutes, before
it is released. **For** whoever changes the server programs and has such a
machine.

**In short.** `cargo dev staging push` builds the committed `HEAD` on one
machine, signs it, and deploys it on another that is set up like a live
server. Add `--client` for the desktop packages or use `--client-only` for
those alone. A live installation refuses staging signatures. A commit of
anybody but the owner needs the owner's approval on GitHub first.

## The two machines

- The **staging machine** is set up as a live server is: the same
  `baylee-deploy`, the same paths, units and settings. It only deploys. It
  needs no compiler.
- The **builder** is a Linux machine with more processors. It keeps one
  checkout, one warm target folder and the staging key. Its glibc must not be
  newer than the staging machine's.

They do not know each other. Everything between them goes through your
computer, over your own ssh, which has to reach both without a password.

Name them in `~/.config/baylee/staging.toml`, which stays outside the
repository:

```toml
builder = "user@host"
machine = "user@host"
# Where the builder keeps its files. This is the default:
build_dir = "/var/lib/baylee-staging/build"
```

The builder needs git, `flock`, and Rust through `rustup` in `~/.cargo`, and
some 25 GB of disk for the history, the checkout and the warm target folder.
Make its folder once, for the user that builds:

```sh
sudo install -d -o <user> -g <user> /var/lib/baylee-staging/build
```

Then make the staging key and pin it on the staging machine:

```sh
cargo dev staging key   # stdout: two lines for /etc/baylee/server-release-keys
```

That file must be root's alone ([release packages](release/deploy-hooks.md#release-packages)).

The staging machine's timer looks for releases as a live server's does, and a
new release replaces what was pushed. Set `BAYLEE_DEPLOY_FROM=release` there,
so that it never builds one, and pin the release key beside the staging key if
it should take them. On its first run the timer takes the newest release, so
let it run once before the first push.

## The commands

```sh
cargo dev staging push           # the committed HEAD, built, sent and deployed
cargo dev staging push --force   # the same, and end open games there
cargo dev staging push --client  # servers and desktop packages
cargo dev staging push --client-only  # desktop packages alone
cargo dev staging client         # fetch, install and open Baylee Staging
cargo dev staging client --harness # install the filming build beside it
cargo dev staging status         # what runs there, what is staged, the last push
cargo dev staging key            # the staging key's public half
```

`push` takes commits only. It says so when there are uncommitted changes. The
commit needs no tag and does not have to be on GitHub. The steps are:

1. It looks [whose commits these are](#whose-commits-go) and stops if one
   needs a review.
2. Both machines get the commits they lack.
3. The builder checks the commit out and builds every program of the
   [server package](releasing/server.md): the same packages and features as a
   release, in the cargo profile `quick`. That is no link-time optimisation,
   no profiles, 64 codegen units, and an incremental build.
4. It packs the programs and signs the package.
5. The package goes to the staging machine, and `baylee-deploy stage <commit>
   --from <dir>` takes it from there.
6. `push` waits until `/info` names the commit. If a game is still running,
   it says what the deploy waits for, and the machine's timer finishes it.

At the end it prints the seconds of every step. With a warm target folder a
push takes one to two minutes: a changed card about one, a changed rules
engine about two, because three engines are built. The first push takes some
ten minutes, and fetches the public history before that.

If the machine refuses the package or stops on the way, `push` says why and
ends with an error. What ran there before goes on running.

One build runs at a time. A second push waits for the first. If a third one
comes meanwhile, the second gives up and the third is built.

## Whose commits go

`push` and `key` run what they send, so they send only the owner's commits
and those of others that the owner approved. They look at every commit of
`HEAD` that is not on GitHub's `main`. What is on `main` had its review there.
`cargo dev land` asks the same before its gates and again before it pushes, and
`cargo dev review` gives the answer and does nothing else.

A commit is somebody else's when one of these holds:

- Its author or committer has another address than the owner's.
- It lies in a branch others may push to (`micronx/…`, `dependabot/…`), or
  makes the same change as a commit there. A name is easily typed, so it
  does not help that the commit carries the owner's.
- Somebody else opened the pull request whose head it is.

Such a commit goes only if it belongs to a pull request whose last verdict by
the owner is an approval, given for the commit that is the pull request's
head now. A comment is no verdict. When the author pushes again, the approval
no longer counts. A merge or squash that GitHub made of an approved pull
request counts as part of it.

Otherwise the command stops before it builds or sends anything. It lists the
commits with their author, title and pull request. Approve the newest state
on GitHub and try again. A commit that was rebased or cherry-picked is not
the approved one: merge the approved branch as it is, or wait until it is on
`main`. No option skips this. If GitHub does not answer, nothing goes.

The owner's own commits cost one look at GitHub's branches over git, about
half a second, and no request to its API. Commits that other programs make
under an address of their own count as somebody else's.

The names are in `crates/baylee-dev/src/staging/commits.rs`: the owner's login
and addresses, and the first part of the branches others may use. Whoever gets
write access is added there and in GitHub's branch rules.

## Desktop packages

The operator gives the account named by `machine` a directory of its own
at `/var/lib/baylee-staging/desktop`. The gateway and web server need read
and search access. Serve only `index.json`, `index-harness.json` and the named
desktop archives under `https://staging.home.baylee.app/desktop/`. Keep both
indexes uncached. The publisher uses `flock`, GNU `find` and `cmp` on this machine.

In the same `staging.toml`, set `client_key` to the public base64 line
printed by `cargo dev staging key`. Get that line directly from the
builder's operator. Never take it from the download site. To install the
client alone, this one setting suffices. The optional
`client_target = "client-target"` names the warm Cargo folder under
`build_dir` on Linux and under `~/Library/Caches/baylee-staging` on the Mac.

Run `cargo dev staging push --client`. On a Mac the Apple Silicon build
runs locally alongside the builder's Linux x86-64 build. On other hosts
only Linux is built. Skip a target with `--no-mac` or `--no-linux`. Use
`cargo dev staging push --client-only --harness` for filming. This publishes
only to `index-harness.json`. The version ends in `.dev-control` and the mark
says so too. Both targets use the incremental `quick` profile.
An unchanged target already on the site needs no build or transfer.

The Mac makes `Baylee Staging.app` with an ad hoc signature and sends its
archive to the builder. The builder signs each archive and the index with
the staging key. The index names the publication time, source commit, version, targets,
archive names, sizes, SHA-256 digests and signatures. A new number is
reserved before building. Keep `desktop-number` on the builder across
cleanups. Each transfer finishes under a temporary name and its digest
is checked before renaming. Under a lock the publisher checks that the index
still matches the one it started with, then renames the new one into place.
The site retains the last three publications and their archives for each
index separately.

Run `cargo dev staging client` once with Baylee Staging closed. This
installs the newest package over HTTPS and opens it. On a Mac open
`~/Applications/Baylee Staging.app` thereafter. On Linux use **Baylee
Staging** in the application menu. Its files live under
`$XDG_DATA_HOME/baylee-staging` (by default `~/.local/share/baylee-staging`).
The [updater](client/update.md#staging-updates) takes over from there.

`cargo dev staging client --harness` installs **Baylee Staging Harness**
beside it, as `~/Applications/Baylee Staging Harness.app` on a Mac or in
`client-harness` beside `client` on Linux. They share the staging profile
and public key. Each follows only its own index and keeps its own updates.
If the installer or update card warns that the index is over 30 days old
or undated, ask the operator which build is current. A valid signature
alone cannot tell you whether the site is showing the latest list.

### Changing the staging key

1. The operator distributes the new public line from `cargo dev staging key`
   directly. Update the server pin and the publisher's `client_key`. Move the
   old indexes and their hidden histories out of the desktop directory.
   Keep `desktop-number` and publish fresh builds for both indexes.
2. Finish any games and close both clients. Confirm the new public line with
   the operator and replace `client_key` in `~/.config/baylee/staging.toml`.
   Move aside `$XDG_STATE_HOME/baylee-staging/client.pub` (by default
   `~/.local/state/baylee-staging/client.pub`).
3. Run `cargo dev staging client` and, if you film, `cargo dev staging client
   --harness`. Each package carries its own key, so replacing the file alone
   cannot update an old build. Keep the saved index numbers.

## What is trusted

`baylee-deploy stage <rev> --from <dir>` checks the same things as for a
release from GitHub, and in the same order: a signature by a key in
`/etc/baylee/server-release-keys`, the commit that git names for `<rev>`, the
machine's glibc, and the archive against the signed manifest. Nothing is
staged before all of it holds.

- **A live server pins the release key alone.** What the staging key signed is
  refused there. Never add the staging key on a live server.
- **A quick build says what it is.** Its version is
  `<version>+quick.<commit>`, which no release has. A package from a GitHub
  release is refused when it is a quick build, whoever signed it.
- **The staging key never leaves the builder.** It lies in
  `<build_dir>/keys`, readable by its user alone, and is never printed. The
  builder refuses to sign with a key that is listed as a release key.
- **The files stay the same.** The deployer copies the package before it
  checks it, and remembers which one it was. A deploy that has to wait, or was
  cut off, goes on with that copy. The folder may be gone by then.

The installed deployer does the checking. Only when the machine has none yet,
or one from before `--from`, `push` uses the one in the package, as
`cargo dev deploy` uses the commit's. From then on the installed one checks.

`/info` shows the commit and a clean build, as on any server.

## What is not there yet

- The browser client and the feedback service's web page. The ones installed
  stay as they are.
- The mobile clients, Baylee Central and the website.
- Taking the tested files live. A quick build is for testing only; a release
  is still built by the [release pipeline](releasing/server.md).
