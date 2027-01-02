<p align="center">
  <a href="README.md">English</a> · <b>Deutsch</b>
</p>

<h1 align="center">Baylee</h1>

<p align="center">
  <b>Ein inoffizieller, kostenloser Fan-Client für Magic: The Gathering</b><br>
  Ein 3D-Tisch, eine eigene Regel-Engine und Partien gegen Freunde oder den Computer.
</p>

<p align="center">
  <a href="https://baylee.app/de/"><b>baylee.app</b></a> ·
  <a href="https://baylee.app/download?lang=de"><b>Download</b></a> ·
  <a href="https://github.com/AceVik/baylee/releases"><b>Releases</b></a> ·
  <a href="https://discord.gg/4pP3uAwgY"><b>Discord</b></a>
</p>

<p align="center">
  <img src="docs/images/readme/lobby.de.webp" alt="Baylees Lobby: eine warme Taverne, vorn ein runder Tisch. Darauf liegen eine Deckbox, ein Schild, eine Karte, ein Buch, ein kleiner Turm und eine Sanduhr, jedes mit seinem Namen auf einer Plakette" width="100%">
</p>

<p align="center">
  <a href="https://github.com/AceVik/baylee/actions/workflows/ci.yml"><img alt="CI-Status" src="https://github.com/AceVik/baylee/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/AceVik/baylee/releases"><img alt="Neueste Version" src="https://img.shields.io/github/v/release/AceVik/baylee?include_prereleases&label=version"></a>
  <a href="LICENSE"><img alt="Lizenz: AGPL-3.0-only" src="https://img.shields.io/badge/license-AGPL--3.0--only-blue"></a>
</p>

## Was Baylee ist

Baylee ist ein Fan-Programm, mit dem du Magic: The Gathering am Rechner spielst.
Du nimmst ein Deck und setzt dich an einen Tisch: allein gegen den Computer oder
mit Freunden, über das Internet oder in eurem eigenen Netzwerk.

**Das Spiel kennt die Regeln.** Baylee hat eine eigene Regel-Engine, geschrieben
nach den Comprehensive Rules des Spiels. In jedem Moment weiß sie, was du tun
darfst, und genau das bietet dir der Tisch an. Niemand muss etwas nachschlagen.

**Verdeckte Karten bleiben verdeckt.** Wenn du online spielst, bekommt dein
Rechner nur, was du sehen darfst. Die Hände und Bibliotheken deiner Gegner
kommen als Zahlen an, nicht als Karten. Ein verändertes Programm findet dort
also nichts.

**Es ist kostenlos und bleibt es.** Keine bezahlten Funktionen, keine Werbung,
nichts zu kaufen. Baylee ist ein nicht kommerzielles Fanprojekt und steht in
keiner Verbindung zu Wizards of the Coast. Es ist in der offenen Beta, du wirst
also noch Fehler finden. [Sag uns Bescheid](#ein-problem-melden).

<p align="center">
  <img src="docs/images/readme/table.webp" alt="Der 3D-Tisch in einer Commander-Partie zu viert, Zug neun: Drei Engel greifen je einen Gegner an, und der Schaden steht neben den Lebenspunkten" width="100%">
</p>
<p align="center"><sub>Ein gestellter Moment aus einer Commander-Partie zu viert; die Spielmatten sind Beispielentwürfe.<br>Kartenbilder: Scryfall · © Wizards of the Coast</sub></p>

## Download

Baylee bekommst du auf
**[baylee.app/download](https://baylee.app/download?lang=de)**, dort wird die
passende Datei für dich ausgesucht, oder auf der
[Release-Seite](https://github.com/AceVik/baylee/releases).

| System | Datei |
| --- | --- |
| Windows, 64 Bit (Intel/AMD oder ARM) | `Baylee-Setup-….exe` |
| macOS 11 oder neuer, **nur Apple Silicon** (ab M1) | `Baylee-….dmg` |
| Linux, 64 Bit (x86-64 oder ARM) | `Baylee-….AppImage` oder `baylee_….deb` |
| Android 8 oder neuer, 64-Bit-ARM: eine **Testversion** | `Baylee-…-android-arm64-test.apk` |

Die Dateien sind nicht signiert, weil das Geld kostet. Windows und macOS warnen
dich deshalb beim ersten Start. Die
**[Installationsanleitung](docs/guide/install.de.md)** führt dich an der Warnung
vorbei und erklärt, wie Baylee sich selbst aktualisiert und wie du einen
Download prüfst. Die Android-Testversion erscheint etwas später als die anderen,
in einem eigenen Release (`android/v…`). Eine kleine Version für den Browser, nur
mit freien Tischen, gibt es unter
[gateway.baylee.app/play](https://gateway.baylee.app/play/).

## Was du machen kannst

- **Offline spielen** gegen die Haus-KI, in fünf Stufen von *Anfänger* bis
  *Experte*. Ohne Account und ohne Server.
- **Online spielen** mit 2 bis 8 Leuten an einem Tisch, jeder für sich oder in
  Teams, auch Two-Headed Giant. Freie Plätze kann die Haus-KI übernehmen.
- **Den Tisch einrichten, wie ihr wollt**: welche Formate erlaubt sind, welche
  Bannliste gilt, wie lange eine Entscheidung dauern darf, mit wie viel Leben
  ihr startet und wer zuschauen darf.
- **Booster draften** an einem Tisch mit bis zu acht Plätzen, aus jedem Set,
  dessen Booster-Karten alle spielbar sind, oder aus deinem eigenen Cube.
- **Eine LAN-Party eröffnen**, zwischen Rechnern mit Windows, macOS und Linux,
  ohne Account und ohne Internet.
- **Ranked spielen** in Standard, Highlander oder Commander. Du und dein Deck
  haben je eine eigene Wertung und eine Liga.
- **Den Turm erklimmen**: Du beginnst mit einem einfachen Commander-Deck und
  gewinnst oder kaufst die Karten, die es besser machen.
- **Die Tages- und Wochenaufgaben lösen**, dieselben für alle.
- **Decks bauen** mit einer Suche über den ganzen Kartenpool, geprüft gegen
  Format und Bannliste. Als Text kannst du sie importieren und exportieren.
- **Dein Buch führen.** Dein Profil ist ein Buch auf dem Tisch der Lobby, mit
  deinen Rängen, Auszeichnungen, Decks und Partien, die du als Replay noch
  einmal ansehen kannst.
- **Mit Freunden chatten**, Ende-zu-Ende-verschlüsselt, und bei ihren Partien
  zuschauen.

Das Programm spricht elf Sprachen. Kartentexte gibt es in bis zu 19, wenn der
Server den Kartenkatalog hat. Das *Abenteuer*, eine kleine Welt zum
Herumlaufen, ist ein früher Versuch auf dem Desktop.

<p align="center">
  <img src="docs/images/readme/book.de.webp" alt="Das Profil als offenes Buch neben einer Laterne und einer Feder. Lesezeichen aus Leder führen zu Übersicht, Rangliste, Decks, Auszeichnungen, Partien und Aussehen; aufgeschlagen sind die Auszeichnungen" width="100%">
</p>
<p align="center"><sub>Dein Profil ist ein Buch. Spieler und Zahlen sind ausgedacht.</sub></p>

### Die Karten

Jede Karte ist Code: eine Datei pro Karte, geschrieben in einer kleinen
Regelsprache. Nichts errät Kartentext ungefähr. Am 24. Dezember 2026 waren
**29.335 von 32.580 Papierkarten** spielbar, etwa die Hälfte davon schon in
einem eigenen Test gespielt. Die anderen folgen ihrem Text so, wie unser Leser
ihn verstanden hat, und einzeln hat sie noch niemand geprüft. Der Deckbauer
warnt dich vor Karten, die noch nicht vollständig spielen.
[baylee.app/cards](https://baylee.app/cards?lang=de) zeigt, wo jedes Set und
jede Karte heute steht.

## Dein erstes Spiel

1. Starte Baylee und wähle **Offline spielen**.
2. Klicke in der Lobby auf die Deckbox (**Spielen**) und dann auf **Gegen das
   Haus**.
3. Spiel los. Was du spielen kannst, leuchtet, und die Leiste unten sagt, was
   das Spiel dich fragt.

<kbd>Leertaste</kbd> bestätigt oder passt, <kbd>Esc</kbd> bricht ab,
<kbd>F8</kbd> meldet ein Problem, und <kbd>?</kbd> zeigt jede Taste, die gerade
wirkt. Du kannst mit der Maus spielen oder ganz mit der Tastatur.

**[Baylee spielen](docs/guide/playing.de.md)** beschreibt den Rest: Accounts,
Decks, Tische, Drafts, Replays, Chat und alle wichtigen Tasten.

## Mit Freunden spielen

Der öffentliche Server heißt **Baylee Sanctuary** und steht schon in der Liste
des Programms. Du brauchst einen Baylee-Account. Den legst du auf
[baylee.app/register](https://baylee.app/register?lang=de) an, mit einem
Benutzernamen und einem Passwort. Eine E-Mail-Adresse wird nicht verlangt.

1. Wähle **Anmelden** und dann **Baylee Sanctuary**.
2. Eröffne unter **Spielen** einen Tisch, mit Passwort, wenn ihr unter euch
   bleiben wollt.
3. Lade deine Freunde ein oder gib der Haus-KI die freien Plätze. Sind alle
   bereit, starte.

Bricht eine Verbindung ab, wartet der Platz, und erst wenn die Zeit um ist,
übernimmt die Haus-KI.
[Mehr über Tische und Freunde](docs/guide/playing.de.md#tische)

### LAN-Party

Ihr sitzt in einem Raum oder in einem Netzwerk? Dann braucht ihr weder einen
Account noch einen Server. Einer von euch wählt **Offline spielen**, dann
**Spielen**, eröffnet die **LAN-Party** und sagt den anderen die Adresse und den
sechsstelligen Code. Alle brauchen dieselbe Version von Baylee. Das Spiel läuft
auf dem Rechner des Gastgebers, also spielt bei jemandem, dem ihr vertraut.
[So funktioniert es](docs/guide/playing.de.md#lan-party)

<p align="center">
  <img src="docs/images/readme/play.de.webp" alt="Nach einem Klick auf Spielen: eine Deckbox für einen Tisch, ein Stapel Päckchen für einen Draft, eine Glocke für eine Partie gegen das Haus und eine Einladung zur LAN-Party, alles auf einem Holztisch" width="100%">
</p>

## Gegen ein Sprachmodell spielen

Ein Sprachmodell kann an deinem Tisch Platz nehmen: mit deinem eigenen
API-Schlüssel, als Modell auf deinem eigenen Rechner oder als eines, das der
Server anbietet. Es bekommt dieselbe Sicht wie ein Mensch auf diesem Platz und
nicht mehr. **[Die Anleitung](docs/guide/language-models.de.md)** zeigt, wie es
geht.

## Ein eigenes Gateway betreiben

Ein Gateway ist der Server, an dem man sich anmeldet. Du kannst eines für deine
eigene Runde betreiben; deine Spieler kommen dann als Gäste herein, ohne
Account. Du brauchst einen Linux-Rechner mit Docker, drei Befehle starten es.
**[Die Anleitung](docs/guide/gateway.de.md)** geht es Schritt für Schritt durch.

## Ein Problem melden

Drücke <kbd>F8</kbd> im Spiel oder nimm *Problem melden* im Menü. Das Fenster
zeigt alles, was gesendet würde, und du kannst wegnehmen, was du lieber für dich
behältst. Am Tisch kann der Bericht die Aufzeichnung der Partie enthalten, und
die hilft am meisten: Mit ihr können wir das Spiel noch einmal spielen, bis zu
dem Moment, der schiefging.
[Was ein Bericht enthält](docs/guide/playing.de.md#ein-problem-melden)

Ohne das Spiel geht es über die
[Issues](https://github.com/AceVik/baylee/issues) hier oder auf
[Discord](https://discord.gg/4pP3uAwgY).

## Für Entwickler

Baylee ist in Rust geschrieben: eine Regel-Engine, die Server darum und ein
Client auf [Bevy](https://bevyengine.org/). Wenn du wegen Bevy hier bist,
interessiert dich vielleicht das:

- **Bevy 0.20 auf wgpu 30**, ohne UI-Framework darüber. Lobby, Deckbauer und
  Tisch sind eine Anwendung.
- **Eigene Shader.** 66 Shaderdateien mit etwa 14.000 Zeilen, fast alle in WESL:
  Kartenfolien, Stein und Glas des Tisches, der Himmel, das Licht der Taverne,
  die Seiten des Buchs. Tests setzen sie zusammen und prüfen sie mit naga, ohne
  Grafikkarte.
- **In der Logik des Clients steckt keine Darstellung.** Was ein Klick bedeutet,
  was angeboten wird und wo etwas liegt, entscheidet `baylee-client-core`, eine
  Crate ohne Bevy mit mehr als 3.000 Tests. Die Bevy-Crates zeichnen es.
- **Die Partie läuft woanders.** Der Desktop-Client bekommt eine Sicht und
  schickt Antworten, über einen WebSocket an ein Gateway oder über Pipes an einen
  Engine-Prozess daneben. Beide sprechen dieselben Nachrichten, deshalb prüft
  jede Offline-Partie auch das Online-Format.
- **Die Engine ist deterministisch.** Keine Uhr, keine Ein-/Ausgabe, ein
  Zufallsgenerator mit festem Startwert. Dieselbe Partie mit denselben Antworten
  endet immer gleich. Darauf bauen Replays, Fehlerberichte und die Tests.
- **Der Client wird getestet, indem ihn jemand spielt.** Ein Entwicklungs-Build
  lässt sich über HTTP steuern: Zeiger, Touch, Tasten, Fenstergröße, und sein
  Zustand kommt als JSON. Etwa hundert Ende-zu-Ende-Tests gehen damit durch die
  Lobby, spielen ganze Partien und kappen Verbindungen. Sie laufen auf unseren
  Rechnern, nicht in der CI.

### Wie alles zusammenhängt

```mermaid
flowchart LR
  cards["cards<br/>eine Rust-Datei pro Karte"] --> gamehost
  engine["engine<br/>die Regeln"] --> gamehost["gamehost<br/>eine Sicht pro Platz"]
  ai["ai<br/>das Haus"] --> gamehost
  gamehost --> server["engine-server<br/>ein Prozess pro Partie"]
  gamehost --> local["engine-local<br/>offline und LAN"]
  agent["agent<br/>startet Partien"] --> server
  gateway["gateway<br/>Anmeldung, Tische, Chat"] --> agent
  server <--> gateway
  gateway <--> client["client<br/>Bevy"]
  local <--> client
  core["client-core<br/>Logik ohne Darstellung"] --> client
```

**gamehost** baut aus der Partie die Sicht jedes Platzes, und für das, was der
Platz nicht sehen darf, gibt es darin kein Feld. Das **Gateway** spielt keine
Regeln. Die Accounts sind ein eigener Dienst,
[Baylee Central](https://github.com/AceVik/baylee-central).

| Zum Weiterlesen (englisch) | |
| --- | --- |
| **Der Eingang zur Dokumentation, auch auf Deutsch: hier anfangen** | [docs/README.de.md](docs/README.de.md) |
| Das ganze System in einem Bild | [docs/overview/system.md](docs/overview/system.md) |
| Die Crates und ihre Abhängigkeiten | [docs/architecture.md](docs/architecture.md) |
| Die Engine | [docs/engine-internals.md](docs/engine-internals.md) |
| Der Client, seine Shader und seine Steuerung | [docs/client.md](docs/client.md) |
| Die Ende-zu-Ende-Tests | [docs/dev/e2e.md](docs/dev/e2e.md) |
| Eine Karte schreiben | [docs/card-dsl.md](docs/card-dsl.md) |
| Das Protokoll | [docs/protocol.md](docs/protocol.md) |
| Die Haus-KI | [docs/house-ai.md](docs/house-ai.md) |
| Was über Spieler gespeichert wird | [docs/privacy.md](docs/privacy.md) |
| Die Arbeitsregeln, und welche Seite sie enthält | [AGENTS.md](AGENTS.md) |

### Aus dem Quellcode bauen

Du brauchst [rustup](https://rustup.rs). Es installiert die Rust-Version, die
`rust-toolchain.toml` nennt. Unter Linux brauchst du außerdem die Pakete
`libasound2-dev libudev-dev libwayland-dev libsecret-1-dev`.

```bash
git clone https://github.com/AceVik/baylee.git
cd baylee
cargo build --release -p baylee-engine-local   # die Engine für Offline-Partien
cargo run --release -p baylee-client           # das Spiel
```

Baue beides: Der Client startet die Engine als eigenes Programm. Der erste Bau
dauert eine Weile, weil jede Karte übersetzt wird. Alles Weitere steht in
[docs/dev/commands.md](docs/dev/commands.md) (englisch): ein ganzer lokaler
Server mit einem Befehl, die Tests, die Builds für Handy und Browser.
[Deine erste Stunde](docs/dev/first-hour.md) (englisch) geht alles einmal durch.

### Wie es entsteht

Baylee ist das Projekt einer Person, gebaut mit viel Hilfe von
KI-Coding-Agenten. Jede Änderung geht durch dasselbe Gate, egal wer sie
geschrieben hat: Formatierung, Lints, die Testsuite und eine Prüfung jeder Karte
gegen ihren gedruckten Text. Auch die Gemälde, ein großer Teil der Musik und
viele Geräusche sind mit KI-Werkzeugen entstanden; [NOTICE](NOTICE) und
[docs/legal.md](docs/legal.md) sagen, was woher kommt (englisch).

## Mitmachen

Issues und Pull Requests sind willkommen, und auf
[Discord](https://discord.gg/4pP3uAwgY) kannst du reden und Gegner finden.
[CONTRIBUTING.md](CONTRIBUTING.md) sagt, wie eine Änderung hineinkommt
(englisch). Bevor du mit Code anfängst, lies [AGENTS.md](AGENTS.md). Das ist die Karte der
Arbeitsregeln des Projekts, für Menschen und für Agenten, und nennt für jeden
Bereich sein Dokument. Kurz gesagt:

- Lass das Gate laufen, bevor du pushst
  ([docs/dev/commands.md](docs/dev/commands.md)).
- Jede Karte, die du hinzufügst oder reparierst, bekommt einen Test, der sie
  spielt.
- Die Engine bleibt deterministisch.
- Alles, was eine Karte, ein Symbol, eine Schrift oder einen Ton zeigt, wird
  vorher gegen [docs/legal.md](docs/legal.md) geprüft.

## Meine Arbeit unterstützen

Ich baue Baylee, und ein paar andere Open-Source-Werkzeuge, in meiner Freizeit.
Wenn du bei den Kosten helfen möchtest (Server, Domains und die KI- und
Entwicklungswerkzeuge, mit denen ich baue), geht das über
[GitHub Sponsors](https://github.com/sponsors/AceVik),
[Liberapay](https://liberapay.com/AceVik) oder
[Ko-fi](https://ko-fi.com/acevik). Das ist ein Dankeschön und kauft im Spiel
nichts: keine Vorteile, kein früherer Zugang, kein Name auf einer Liste. Spenden
sind steuerlich nicht absetzbar. Spielen, Fehler melden und weitersagen hilft
genauso.

## Lizenz und Rechtliches

**Der Code** steht unter der
[GNU Affero General Public License v3.0 only](LICENSE). Wer ein verändertes
Gateway für andere betreibt, muss ihnen dessen Quellcode anbieten; die Route
`GET /source` des Gateways erledigt das. [NOTICE](NOTICE) fügt die Bedingungen
hinzu, die Abschnitt 7 der Lizenz erlaubt: die Hinweise behalten; eine
veränderte Fassung als verändert kennzeichnen und nicht als das offizielle
Baylee ausgeben; keine Rechte an den Namen „Baylee“ und „Baylee Central“ oder am
Logo; und wer Baylee mit eigenen Haftungszusagen weitergibt, stellt die Autoren
dafür frei.

**Die Accounts** gehören zu
[Baylee Central](https://github.com/AceVik/baylee-central). Sein Servercode ist
source-available, damit jeder prüfen kann, wie er mit Daten umgeht; die drei
Client-Bibliotheken, die Baylee einbindet, stehen unter `MIT OR Apache-2.0`. Die
Nutzungsbedingungen von Central lassen nur die offiziellen Clients zu.

**Fan-Content.** Baylee ist ein inoffizieller Fan-Inhalt im Rahmen der
[Richtlinie für Fan-Inhalte](https://company.wizards.com/de/legal/fancontentpolicy).
Nicht von Wizards gefördert/gesponsert. Bestandteile des enthaltenen Materials
sind Eigentum von Wizards of the Coast. ©Wizards of the Coast LLC. Magic: The
Gathering, Kartennamen, Setnamen, Kartenbilder und Manasymbole sind Eigentum von
Wizards of the Coast LLC. Baylee ist nicht mit Wizards of the Coast verbunden.
Der englische Wortlaut, den auch der Client zeigt:

> Baylee is unofficial Fan Content permitted under the
> [Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy).
> Not approved/endorsed by Wizards. Portions of the materials used are
> property of Wizards of the Coast. ©Wizards of the Coast LLC.

**Scryfall.** Kartendaten und -bilder werden von
[Scryfall](https://scryfall.com) bereitgestellt. Der Client lädt die
Kartenbilder beim Spielen von dort oder aus dem Zwischenspeicher seines
Gateways; das Spiel liefert keine mit. Baylee steht in keiner Verbindung zu
Scryfall. Die Bilder des laufenden Spiels auf dieser Seite zeigen Kartenbilder
© Wizards of the Coast, bereitgestellt von Scryfall. Sie fallen nicht unter die
Lizenz dieses Repositorys, und keine Universes-Beyond-Karte ist darunter.

**Forks, Kopien und Rechteinhaber.** Das Projekt betreibt nur die offiziellen
Dienste (gateway.baylee.app, baylee.app, central.baylee.app und
feedback.baylee.app) und veröffentlicht nur die Releases dieses Repositorys. Nur
diese kann es ändern oder abschalten. Wer einen Fork, eine Kopie oder ein eigenes
Gateway betreibt, tut das in eigener Verantwortung, auch gegenüber Wizards of the
Coast und anderen Rechteinhabern. Die Software kommt ohne Gewähr (Abschnitte 15
und 16 der Lizenz). Wer als Rechteinhaber etwas an den offiziellen Diensten
beanstandet, erreicht den Betreiber über den Kontakt im
[Impressum](https://baylee.app/impressum); was ein nachvollziehbarer Hinweis
beanstandet, geht umgehend offline.

**Fremdes Material.** [NOTICE](NOTICE) führt die mitgelieferten Schriften und das
übrige Material mit seinen Lizenzen auf und nennt die externen,
GPL-lizenzierten Kartenskripte, die die Codegenerierung aus einer lokalen Kopie
des Entwicklers lesen darf. Keine Datei davon wird in dieses Repository kopiert
oder mit einem Build ausgeliefert. Nutzungsbedingungen und eine Vorlage für
Datenschutzhinweise für alle, die ein Gateway betreiben, liegen in
[docs/gateway-legal](docs/gateway-legal/README.md).
