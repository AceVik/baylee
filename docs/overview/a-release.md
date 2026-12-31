# How a release is made

[Documentation](../README.md) › Baylee in pictures

**What this is.** The way from the last change in the source to a new version
on your computer. **For** players who want to know what they install, and for
anybody who reads or changes the [release process](../releasing.md).

**In short.** One commit says "this is the next version". GitHub tests it and
builds every package from exactly that commit. Only when everything has passed
are these packages signed and published. Clients and gateways find the new
version by themselves and check the signature before they use it.

```mermaid
flowchart TD
    A[Version commit] --> B[Run all tests]
    A --> C[Build every package]
    B -- passed --> D[Tag: check again, sign, publish]
    C -- passed --> D
    D --> E[Clients update]
    D --> F[Gateways update]
```

## The version commit

A *commit* is one saved change to the source. Baylee has one version number for
everything: client, gateway, engine. A release begins with a commit that
raises it. That commit also measures how many cards can be played, so that the
website shows the numbers of the version you can download.

Some tests are too large to run on every change. They are run by hand before
the commit: a gateway with real engines that is killed and restarted, clients
that write to each other over a real server, a game over a local network.

## Tests and packages

GitHub's machines, and a few of our own, now do two things at the same time:

- **They run every test**: the rules, every card's own test, the servers, the
  client.
- **They build what is shipped**: the client for Windows, macOS and Linux, and
  the package for servers.

The engine and most of the desktop clients are built twice. The first build
plays a fixed set of games and writes down which parts of the program are used
most. The second is made faster with that knowledge. For the engine it is then
checked that both play the same games in exactly the same way.

If one thing fails, there is no release. The fault is mended and a new commit
starts from the beginning.

## The tag

A *tag* is a name for a commit, such as `v0.5.4-beta.o1`. Setting it is the
decision to publish. **It builds nothing.** It proves that the packages come
from this commit and that every test has passed, signs them, and publishes
them on GitHub's [release page](https://github.com/AceVik/baylee/releases).

So what you download was built from exactly the source that passed the tests.

## What the signature is for

A signature shows that a file comes from Baylee and that nobody changed it.
The secret keys lie in GitHub's protected store; the step that uses one
compiles nothing, so no foreign code runs beside the key. The matching public
keys are built into the client and the gateway. Neither installs an update
whose signature does not fit. The client's packages and the server's are
signed with different keys.

This is Baylee's own signature. Windows and macOS do not know it: they warn
when you start Baylee for the first time.
[Install Baylee](../guide/install.md) says what to do.

## How it reaches you

| You have | What happens |
| --- | --- |
| The desktop client | It looks for a new version when it starts and every hour. It installs it when you quit, or at once if you press *Restart to update*. |
| The Android test version | It tells you and opens the download page. |
| The browser client | It comes with the gateway. A new gateway brings a new page. |
| A gateway | It installs the release when no game would be lost: [how](gateway-update.md). |

A fault in a published version is answered by the next version, never by
changing the old one.

## Read on

- [Releasing](../releasing.md): every step, for whoever makes a release.
- [How a gateway updates itself](gateway-update.md).
- [Your first hour](../dev/first-hour.md): build and test Baylee yourself.

<details>
<summary>Where each statement is checked</summary>

| Statement | In the code or the documents |
| --- | --- |
| The version commit, and what is tested by hand | [releasing.md](../releasing.md), "Cutting one" |
| Which tests must have passed | `REQUIRED_JOBS` in `crates/baylee-tools/src/release/policy.rs` |
| Tests and packages | `.github/workflows/ci.yml`, `client-packages.yml` |
| Built twice, and compared | `crates/baylee-pgo`, [releasing.md](../releasing.md), "Profile-guided builds" |
| The tag builds nothing, signs, publishes | `.github/workflows/release.yml` |
| Keys in the client and in the gateway | `TRUSTED_KEYS` in `crates/baylee-update/src/sign.rs`, `scripts/server/server-release-keys` |
| How often the client looks | `crates/baylee-update/src/service.rs`, [client.md](../client/update.md), "Updating" |

</details>
