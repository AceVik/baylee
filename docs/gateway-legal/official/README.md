# The official gateway's terms of use

The terms of use of the official gateway, Baylee Sanctuary
(`https://gateway.baylee.app`). Unlike
the default terms one folder up, which any operator may serve as they are,
these are the owner's own: longer, and with the gateway's privacy notice
(Art. 13 GDPR) as their § 16.

**Where the privacy notice lives (owner, 25.11.2026).** What a party
processes is described in the documents of the party the player has the
contract with: the gateway's processing in the gateway's terms (§ 16 here),
Baylee Central's in Central's texts (`baylee-central/legal/`, the website's
`/datenschutz`). So a change to § 16 is a new version of these terms, which
every player accepts again.

German is binding, English is a translation. The text uses only the Markdown
subset the client renders (`crates/baylee-client-core/src/terms.rs`, see
`../README.md`).

## Personal details

The text names the operator as `AceVik` and refers to the legal notice
(`https://baylee.app/impressum`, kept from crawlers) for name and address
(owner, 29.12.2026). Neither stands in a file of this repository or in the
published text. The contact address is the project's own, `mail@baylee.app`
(owner, 10.12.2026), and stands in the text. Nothing else in these files is
personal.

## How a version is published

The official gateway takes its terms from the admin console (`POST
/admin/terms`, `docs/protocol.md` §"Terms of use (WG-1)"), not from
`BAYLEE_TERMS_PATH`. A version published there never changes; a new text is
a new version. `<!-- version: draft -->` marks a text that is not in force:
the gateway refuses it from a file, and it must not be published as it is.

## Versions

- **2026-10-21** (in force on the live gateway since 21.10.2026): the text
  the gateway served at `/terms` on 25.11.2026, with `[NAME]` and `[E-MAIL]`
  put in for the operator's details. It describes beta.9b: local accounts
  with passwords, guests, closed-beta keys, friends and chat on the gateway,
  reports to the feedback service.
- **draft** (25.11.2026, for the open beta 0.2.0-beta.o1; the files here
  now): the text brought to `main`. Baylee Central accounts (the gateway
  keeps no password), the closed beta over, friends, groups, personal
  messages and presence at Central, table, team and lobby chat on the
  gateway, ranked games and daily/weekly tasks, ban lists, sleeves and mats
  from the Central inventory, bug reports to Central, the new address, and
  in § 16 Central as a recipient and the right to object (Art. 21) as a
  section of its own (16.12). Before it is published, every `[OFFEN: …]` /
  `[OPEN: …]` and `[ANNAHME: …]` / `[ASSUMPTION: …]` is settled and
  removed, `[FASSUNG]`/`[VERSION]` and `[DATUM]`/`[DATE]` are filled in,
  the draft paragraph under the title goes, and the version comment becomes
  the date. The open points are listed in `docs/proposals/legal-open-beta.md`.
  On 09.12.2026 the draft gained, at the owner's request through the
  coordinator: the mana records the client writes for training (#574) in
  § 9.1, § 9.4 (their pseudonymous player key, which ties one account's
  games together without naming it, replacing the claim that every
  training extract is free of any link to an account), § 16.3, § 16.5 and
  § 16.12; the owner then decided the same day that the mana records are
  part of the contract (Art. 6(1)(b)), serving the training of Baylee's AIs
  that § 9.3 now names, with no objection, and that exported records keep
  their key (confirmed by the owner on 10.12.2026); notices from rights holders in a new
  § 14.6, with § 11.3 naming any rights holder's request; responsibility
  only for the services the operator runs in § 2.2 and § 15.4. Not legal
  advice; the owner's review is still to come.

On 10.12.2026 the audit thread changed the draft (`updated: 2026-12-10`),
checked against the code: § 8.11, § 16.6 and § 16.8 call what a hosted
seat sends its provider factual game states without reference to a person
(the seat bridge's prompts carry seat labels only, never names or the
game's id: `crates/baylee-seat/src/seat/tests.rs`, `leaks`), and say that
the provider never gets the account-to-seat mapping; § 10.7 gives reported
chat messages a limit (90 days after done, a year at most, then 30 days in
the bin) and § 16.3 the feedback service's audit log three years, both
swept by the service itself (`crates/baylee-feedback/src/triage.rs`); § 7.3
says that signing in through Central stays reserved to official clients
(Central's terms § 5) and why; the contact form and the Impressum are
baylee.app's, the gateway's start page being the way into the
administration; § 5.1 loses its note on Central's age (13 is live); the
former address is no longer named.

On 23.12.2026 the owner released these sentences, and the draft has them word for
word (`updated: 2026-12-23`): administrators follow a running game unseen (§ 6.3,
§ 16.3) and end one with a reason (§ 16.6), what the client remembers on the
device (§ 16.4), an AI opponent of the ranked ladder reports faults (§ 10.1). To
stay under the gateway's 64 KiB with its draft notes removed, the list of what is
new became shorter; nothing else changed. **Players are asked to accept them only
once a version with them is published**: on 23.12.2026 the live gateway still
serves 2026-10-21.

On 26.12.2026 the owner released that administrators who follow a game also see
its hands, libraries, sideboards and face-down cards (§ 6.3, § 16.6;
`updated: 2026-12-26`). The gateway shows them only with
`BAYLEE_ADMIN_WATCH_EVERYTHING=on`, which the official gateway sets no earlier
than the day a version with these sentences is in force. The default terms one
folder up keep their sentence: it is true while the setting is off, its default.

On 31.12.2026 the draft gained what a public profile shows of finished games
(§ 9.7, § 16.3), that a running casual game is also in the database until it
ends, and the year the gateway keeps what administrators did (§ 16.3); shown
to the owner before it is published. To stay under the 64 KiB, sentences that
only repeated another one or the law went, in both languages: that backups
serve recovery, that a new browser sign-in replaces the last, that the Baylee
account stays (§ 4.7 says it), the statutory rule in § 17.3 and one reference. `[STICHTAG]`/`[CUT-OFF]` is 14.10.2026, the day in
`replay_share_cutoff`; `[DATUM]` is the day the gateway serves 0.6.0.

The landing page shows whatever version is in force, read from the gateway
(`web/site/nutzungsbedingungen.html`, `web/site/README.md` §"The terms of
use").
