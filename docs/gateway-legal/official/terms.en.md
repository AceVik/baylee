<!-- version: draft -->
<!-- updated: 2026-12-26 -->

# Terms of Use for Baylee

Gateway at https://gateway.baylee.app · Version [VERSION] · As of [DATE]

**Draft for the open beta, not in force.** Before publishing, every [OPEN: …] and [ASSUMPTION: …] is settled and removed, and [VERSION], [DATE] and [CUT-OFF] are filled in.

This is an English translation. The German version is binding; if the two differ, the German version prevails.

## What is new in this version

- Sign-in through Baylee Central, no password on the gateway, no more beta keys and guest accounts (sec. 3.5, 4, 16.3; the numbers in brackets below are sections too).
- Minimum age 13 (5).
- Friends, groups, messages through Baylee Central; old friendships and groups on the gateway deleted (9a).
- Ranked games and tasks (9.8), ban lists of your own (6.1), sleeves and playmats from the inventory (16.3).
- Bug reports go to Baylee Central, reported chat messages to the feedback service (10). [OPEN: Before publishing, set `BAYLEE_REPORTS_TO=central` and `BAYLEE_DIRECT_REPORT_KEY` on the server; the code for it is done.]
- Backups encrypted on Google Drive (16.3, 16.6, 16.8).
- New address https://gateway.baylee.app; legal notice and contact form on https://baylee.app (2.1, 10.9).
- Mana record with a pseudonymous player key (9.1, 9.4, 16.3, 16.5).
- Hosted AI seats (8.11), maximum periods (10.7, 16.3), modified clients (7.3).
- Notices from rights holders (14.6); responsibility only for my own services (2.2, 15.4).
- Administrators can follow games (6.3, 16.6); AI opponents report faults (10.1).

## The essentials in brief

This summary is a reading aid; the numbered sections are binding.

- Baylee is a free, private fan project in beta: outages, errors and data loss are possible.
- You play with your Baylee account from Baylee Central; the gateway never learns your password.
- Play fair, in chat too: no cheating, no exploiting bugs (report them), no harassment, no bots.
- Every game is recorded in full and without time limit; fellow players see in replays what you saw unless you untick that. I do not sell data and do not track you.
- Messages to your table, your team and individual players are end-to-end encrypted, the lobby chat is not.
- You delete your data on this gateway at any time in the client.

## 1. Definitions

- **Baylee**: the project as a whole: gateway, Baylee Central, client, feedback service, source code.
- **Gateway**: the game server I run at https://gateway.baylee.app with the game processes that run games there, the start page https://gateway.baylee.app/ (way into the administration) and, where offered, the web version of the client at https://gateway.baylee.app/play/.
- **Baylee Central**: the account service, likewise run by me, at https://baylee.app with your Baylee account; its own terms of use and privacy policy apply (https://baylee.app/en/privacy).
- **Feedback service**: the service at https://feedback.baylee.app that stores reported chat messages, messages from the contact form on baylee.app and the anonymous count, and through which the administrators manage the gateway.
- **Administrators**: I and persons whom I entrust with operation, bug fixing or moderation and bind to confidentiality; currently only me.
- **Baylee account**: your account at Baylee Central. **Account**: the account on the gateway linked to it. **Legacy account**: an account created on the gateway with a username and password before 22 October 2026 (sec. 4.6).
- **Ranked game**: a game for which Baylee Central pairs two accounts and whose result counts in the rating at Baylee Central. **Task**: a daily or weekly task from Baylee Central whose game is played on the gateway.
- **House AI**: the computer opponents and stand-ins the gateway provides. **Table**, **seat**, **spectator**: a room in the lobby where a game is played; a place at it; someone following a game without taking part.
- **AI seat**: a seat at which a language model plays. **Seat bridge**: the helper program that connects an AI seat to the language model; except for hosted AI seats it runs on your device. **Hosted AI seat**: an AI seat whose seat bridge and model access I run (sec. 8.10).
- **Chair ticket**: a short-lived one-time key with which a seat bridge takes a seat. **Seat token**, **connection ticket**: keys for a game, lobby, spectator or chat connection.
- **Record**: the complete log of a game (sec. 9). **Replay**: a view recalculated from it (sec. 9.7). **Report**: a bug, crash or idea report or a reported chat message (sec. 10). **Chat**: table, team and lobby chat (sec. 9a); **device** (in chat): an installation of the client with its own chat keys for your account.
- **Content**: everything you store on the gateway or send through it (names, decks, ban lists, notes, images, chat messages, report texts). **Client**: the program you play with (desktop, mobile, browser).

## 2. Operator, scope and conclusion of the contract

**2.1 Operator.** AceVik runs the gateway and the feedback service as a private individual, free of charge and not commercially ("I"). You can reach me at mail@baylee.app and through the contact form at https://baylee.app/en/contact. Name and address are in the legal notice: https://baylee.app/impressum.

**2.2 Scope.** These terms govern your use of the gateway and the feedback service. For your Baylee account and everything at Baylee Central (friends, groups, personal messages, online status, rankings, tasks, inventory), its terms and privacy policy apply. Other people's gateways, forks (copies and adaptations of Baylee), servers and websites are run by others on their own responsibility under their own terms; I do not control them. I am responsible only for services and programs that I run or publish myself (this gateway, the feedback service, Baylee Central), and only those can I change or take offline. When you play offline against the computer, only the licences under sec. 14 apply; for a report or the anonymous count, sec. 10 and 16.

**2.3 Conclusion of the contract.** The contract of use is concluded when you accept these terms in the client with "Accept & continue". The client asks at your first sign-in and after every change; you can accept only after the whole text has been displayed. Baylee Central stores which version you accepted and when.

**2.4 Free of charge.** Use is free: no paid features, no in-game purchases, no ads; I will not ask you for any payment.

**2.5 Relationship to the software licence.** Baylee's software is under the GNU Affero General Public License 3.0 (sec. 14.4). These terms do not restrict your rights under it; they only govern the use of my gateway.

**2.6 Availability of the text.** The current version is shown by the client and delivered by the gateway as a data record at https://gateway.baylee.app/terms.

## 3. The service and its beta phase

**3.1 What is offered.** The gateway lets you play an implementation of the rules of a trading card game online: against people, the house AI or with AI seats, with lobby, tables, deck management, ban lists of your own, card texts and images, spectating, replays and chat, and it plays out ranked games and games of tasks that Baylee Central arranges.

**3.2 Beta.** Baylee is in its beta phase. This means in particular:

- Features may be incomplete or faulty, cards or rules implemented wrongly; they may change, be added or be dropped.
- Data, including decks and settings, may be lost or reset; I tell you about resets beforehand where possible.
- Running games may break off.

Back up important decks with the deck builder's export function.

**3.3 No entitlement to availability.** I provide the gateway voluntarily; there is no entitlement to availability, performance or function (sec. 11).

**3.4 Versions.** Client and gateway must match in version. The gateway may turn away an outdated client.

**3.5 Access.** I may allow, restrict or exclude the sign-up of new accounts; existing ones are unaffected. The gateway does not admit guests without a Baylee account (sec. 4.5).

**3.6 Third-party offerings.** Card data and images come from Scryfall, downloads and source code are on GitHub, and for your own AI seats you use providers of your choice. Their terms apply; I have no influence over them. I choose the provider of a hosted AI seat (sec. 8.10).

## 4. Baylee account and legacy account

**4.1 Baylee account.** You sign in with your Baylee account, which you create at Baylee Central (https://baylee.app). Baylee Central manages the sign-in name, password and an optional e-mail address; the gateway does not receive them. At sign-in, Baylee Central confirms your Baylee account to the gateway and gives the display name with tag ("Name#1a2b") under which others see you. The gateway keeps its own linked account for this.

**4.2 Names.** All names (display, table, deck, ban list and AI seat names) must comply with sec. 7.

**4.3 Personal use.** Your account is personal; you may not sell, rent or pass it on. Several accounts are allowed as long as you do not use them to evade blocks or limits or to manipulate results or rankings.

**4.4 Security.** For the security of your Baylee account (password, recovery code), the terms of Baylee Central apply. A sign-in on the gateway stays valid for 12 hours and is extended with use; if your session at Baylee Central ends, it ends here too. Report misuse of your account to me.

**4.5 No guests.** This gateway does not admit guests without a Baylee account (sec. 4.1). Only a new version of these terms can change that.

**4.6 Legacy accounts.** A legacy account signs in through Baylee Central and moves there at its first sign-in; settings, decks and version history go with it. On the gateway it remains under its display name and tag, linked to your Baylee account. The gateway has no longer stored a password since 19 November 2026; what Baylee Central keeps for legacy accounts not yet moved, and for how long, is described in its privacy policy.

**4.7 Deleting your data.** You delete your data on this gateway at any time in the client under Settings → "Delete account". In one step the following are deleted: account and sign-ins here, decks with version history, ban lists, settings, claims on uploaded images (an image without another claim together with its file), chat devices, blocks from the time before Baylee Central, undelivered messages from and to you, and replay archivings. Your seats are vacated, and the house AI plays a running game to the end. What remains is in sec. 16.10. You delete your Baylee account at Baylee Central; if you delete only that, your data stays here until you delete it or ask me, and you can no longer sign in: delete it here first. If you cannot use the client, write to me with your display name and tag; I may ask for proof that the account is yours.

## 5. Minimum age and minors

**5.1** Baylee is intended for people aged 13 and over; younger children may not use the gateway. Baylee Central requires the same for the Baylee account.

**5.2** If you are not yet 18, you need the consent of your parents or other legal guardians for these terms.

**5.3** If you are not yet 16, you may send crash reports that rest on consent (sec. 10.5) only with a parent's consent (Art. 8 GDPR).

**5.4** I do not check age. If I learn that an account belongs to a child below the age limit, I may delete it.

## 6. Your content and rights in it

**6.1 What it includes.** Content includes in particular names of tables and AI seats, table passwords, decks (with names, description, card notes), ban lists (with names, remarks), uploaded sleeves and playmats, chat messages, and the texts and window images of reports.

**6.2 Your rights stay yours.** You keep all rights in your content and grant me only the simple, free, non-transferable right to store, reproduce and display it as far as operation requires; for images also to crop, shrink and re-encode them, show them to fellow players at your table and deliver them under their image address. I may use a reported chat message for moderation. The right ends with deletion; copies in backups and caches disappear when they expire. For reports, 10.6 also applies.

**6.3 Who sees what.** All signed-in users find your account by "Name#tag" and see display name and tag. In the lobby they see open and running tables with table name, host, names and deck names of those seated, game duration, number of spectators and the provider of a hosted AI seat. Fellow players see what the rules show them, and your sleeves and playmats. If the host chooses one of your ban lists, everyone at the table sees its name and cards, never whose it is; others see only that the table has a ban list. If the host allows spectators (the default), any signed-in user can watch, even at a table with a password, and sees the names of those seated and the open table, nothing hidden. Administrators can follow a running game even if the host allows no spectators, and the table learns nothing of it. Unlike spectators, they also see every hand, library and sideboard and what lies face down, but no chat; nobody else is shown any of it. Whoever sat with you sees in replays your current display name with tag, the game and your hidden cards (sec. 9.7). Nobody else sees your decks, except in a game an administrator follows. Uploaded images can be fetched by anyone with the address, even without signing in; browsers and caches may keep them for up to a year. What friends see through Baylee Central is in sec. 9a.1.

**6.4 Your assurance.** Upload only images and use only texts in which you hold the necessary rights. Images may not show recognisable persons without their consent or third-party marks or logos you may not use. Content, chat messages included, may not violate laws or sec. 7.

**6.5 Deleting.** You delete decks and ban lists in the client. An uploaded image is deleted once no account claims it any more, at the latest with your data on the gateway; I remove individual images on request. For chat see sec. 9a.4.

**6.6 Reporting unlawful content.** If you consider content unlawful or in breach, write to me at mail@baylee.app where it is and why; you report a chat message in the client (sec. 10.8). I examine every report promptly.

**6.7 Removal by me.** I may remove or block content that is unlawful or violates sec. 7; sec. 12 governs the procedure.

## 7. Conduct and fair play

**7.1 Respect.** Do not harass, threaten or insult anyone. Prohibited in particular are hate speech, discrimination, sexual or pornographic content, glorification of violence and unconstitutional symbols, also in names, decks, images, chat messages or reports.

**7.2 No deception.** Do not impersonate another person, not me either, nor a representative of Wizards of the Coast or Scryfall.

**7.3 Fair play.** Do not gain an unfair advantage. Prohibited in particular are spying out or passing on hidden information, falsifying moves, making arrangements to the detriment of others outside the teams (also in chat) or throwing games to falsify results or rankings. You may use modified clients under the AGPL, but not for such an advantage or to evade limits; for signing in through Baylee Central, sec. 5 of its terms applies.

**7.4 Report bugs and loopholes, do not exploit them.** Do not exploit errors in the rules or the program; report them through the report form or to mail@baylee.app. Report security vulnerabilities only to me and publish them only once I have had reasonable time to fix them. Anyone who reports a vulnerability in good faith does not breach these terms as long as they retrieve no one else's data, harm no one and test no more than necessary.

**7.5 Automation.** Play yourself. Bots, scripts and automated play are not allowed, except for the house AI and the app's AI seats (sec. 8); in ranked games you play exclusively yourself. Also prohibited is creating accounts or sending messages automatically and retrieving or redistributing data in bulk through the gateway.

**7.6 Technical integrity.** Do not attack the gateway: no overloading, no evading limits, no trying other people's credentials, no access to other people's accounts, no passing the gateway on to third parties.

**7.7 Keys and tickets.** You do not pass on seat tokens, tickets, sign-ins and game links containing a seat token; a chair ticket belongs only to your own seat bridge. You give table passwords only to people you invite to your table.

**7.8 No commercial use.** No commercial use, such as selling accounts or seats.

**7.9 Consequences.** Breaches can lead to measures under sec. 12.

**7.10 Chat.** In chat, sec. 7.1 to 7.3 apply equally. Also prohibited are spam, advertising and commercial offers, passing on other people's personal data without their consent, asking for passwords or credentials, evading a block (for example with another account) and knowingly false reports. I mostly act only on a report (sec. 10.8).

## 8. House AI, AI seats and seat bridges

**8.1 House AI.** The gateway provides computer opponents. If you leave a running game or your connection drops, the house AI plays your seat after the reconnection period until you return; its moves count as yours. In a ranked game you forfeit if you leave deliberately or your thinking time runs out; if only your connection drops, you have a reconnection period; if both drop, the game ends without a winner.

**8.2 AI seats.** The desktop client can, through the seat bridge on your device, put a language model on a seat at your table. You choose the provider (for example Anthropic, an OpenAI-compatible interface or an AI command-line tool with your subscription). For hosted AI seats, sec. 8.10 to 8.12 apply instead of 8.3 to 8.8.

**8.3 Your contract with the provider.** You need your own account and, where applicable, your own key with the provider. I am not a party to this contract. You bear the costs and must comply with the provider's terms, including on automated play with your subscription.

**8.4 Keys.** Your provider keys stay on your device (the operating system's key store or an environment variable, never the settings file) and go only to the provider's address for which they are stored, never to the gateway or to me. You are responsible for your device.

**8.5 Costs and caps.** The client offers spending caps per game, day and month and a spending ledger. They are estimates, not a guarantee; only your provider's billing is authoritative. If the seat bridge is killed, its reservation counts in full. I do not reimburse costs at your provider (sec. 15).

**8.6 What goes to the provider.** The seat bridge sends the model what your seat sees: board, your hand, the list of your deck, your seat's game log and the current question. Other players appear only as "P1", "P2" etc.; no game identifier, nothing hidden from your seat. If a profile of your seat bridge is set up that way, it also asks Scryfall about cards and their rules notes, with the card name only. You initiate this; the provider processes it on its own responsibility, possibly outside the EU (for example in the USA or China).

**8.7 Your responsibility.** An AI seat plays on your behalf. Its name begins with "LLM-", and table and record name you; sec. 7 applies to its behaviour as if you had played yourself.

**8.8 Chair tickets.** For an AI seat your client fetches a chair ticket that is valid only once and only briefly (by default 120 seconds) and that it hands to your seat bridge.

**8.9 What the record notes.** The record notes who answered a seat: a human, the house AI, a script or a language model with provider, model identifier and thinking level, also for hosted AI seats; it never contains a key, profile names or instruction text.

**8.10 Hosted AI seats.** The host of a table can choose a hosted AI seat: a language model that I run with a seat bridge on my server and through my own access to the provider, without you needing a key. For each model I decide whether all accounts may use it, only enabled ones or nobody. I decide which models I offer; there is no entitlement to them. I bear the costs.

**8.11 What goes to the provider with a hosted AI seat.** As in sec. 8.6, the seat bridge sends the provider only the game state as this seat sees it, plus seating order and teams, life points and card counts of all seats, piles and open zones, rules texts of the cards and the moves of all seats since the last question. Not transmitted are names, usernames, account identifiers, IP addresses, players' language or location, other people's decks and hidden cards, and chat messages; the requests come from my server. These are game states without reference to a person: the provider cannot identify any player and never receives the mapping of account to seat (sec. 9.1). The room at the seat shows the provider before anyone is ready; whoever does not want that leaves the table beforehand. I initiate this transmission; the provider may be based anywhere, also outside the EU, and keeps data under its own terms.

**8.12 Whom a hosted AI seat stands for.** It plays for the host who ordered it: its name begins with "LLM-", and table and record name the host. If its model is overloaded or at its limit, another model of the same provider, chosen by me, plays on, also from the start; only if that is not possible either does the house AI play the seat.

## 9. Records, replays, analysis and training

**9.1 What is recorded.** Every game on the gateway is recorded in full: starting position with all decks, every move in order, all hands and libraries, hidden cards included, and the information under sec. 8.9. The record names no names (numbered seats). Separately I store which account sat in which seat or for whom a seat bridge played, and for the list of replays details such as result, number of moves and, per seat, whether a human, the house AI or a model played.

In addition, in every game on the gateway the client writes down for your seat how you pay mana (mana record): which payment it suggested to you, which sources and hand cards you had, what you tapped, chose and corrected, times in milliseconds from the start of the record, which lines of the record resulted from it, the version of the client and of the suggesting program part and, if Baylee Central has shown it one, your Elo number. The gateway adds a player key (sec. 9.4), the number of your games recorded so far, the kind of seat and the version of these terms under which it accepts the record, and accepts it only if you have accepted the current version. It contains no names, chat or free text. It serves the training of Baylee's AIs and is part of this contract: by accepting you agree; without agreement you cannot play on the gateway; you cannot turn it off.

**9.2 Hidden information.** Nobody at the table receives the record. Apart from my analysis (sec. 9.3) it goes only to a game process calculating a replay (sec. 9.7) and, with all hands, to Baylee Central when someone who sat in the game sends a report about it (sec. 10.2).

**9.3 What I use records for.** Internally, to find bugs, check the rules implementation, balance decks and cards and develop and train Baylee's AIs, such as the house AI and the mana AI (it learns how people pay mana). For this I use the whole record; shares (9.7) concern only what other players see.

**9.4 Pseudonymised, not anonymous.** As long as it is stored which account sat in which seat, a record is pseudonymised, not anonymous. For balancing and training I use only extracts of the game content without account identifiers and names; the mapping of account to seat never goes in. The extract of a mana record does carry a pseudonymous player key: a value the gateway forms from your account identifier with a secret key and that is the same for all your games. The secret key does not leave the gateway; whoever had it and your account identifier could attribute you, which I do not do. If you delete your data, your account identifier in the mapping of account to seat is deleted (also for seat bridge seats playing for you) and your player key in stored mana records is emptied; the game remains as a game between numbered seats. Extracts already exported keep the player key (sec. 16).

**9.5 Retention.** I do not delete records but keep them without time limit. If you archive a game, it disappears only from your list of replays ("Archived"); the record, your fellow players' lists and your share remain; your rights under sec. 16.9 remain unaffected.

**9.6 Games on your device.** If you play against the computer in the client without a gateway, the client stores the last 20 such games only on your device. They leave it only if you expressly attach them to a report.

**9.7 Replays.** You can view again, in the client, every game on the gateway in which you sat, also on another device; the gateway recalculates it with each request and does not store it. It shows your seat as you saw it. Another seat shows only what was open, unless it is shared or belongs to the house AI or an AI seat; then it shows what that seat saw (hand, deck list, what it was allowed to look at, face-down cards, its game log, its automatic answers), never clocks, chat or the rest of the order of its library, and may show the hands of further shared seats. What a shared seat was allowed to see of your cards can appear in its replay even if you do not share. Your share is on by default for games since [CUT-OFF] and off for older ones; you change it per game in the dialog at the end or later in the list, with effect for later replays; it remains if you delete your data on the gateway.

**9.8 Ranked games and tasks.** Baylee Central assigns you a ranked game; for that the gateway receives the assignment identifier, the format and the two accounts. You submit a deck, which cannot be changed afterwards; the gateway checks it, forms a check value and has Baylee Central confirm it. At the end it reports the result to Baylee Central; Baylee Central keeps and publishes the rating under its terms. For a task it reports the result and the measured playing time of that attempt. Both games are recorded like any other (sec. 9.1 to 9.5). Once play starts, Central shows your opponent the submitted deck name and its leaderboard figures. The submitted deck list stays hidden.

## 9a. Chat on the gateway

**9a.1 What there is.** On the gateway you write to your table, your team and, if they allow it, to individual players (whisper). In the lobby there is also the public lobby chat for all signed-in users. It is not encrypted; everyone connected and I can read it. The gateway keeps its last 50 messages in memory until it restarts. Friends, friend requests, blocks, groups, personal messages and online status are offered by Baylee Central (its terms apply). With "Show friends which table I'm at" (on by default; Settings → Chat & Privacy), your client tells Baylee Central, while you sit at a table without a password, the gateway's address, the game identifier, the table name and the number of occupied places; there you also set who may whisper to you.

**9a.2 End-to-end encryption.** The content of every message except in the lobby chat (text, card references, mentions) is encrypted on the sender's device for the recipients' devices and decrypted only there. The gateway stores only encrypted data and has no key for it; I can therefore neither read nor hand over the content of your messages, except a message someone reports (sec. 10.8). This holds as long as the devices being encrypted for belong to the people in the conversation: the gateway manages the directory of device keys for table chat, and a manipulated server could add a foreign device and read new messages. Your client therefore shows every new device; with the safety number you verify it.

**9a.3 What I see nonetheless.** Only the content is encrypted. The gateway stores each account's devices (random identifier, public keys, operating system family, when set up and last connected) and, for each message until delivery, which account sent it from which device to which conversation, when and how large it is; in memory, who is connected and at which table, and invitations to tables. From this one can tell who writes to whom and when. Friendships, requests and groups from the time before the move to Baylee Central have been deleted by the gateway together with the undelivered messages of those groups. Blocks from that time remain stored until you delete your data on the gateway or ask me to delete one. Whoever may write to you sees the public keys of your devices with operating system family and set-up date.

**9a.4 Storage and deletion.** The gateway keeps a message encrypted only until every recipient device has fetched it, at most 14 days. It stores no history; that lies encrypted on your devices, by default 30 days (adjustable under "Keep chat history on this device"). Delivered messages stay on the recipients' devices even if you delete them on yours or delete your data. Backups may contain undelivered messages, still encrypted, for at most 14 days (sec. 16.3).

**9a.5 Your devices.** The client keeps a device's chat keys encrypted on the device and in your encrypted account at Baylee Central, which only you can open. Whoever uses your unlocked device can read and write in your name. If you lose a device, remove it from another one under Settings → Chat & Privacy and change your password at Baylee Central. Messages are signed by the device; a recipient can prove that one came from your device. Up to 5 devices per account.

**9a.6 Who receives messages.** Table and team messages go to the accounts that, when sending, sit at this table or in this team. Spectators, the house AI and AI seats, hosted ones too, receive none. Chat never reaches game processes, records, replays, the training of Baylee's AIs or reports, except a reported message (sec. 10.8).

## 10. Bug reports and feedback

**10.1 Voluntary.** You send reports only when you press "Send" in the report form. The client sends crash reports only after you have agreed to that once. If an AI opponent of the ranked ladder notices a fault of the program, it reports it by itself: with the id of the game, the turn, the cards involved and its description, without your name. The client tells you so before the game begins.

**10.2 Contents.** A report always contains the kind of report, your text, the client version and, if you write it at a table, the game identifier; the gateway adds the record of that game if you sat in it, with the hidden cards of all fellow players but without names. If your text refers to cards or players, the report notes which card and which seat is meant. Further details are added if their box is ticked when sending. At first all are ticked; what you untick stays unticked on this device, only the record of a game of your own is ticked anew for every report, unless you chose "Never offer". "Show what is sent" shows everything beforehand:

- System and hardware: operating system, processor count, graphics card, window size, language.
- The table as you see it, without hidden information and player names.
- Your game log: in English, with you as "You" and the others as "Player A", "Player B" etc.
- Settings: language, display, volume, number of saved gateways, key bindings and automation; never username, addresses or keys.
- Image of the Baylee window: only the client's window when the form is opened, never the screen or other programs; it may show other players' names.
- The record of a game your client ran itself; only for this one report and only after a further prompt.

A report never contains sign-in and seat keys; the client checks this before sending.

**10.3 Pseudonym and recipient.** The gateway forwards the report to Baylee Central with a pseudonym instead of your account, where the administrators process it. The pseudonym is a hash of your account identifier formed with a secret key. Name, username, e-mail address, IP address and sign-in keys do not go with it, but the gateway's name, address and version do.

**10.4 Reports without signing in.** If you are signed in at no gateway, the client sends the report to this gateway, which forwards it without an account to Baylee Central; beforehand the client shows beforehand where it goes and what it contains. It uses a random device identifier that lies only on your device; only a hash of it, formed with a secret key, is passed on. The gateway counts your IP address for an hour in memory against abuse, without storing it.

**10.5 Basis, unticking and withdrawal.** Crash reports rest on your consent, which the client asks for once; you withdraw it in the form or under Settings → "Crash reports", from the next crash. You can untick the other details under sec. 10.2 before sending; they do not rest on consent. I delete sent reports on request.

**10.6 Reports stay with me; ideas.** Reports stay with me and the persons under 16.6 and are not published. I may follow work on a bug publicly, for example in a ticket on GitHub, only with a neutral technical description that an administrator writes himself, never with your report text, pseudonym, player names, records, window images or other information about persons. I may implement ideas from reports free of charge; there is no claim to implementation or payment.

**10.7 Retention.** A report at Baylee Central is deleted 90 days after it is resolved, at the latest after three years; a deleted one lies in the recycle bin for another 30 days. Who processed it when and how stays noted, never its content. The feedback service deletes a reported chat message 90 days after it is resolved, at the latest one year after receipt, earlier on request or by an administrator; it then lies in the recycle bin for another 30 days. Reports are not deleted automatically with your data on the gateway.

**10.8 Reporting chat messages.** With "Report message", your client sends exactly this one message, with the key that opens only it, and your remark to the gateway. The gateway checks the sender's signature and that the key opens exactly this text, and forwards it as a report to the feedback service: text, remark, kind of conversation, time sent, result of the check, for table and team messages the game identifier, and a pseudonym under sec. 10.3 for you. Other messages and your history do not go with it. By reporting you disclose this message to me. If the check succeeded, the report names the sender with his tag; otherwise it does not name him, and never you. Otherwise 10.6 and 10.7 apply.

**10.9 Contact form.** You can write to me through the contact form at https://baylee.app/en/contact; the feedback service receives the message and deletes it 90 days after it is resolved, at the latest one year after receipt (more in Baylee Central's privacy policy).

**10.10 Anonymous count of offline games.** While the client itself runs a game against the computer, it sends the feedback service, if it knows one, a random number once a minute. It is generated anew for each game, held only in memory and says nothing about you. The feedback service keeps it until 150 seconds after the last signal and counts your IP address for an hour against abuse. On by default; off under Settings → Privacy & Data with "Send anonymous usage count".

## 11. Availability, maintenance, changes and discontinuation of the service

**11.1 Maintenance.** I may interrupt the gateway at any time for maintenance, updates and restarts. I announce longer planned interruptions where possible.

**11.2 Changes to the service.** I may change, restrict or remove features if there is an objective reason, such as further development, security, bug fixing or requirements of laws, Wizards of the Coast or Scryfall; I take your interests into account.

**11.3 Discontinuation.** I may discontinue the gateway entirely. As a rule I announce this at least two weeks beforehand in the client or on the gateway. Without advance notice only for good cause, such as a security situation, an order of an authority or court or a request from Wizards of the Coast or another rights holder.

**11.4 Blocked cards.** I may block individual cards on the gateway permanently or for a time, for example if implemented wrongly; the client shows them with the reason. A deck with a blocked card cannot take a seat at any table; running games and offline play are not affected.

**11.5 Ending running games.** I may end a running game for an objective reason, such as a bug, a breach of sec. 7 or urgent maintenance. Everyone at the table sees the reason; nobody wins or loses, and the record ends there.

## 12. Blocking, deletion and termination

**12.1 By you.** You can end the contract at any time by deleting your data on the gateway: in the settings (sec. 4.7) or, when a new version of these terms is shown to you, directly there (sec. 13.4).

**12.2 Ordinary termination by me.** I may terminate an individual account with two weeks' notice if there is an objective reason.

**12.3 Measures for breaches.** If you breach these terms or laws, I may respond appropriately and in stages: notice or warning, removal of content, ending a running game (sec. 11.5), temporary or permanent block, deletion of the account on the gateway and termination for good cause; I take into account the severity, frequency and fault of the breach and your legitimate interests.

**12.4 Procedure.** Before a block or deletion I warn you and let you comment, where possible and reasonable. A block states its reason and, if time-limited, its end; the client shows both at sign-in. Write to me at mail@baylee.app to object to a measure; I examine it and answer you.

**12.5 Immediate measures.** I may act without prior warning in the case of attacks on the gateway, manifestly unlawful content, serious harassment or if harm to others is imminent.

**12.6 Consequences.** When an account is deleted, sec. 4.7 applies accordingly; I cannot restore deleted data. During a block you cannot sign in to the gateway, join a table or chat there. A block on this gateway does not affect your Baylee account at Baylee Central or other gateways.

## 13. Changes to these terms

**13.1 Reasons.** I may change these terms if there is an objective reason, in particular changed laws or case law, new or changed features, security requirements, closing loopholes and possibilities of abuse, or clarifications.

**13.2 Limits.** I do not change the main obligations of the contract unilaterally to your disadvantage. Use stays free, and I do not shift the balance of rights to your detriment.

**13.3 Procedure.** Every new version bears a date and begins with the overview "What is new in this version". At your next sign-in the client asks you to accept it. A change takes effect only with your acceptance; silence never counts as consent. Until then you cannot play on the gateway. Pure corrections that do not change the content (for example typos) I may make without new acceptance.

**13.4 Declining.** You can decline a new version without costs or disadvantages beyond losing access. You can then delete your data on the gateway directly there with "Delete my data on this gateway" (what sec. 4.7 names is deleted; your Baylee account remains); with "Later (leave this gateway)" you merely leave the gateway. As long as you neither delete nor accept the new version, the previous version applies to your account; I may then terminate the contract under sec. 12.2.

## 14. Third-party rights, licences and notices

**14.1 Fan content.** Baylee is unofficial fan content. The notice under Wizards of the Coast's Fan Content Policy reads:

"baylee is unofficial Fan Content permitted under the Fan Content Policy. Not approved/endorsed by Wizards. Portions of the materials used are property of Wizards of the Coast. ©Wizards of the Coast LLC."

Baylee is not affiliated with Wizards of the Coast.

**14.2 Wizards' rights.** Card names, rules texts, card images and symbols belong to Wizards of the Coast. You acquire no rights in them and use them only within the game on the gateway. If Wizards of the Coast restricts the use of its intellectual property in fan content, I must adapt or discontinue the service (sec. 11).

**14.3 Scryfall.** Card data and images are provided by Scryfall (https://scryfall.com). Scraping and redistributing them through the gateway is prohibited (sec. 7.5).

**14.4 Source code.** Baylee's software is free software under the GNU Affero General Public License, version 3 (AGPL-3.0-only). The client and the gateway state where the source code of the running version is at https://gateway.baylee.app/source; currently https://github.com/AceVik/baylee.

**14.5 Further licences.** The client contains third-party works under their own licences: fonts under the SIL Open Font License 1.1, music under CC0 and public-domain pieces, deck lists from MTGJSON under the MIT licence. Details are in the NOTICE files shipped with the client.

**14.6 Notices from rights holders.** Anyone who believes that something on the gateway, in the feedback service or in another service I run infringes their rights can write to me at mail@baylee.app or through the contact form at https://baylee.app/en/contact: what is affected and where, which right is allegedly infringed and how I can reach them. I examine every notice promptly; if it is comprehensible, I take what is objected to offline without delay or block access, if necessary before final clarification, and adapt the service under sec. 11. For forks and other people's gateways, turn to their operators.

## 15. Liability

**15.1 Unlimited liability.** I am liable without limitation for intent and gross negligence, for injury to life, body or health, under the German Product Liability Act, to the extent of any guarantee I have given, and where I have fraudulently concealed a defect.

**15.2 Slight negligence.** For slight negligence I am liable only if I breach an essential contractual obligation, that is, an obligation whose fulfilment makes the proper performance of the contract possible in the first place and on whose fulfilment you may regularly rely. Liability is then limited to the damage typical for the contract and foreseeable when it was concluded. Otherwise, liability for slight negligence is excluded.

**15.3 Free of charge.** Baylee is free. Where the law provides for milder liability for services rendered free of charge (compare §§ 521 and 599 of the German Civil Code, which limit liability to intent and gross negligence), that remains unaffected.

**15.4 Data and third-party services.** Section 3.2 describes the risks of the beta. I am not responsible for third-party services you use yourself, such as the providers of your AI seats, Scryfall or GitHub, or for their costs. The same applies to services and programs I do not run or publish myself (section 2.2), such as other people's gateways, forks and copies of Baylee; they are not part of my service, and I do not adopt their content as my own. Section 15.1 remains unaffected.

**15.5 Your liability.** You are liable for your content and conduct under the statutory provisions.

## 16. Privacy information under Art. 13 GDPR

**16.1 Controller.** The controller for the gateway and the feedback service is AceVik, reachable at mail@baylee.app; name and address are in the legal notice (sec. 2.1). I have not appointed a data protection officer (no obligation). For Baylee Central, its privacy policy applies (https://baylee.app/en/privacy).

**16.2 Accepting is not consent.** By accepting these terms you do not consent to any data processing; this section only informs. Consent exists only for crash reports (sec. 10.5).

**16.3 What I process, why and on what basis.**

- **Account:** random identifier, identifier of your Baylee account with time of linking, display name with tag (taken over at every sign-in), language, time of creation, chat settings (who may whisper to you, whether friends see your table), enablements of hosted models with time and administrator; for legacy accounts, username and possibly e-mail address from an earlier version, no password or password hash. Purpose: sign-in, operation of the game. Basis: Art. 6(1)(b) GDPR. Duration: until you delete your data on the gateway.
- **Acceptance of these terms:** Baylee Central stores version and time; at each sign-in the gateway learns only whether it is the current one. Purpose: proof of acceptance. Basis: Art. 6(1)(f) GDPR. Duration: as long as your Baylee account exists.
- **Sign-ins:** hash of the sign-in key, account, expiry (12 hours, extended with use); in memory, for sign-in through Baylee Central its identifier and a hash (without renewal at most one hour), identifiers of ended sessions without an account (a good hour and a half), for ranked games a sign-in limited to the game, connection tickets (by default at most 45 seconds) and chair tickets (by default at most 120 seconds) only as a hash. I do not store IP address and time of last sign-in. Basis: Art. 6(1)(b) GDPR.
- **Decks, ban lists, settings:** decks (name, format, description, card list, notes, version history), own ban lists (name, format, cards, remarks), settings (such as key bindings, automation, display, sound). Basis: Art. 6(1)(b) GDPR. Duration: until you delete them or your data on the gateway.
- **Sleeves and playmats:** uploaded image, re-encoded without metadata, and uploading account, as long as an account claims it. For a sleeve or playmat from your inventory at Baylee Central, Baylee Central allows the gateway to show it to the others at the table in this game; the release and image details stay in memory until the end of the game. Basis: Art. 6(1)(b) GDPR.
- **Tables and running games:** only in memory: who sits where, deck name and deck copy, table name, hash of the table password, the table's ban list without owner, whether spectators are allowed, who is watching (only the number is shown; administrators who follow a game under sec. 6.3 are not counted in it); a waiting table at most 2 hours, a finished game 1 hour after the end. The game process receives names, decks and moves and ends with the game. Basis: Art. 6(1)(b) GDPR.
- **Ranked games and tasks:** what sec. 9.8 names, plus which game belongs to which assignment or attempt. Purpose: play out the game, report the result. Basis: Art. 6(1)(b) GDPR. Duration: the game like its record (sec. 9.5); the gateway deletes the assignment as soon as Baylee Central has accepted the result.
- **Chat on the gateway:** what sec. 9a names; in memory until restart: who is connected and their tables, invitations to tables (10 minutes), the last 50 lobby chat messages with display name and tag. Purpose: chat. Basis: Art. 6(1)(b) GDPR. Duration: devices until you delete them or your data on the gateway; blocks and messages under sec. 9a.3 and 9a.4.
- **Records and replays:** sec. 9, with the mapping of account to seat, archivings and shares (sec. 9.7). Purpose: bug finding, rules checking, balancing, development and training of Baylee's AIs, replays. Basis: Art. 6(1)(f) GDPR (my legitimate interest: a game with few bugs, well balanced, with good computer opponents; for sharing, your fellow players' interest in following their games, and you object by unticking); for replays, archivings, ranked games and tasks (b). Duration: without time limit; the mapping and archivings end with deletion of your data on the gateway.
- **Mana records:** what sec. 9.1 names, with player key and number of your games recorded so far (sec. 9.4). Purpose: development and training of Baylee's AIs, such as the mana AI (sec. 9.3). Basis: Art. 6(1)(b) GDPR (part of the contract, sec. 9.1). Duration: like their game (sec. 9.5); the player key until deletion of your data, in exported extracts without time limit (sec. 9.4).
- **Hosted AI seats:** what sec. 8.11 names, to the model's provider. Basis: for the host Art. 6(1)(b) GDPR, for the others at the table (f) (my legitimate interest: computer opponents with language models without a key of their own).
- **Reports:** as in sec. 10, reported chat messages included. Basis: for crash reports your consent (Art. 6(1)(a) GDPR), otherwise Art. 6(1)(b) and (f) GDPR (processing the report, bug fixing, moderation); for fellow players' game data in an attached record and for the sender of a reported message Art. 6(1)(f) GDPR. Duration: sec. 10.7.
- **Moderation:** on the account, reason, start, end and administrator of a block until the next block, lifting or deletion of your data on the gateway. Every measure, an enablement too (8.10), is logged with time, administrator, kind, identifier of account, game or card and end of a block, never with a reason: in the server log at most 14 days, in the feedback service's audit log at most three years. Basis: Art. 6(1)(b) and (f) GDPR (safe, fair operation; proof of my measures).
- **Contact form:** sec. 10.9. Purpose: answer your enquiry. Basis: Art. 6(1)(f) GDPR, for questions about your account (b). Duration: 90 days after it is resolved, at most one year.
- **Anonymous count:** sec. 10.10. Purpose: know how much is played offline. Basis: Art. 6(1)(f) GDPR. Duration: 150 seconds, the IP address one hour, both only in memory.
- **Protection against abuse:** counters for wrong table passwords, reports, chair tickets, chat functions, replays, card images, sign-in to the administration, contact form and anonymous count, by IP address or account depending on purpose, only in memory and only for the time window (one minute to one day depending on purpose). Basis: Art. 6(1)(f) GDPR (my legitimate interest: security of accounts, availability).
- **Server logs:** operating messages such as game identifiers, seat numbers, counts and error messages; no line names usernames, display names, e-mail address, IP address, keys, chat contents or conversations, an account's identifier only in lines about administrators' measures. The upstream web server keeps no access log. Basis: Art. 6(1)(f) GDPR (operation, bug finding, defence against attacks). Duration: at most 14 days (system journal and the operating system's log files).
- **Backups:** databases of gateway and feedback service and uploaded images I back up regularly for recovery after a failure, encrypted on the server (only I have the key) and stored on Google Drive (sec. 16.6, 16.8). Undelivered chat messages and messages from the contact form stay in the backups for at most 14 days, everything else for at most 12 months; I do not back up logs and sign-in sessions. Backups serve only recovery. Deleted data may still be contained until then; if I restore one, I delete the accounts deleted since again. Basis: Art. 6(1)(f) GDPR (my legitimate interest: availability and recoverability, Art. 32(1)(c) GDPR).
- **Statistics:** the gateway counts how many players are online and how many tables are waiting or running (shown to signed-in users) and reports these counts to Baylee Central for its directory of gateways, without identifiers and names.

**16.4 On your device.** The client stores on your device: settings and language, sign-in name, gateway list, report selection, accepted version per gateway, decks, cache for card texts and images, possibly a crash file, records of your own offline games, a random device identifier for reports, settings and spending ledger of your AI seats, chat keys and history, which decks you last gave AI opponents (per account, until you switch the remembering off), and how often you searched for which cards with which of your decks and which card (until you delete it). Neither leaves your device. In the web version they lie in your browser's storage. When you sign in through the browser, the gateway sets the __Host-baylee-play session cookie so you can reload the page. It stores your account reference, Central session ID and cookie digests until sign-out or session expiry, at most twelve hours after password sign-in. A new browser sign-in at the same gateway replaces the previous one. The storage is strictly necessary (§ 25(2) no. 2 TDDDG); the data leave your device only as described here, and you can delete them at any time.

**16.5 Anonymised and pseudonymised.** Anonymised data can no longer be attributed to any person, pseudonymised data only with additional information kept separately. Decks, ban lists, settings and account I use only for you. Records, mana records and reports are pseudonymised (sec. 9.4, 10.3), and after deletion of your data on the gateway without reference to your account. An unusual deck may in individual cases allow conclusions; I do not try to attribute records to persons.

**16.6 No disclosure, with clear exceptions.** I do not sell data, do not use it for advertising, do not track and do not profile for advertising or marketing purposes, and I make no automated decisions within the meaning of Art. 22 GDPR (the house AI and AI seats make only game moves). Disclosure only as follows:

- **Hosting:** gateway, game processes, feedback service, databases, the seat bridges of hosted AI seats and the backups run on a rented server of netcup GmbH in Karlsruhe, Germany, which acts on my instructions; a data processing agreement exists (Art. 28 GDPR).
- **Storage of backups:** the encrypted backups lie in my storage on Google Drive (Google Ireland Limited, Gordon House, Barrow Street, Dublin 4, Ireland); Google does not receive the key and cannot read the content.
- **Baylee Central:** confirms your sign-in and the accepted version of these terms and receives from the gateway reports (sec. 10), results of ranked games and tasks (sec. 9.8), the confirmation of sleeves and playmats from your inventory and counts for the directory of gateways.
- **Fellow players and other users:** see what sec. 6.3 and 9a describe.
- **Providers of hosted AI seats:** receive the game states under sec. 8.11; which provider it is, the room at the seat shows.
- **Administrators:** reports, contact messages and the gateway's administration only they see: accounts with display name and tag, for legacy accounts username, language, time of creation, whether an e-mail address is on file (never the address), blocks and enablements, when last active, name, format and size of decks (not their cards, except in a game an administrator follows), the latest games with fellow players and who is online where, and since when. They see which games are running, can follow them under sec. 6.3 and can end them with a reason that is shown to the players. To enable models they search accounts by the beginning of the name. They do not see chat contents, except reported ones and the lobby chat.
- **Legal obligations:** authorities or courts, if I am obliged to; I cannot disclose encrypted chat messages, except reported ones (sec. 10.8).

Initiated by you, not disclosed by me, are: data your client exchanges directly with Baylee Central (its privacy policy applies); data your own seat bridge sends to your AI seat's provider and possibly to Scryfall (sec. 8.6); and connections of your client or browser directly to Scryfall (Scryfall, LLC, USA) for card images, card texts and print versions and, with the desktop client, at start and every six hours to GitHub for the update check (can be switched off in the settings). These see your IP address and the request, but neither account nor sign-in key.

**16.7 When others use an AI seat.** If an AI seat of another player or a hosted AI seat (recognisable by the name "LLM-…") sits at your table, its provider also sees your openly played cards and moves, but neither your name nor chat messages (sec. 8.6, 8.11).

**16.8 Third countries.** I myself store data only in such a way that they can reach a country outside the EU and the EEA: Google may store the encrypted backups (sec. 16.3) also in data centres outside the EU, for example in the USA. The basis is the European Commission's adequacy decision of 10.07.2023 on the EU-US Data Privacy Framework, under which Google LLC is certified; where it does not apply, the European Commission's standard contractual clauses on which Google bases its transfers (Art. 46(2)(c) GDPR). Providers of hosted AI seats receive only game states without reference to a person (sec. 8.11); for connections initiated by you, the data go directly from your device to the provider.

**16.9 Your rights.** You have the right of access (Art. 15 GDPR), rectification (Art. 16), erasure (Art. 17), restriction of processing (Art. 18) and data portability (Art. 20). You can withdraw consent at any time with effect for the future (Art. 7(3) GDPR). Write to mail@baylee.app with your display name and tag; I may ask for proof that the account is yours. You can also complain to a supervisory authority (Art. 77 GDPR), in particular in the member state of your residence. The authority responsible for me is the State Commissioner for Data Protection and Freedom of Information of North Rhine-Westphalia (LDI NRW), https://www.ldi.nrw.de.

**16.10 After your data on the gateway are deleted.** What remains: the records without mapping to your account, your shares under sec. 9.7 (fellow players see your seat as a former player), delivered messages on recipients' devices, sent reports at Baylee Central and reported messages in the feedback service (I delete them on request), entries in the audit log and backups until they expire. Your Baylee account at Baylee Central remains until you delete it there.

**16.11 Obligation to provide data.** You are not obliged to give me data. Without a Baylee account you cannot play on the gateway; offline against the computer it works without an account.

**16.12 Your right to object.** Where I process data on the basis of Art. 6(1)(f) GDPR (sec. 16.3), you can object at any time on grounds relating to your particular situation (Art. 21 GDPR), also to the use of your records. I then no longer process them unless I demonstrate compelling legitimate grounds that override your interests, or the processing serves the establishment, exercise or defence of legal claims. An informal message to mail@baylee.app suffices.

## 17. Final provisions

**17.1 Governing law.** The law of the Federal Republic of Germany applies. If you are a consumer habitually resident in another country, you keep the protection of the mandatory consumer protection provisions of that country.

**17.2 Dispute resolution.** As a private, non-commercial operator I am not obliged and not willing to take part in dispute resolution proceedings before a consumer arbitration board.

**17.3 Invalid provisions.** If a provision of these terms is wholly or partly invalid, the rest of the contract remains valid. The invalid provision is replaced by the statutory provisions.

**17.4 Contact.** Send questions about these terms, notices and requests about your data to mail@baylee.app.
