# How a gateway updates itself

[Documentation](../README.md) › Baylee in pictures

**What this is.** What happens on a gateway, the server people play on, when a
new version of Baylee is published. **For** whoever runs a gateway, and for
players who wonder what becomes of their game.

**In short.** A gateway looks for a new version by itself, checks that it is
genuine, waits for a moment when no game would be lost, and restarts. Games
that run go on afterwards. If the new version does not run well, the old one
comes back.

```mermaid
flowchart TD
    A[Ask GitHub, every five minutes] -- "a newer release" --> B[Download it, check its signature]
    B --> C[Wait until no game would be lost, a day at most]
    C --> D[Restart; running games go on]
    D -- "runs well" --> E[It stays]
    D -- "does not" --> F[The old release runs again]
```

## Two programs from one file

Whoever runs a gateway starts one program. It becomes the *supervisor*: it
starts the gateway proper and its helpers, keeps them running, and is the one
that fetches new versions. It listens on no port and never opens the database.
So the part that can replace programs talks to GitHub and to nobody else.

## Is it genuine?

A release for servers is a package with a list of its files and a digital
signature over that list. The gateway knows the public key. A package that is
not signed with the matching secret key, or in which one file differs, is not
installed. The page in the client says so, and nothing is asked of you:
anybody can publish a thing that looks like a release.

The program you started yourself is never replaced, so it knows only the keys
it was built with. The release installed since may know a newer one. Only where
that key signed a release and none of the older ones did, the page asks you for
a newer program. [The guide](../guide/gateway.md#a-newer-program-from-you) says
where it comes from and how you check it.

## Waiting for the right moment

Most games between people survive a restart. The engine writes down every
answer, the gateway stores it, and after the restart a new engine plays the
answers again. A player sees a short pause.

Some games cannot do that, or would suffer from it. The update waits for them:

- a table at which a language model plays;
- a run through the Tower or a daily challenge, two ways to play alone;
- a ranked match that is played on this gateway only.

After two hours no new game of the first two kinds begins, and no replay is
prepared. After a day the update is installed all the same; the tables it
touches are told a quarter of an hour before. In a ranked match both players
have five minutes to come back.

Where it can, Baylee Central gives a ranked match to two gateways with different
owners: one runs the table, the other plays the same game along and checks it.
Two such gateways never restart at the same time: one of them always keeps the
game.

## On trial

A new version has to prove itself on every machine: four hours with at least
one game played, or a day. If it does not start, or if it or one of its
helpers stops by itself again and again, the version before it is started, and
this gateway never tries the bad one again. The log and the page in the client
say why. What is not its fault does not count: a full disk, a database that
is away, a computer that was restarted or switched off. Only where the computer
goes down with it over and over does that speak against it too.

There is one exception. Now and then a version changes the database so that
the old one could not read it any more. There would be no way back, so such a
version is never installed by itself: the administrator is asked to make a
backup and to say yes.

## Who decides

An administrator chooses in the client, under *Administration → Server*:

| Choice | What happens |
| --- | --- |
| Install by itself | Everything above. This is the default. |
| Only tell me | A new version is named, not installed. |
| Do not look | GitHub is not asked. |

A gateway built from changed source is told of a new version but never
replaced by one. A gateway whose helpers you start yourself installs nothing.

## Read on

- [Run your own gateway](../guide/gateway.md): how to set one up.
- [How a release is made](a-release.md): where the package comes from.
- [A game, from the table to the result](a-game.md): what a record is.

<details>
<summary>Where each statement is checked</summary>

| Statement | In the code or the documents |
| --- | --- |
| Every five minutes; two hours, a day, a quarter of an hour; four hours or a day of trial | `Pace` in `crates/baylee-companions/src/supervisor.rs` |
| The supervisor's own release starts it, and judges it | `crates/baylee-companions/src/launch.rs`, `record.rs` |
| Signature and files | `crates/baylee-package`, `crates/baylee-companions/src/fetch.rs` |
| What waits, and for whom | [releasing.md](../releasing.md), "Who else takes it" |
| Games go on after a restart | `crates/baylee-gateway/src/keep/` |
| Two hosts never restart together | `crates/baylee-gateway/src/ranked/turn.rs`, [protocol.md](../protocol.md) |
| No way back: a backup and a yes | `Ready.bars` in `crates/baylee-companions/src/update.rs` |
| The three choices | `BAYLEE_UPDATES` in [environment.md](../dev/environment.md) |

</details>
