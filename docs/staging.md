# Staging

[Documentation](README.md) › Staging

**What this is.** How a commit gets onto a test server within minutes, before
it is released. **For** whoever changes the server programs and has such a
machine.

**In short.** `cargo dev staging push` builds the committed `HEAD` on one
machine, signs it, and deploys it on another that is set up like a live
server. A live server never takes what it builds.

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
cargo dev staging status         # what runs there, what is staged, the last push
cargo dev staging key            # the staging key's public half
```

`push` takes commits only. It says so when there are uncommitted changes. The
commit needs no tag and does not have to be on GitHub. The steps are:

1. Both machines get the commits they lack.
2. The builder checks the commit out and builds every program of the
   [server package](releasing/server.md): the same packages and features as a
   release, in the cargo profile `quick`. That is no link-time optimisation,
   no profiles, 64 codegen units, and an incremental build.
3. It packs the programs and signs the package.
4. The package goes to the staging machine, and `baylee-deploy stage <commit>
   --from <dir>` takes it from there.
5. `push` waits until `/info` names the commit. If a game is still running,
   it says what the deploy waits for, and the machine's timer finishes it.

At the end it prints the seconds of every step. With a warm target folder a
push takes one to two minutes: a changed card about one, a changed rules
engine about two, because three engines are built. The first push takes some
ten minutes, and fetches the public history before that.

If the machine refuses the package or stops on the way, `push` says why and
ends with an error. What ran there before goes on running.

One build runs at a time. A second push waits for the first. If a third one
comes meanwhile, the second gives up and the third is built.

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
- The desktop and mobile clients, Baylee Central and the website.
- Taking the tested files live. A quick build is for testing only; a release
  is still built by the [release pipeline](releasing/server.md).
