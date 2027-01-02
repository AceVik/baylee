# Ein eigenes Gateway betreiben

[Dokumentation](../README.de.md) › Betrieb · [English](gateway.md) · [Projekt](../../README.de.md)

**Worum es geht.** Ein eigener Server für Baylee. **Für wen.** Für alle,
die ein Gateway für ihre Gruppe betreiben möchten.

**Kurz gesagt.** Docker Compose startet das Gateway mit seiner Datenbank.
Mit HTTPS machst du es für andere erreichbar. Für die Anmeldung mit
Account verbindest du es mit Central. Für einen Abend im selben Netz
kannst du direkt im Spiel eine [LAN-Party](playing.de.md#lan-party) eröffnen.

## 1. Starten

Führe unter Linux (x86-64) mit Docker Compose diese Befehle in einem neuen Ordner aus.

```bash
curl -fsSLO https://raw.githubusercontent.com/AceVik/baylee/main/deploy/gateway/compose.yaml
docker compose up -d
docker compose logs -f gateway      # was es tut und was ihm noch fehlt
```

Rufe auf diesem Rechner `http://127.0.0.1:28766/info` auf, um das Gateway
zu prüfen. Compose startet PostgreSQL 18 mit einem privaten Socket.
Das Gateway lädt den Agenten und die Engines herunter. Daneben füllt es
die Kartentabelle. Sobald der Agent eine Engine hat, können Gäste spielen.
Behalte bei Updates die Volumes für Datenbank und Zustand.

Ohne Docker gibst du dem fertigen Gateway über `DATABASE_URL` eine
PostgreSQL-18-Datenbank und startest `baylee-gateway`. Zum Bauen aus
dem Quellcode siehe [die manuelle Einrichtung](#wenn-du-es-selbst-machen-willst).

## 2. Benennen und erreichbar machen

Trage `BAYLEE_GATEWAY_NAME: "Mein Tisch"` in der Compose-Datei unter
`services.gateway.environment` ein. Übernimm Änderungen mit
`docker compose up -d`. Damit andere mitspielen können, schalte einen
[HTTPS-Proxy](#https-davor) davor.

## 3. Mit Baylee Central verbinden (optional)

Trage die öffentliche HTTPS-Adresse auf baylee.app unter **Deine Gateways**
ein. Erstelle einen **Gateway-Token** mit `sso` und füge ihn in der
[Admin-Konsole](#fehlerberichte-und-admin-konsole-optional) unter
**Baylee Central** ein. Ohne Konsole kannst du die Datei unten verwenden.

Standardmäßig lässt das Gateway nach der Verknüpfung nur Central-Accounts
zu. Mit `mixed` bleiben auch Gäste zugelassen. Für die öffentliche Liste
braucht dein Gateway die Freigabe von Central. Die Website zeigt den
Token einmal an. Du kannst ihn dort jederzeit widerrufen. Er läuft
nach spätestens einem Jahr ab.

Das Gateway bewahrt den Token in seiner Datenbank auf, weil es ihn Central bei
jeder Anfrage zeigt. **Jede Sicherung dieser Datenbank enthält den Token.**
Geht eine Sicherung verloren, widerrufe den Token auf baylee.app und füge einen
neuen ein. Einzelheiten stehen in
[docs/central-login.md § Linking a gateway with a token](../central-login.md#linking-a-gateway-with-a-token).

Du kannst den Token auch in eine Datei legen: `central-token` im
Zustandsverzeichnis des Gateways, nur für dessen Benutzer lesbar (`chmod 600`),
oder wohin `BAYLEE_CENTRAL_TOKEN_FILE` zeigt. Das Gateway liest ihn nach wenigen
Sekunden. Trennst du die Verbindung später in der Konsole, stellt die Datei sie
erst wieder her, wenn du sie neu schreibst.

## 4. Was es von selbst tut

- **Programme.** Im Startprotokoll und im Spiel unter *Administration*,
  *Server* siehst du, was läuft und was bei einem fehlenden Programm hilft.
- **Updates.** Das Gateway sucht normalerweise etwa alle fünf Minuten
  nach neuen Versionen. Es prüft die Signatur und wartet auf Partien,
  die ein Neustart beenden würde. Nach zwei Stunden lässt es keine
  neuen Partien dieser Art mehr zu. Nach einem Tag kann es trotzdem
  neu starten. Gesicherte Partien können nach einer Pause weitergehen.
  Unter *Administration*, *Server* erfährst du, wenn das Gateway eine
  Version zurücknimmt, eine Datenbankänderung deine Zustimmung braucht
  oder du [das Programm erneuern musst](#ein-neueres-programm-von-dir).
  Mit `BAYLEE_UPDATES` legst du die Wahl fest. Erlaubt sind `install`,
  `tell` und `off`.
- **Ranglistenspiele.** Central muss dein Gateway eigens dafür freigeben.
  Der Token braucht `sso` und `ranked`. Lass neue Central-Accounts zu,
  halte die Adresse öffentlich erreichbar und prüfe, ob die Kartentabelle
  vollständig ist und ein Agent die passende Release-Engine hat.
  Mit `BAYLEE_RANKED_HOST=off` spielen deine Spieler mit Account weiter
  auf anderen Ranglistenservern.

- **Anrufe unter Freunden.** Ein mit Central verbundenes Gateway leitet
  Anrufe weiter, wenn zwei Freunde einander nicht direkt erreichen. Es hört
  nichts davon und bewahrt nichts auf. Einzurichten ist nichts: Es läuft über
  dieselbe Adresse wie alles andere. Über UDP klingen Anrufe besser. Wenn du
  kannst, gib die Portnummer des Gateways auch für UDP frei, in der Firewall
  und mit der vorbereiteten Zeile in der Compose-Datei. Ein Anruf braucht bis
  zu 1,5 MB/s in jede Richtung, und höchstens 8 laufen gleichzeitig. Die Zahl
  änderst du unter *Administration*, *Grenzen und Schalter*. Dort oder mit
  `BAYLEE_CALL_RELAY=off` schaltest du das Weiterleiten ab.

Eine geänderte Fassung meldet Updates, installiert sie aber nicht und
richtet keine Ranglistenspiele aus. Ein unverändert vom Release-Tag
gebautes Gateway kann dafür infrage kommen. Automatische Installation
setzt zusätzlich das passende Release-Paket voraus.

## 5. Was deine Sache bleibt

- der Rechner, seine Sicherungen und eine Domain mit HTTPS;
- die Verbindung zu Baylee Central und ihr Token;
- deine Nutzungsbedingungen und dein Impressum (`BAYLEE_TERMS_PATH`, `BAYLEE_IMPRESSUM_URL`);
- Schlüssel für Sprachmodelle, falls du welche anbieten willst;
- Fehlerberichte und die Admin-Konsole im Browser, falls du sie willst.

## Wenn du es selbst machen willst

Gibst du für `BAYLEE_AGENT_TOKEN` oder `BAYLEE_ENGINE_URL` einen Wert an,
kümmerst du dich selbst um den Agenten, die Engines und Updates.
Auch `BAYLEE_COMPANIONS=off` schaltet die automatische Verwaltung aus.
Für die [Kartentabelle](#die-kartentabelle) gibt es eine eigene Einstellung.

- **`baylee-gateway`** verwaltet Spieler, Decks, Räume, Freunde, Chat und
  Replays. Es braucht PostgreSQL. Im Gateway läuft keine Partie.
  Es dekodiert keine Spieldaten der einzelnen Sitze. Lösungen für
  Adventsrätsel prüft es selbst.
- **`baylee-agent`** startet pro Spiel einen Engine-Prozess, wenn das
  Gateway darum bittet.
- **`baylee-engine-server`** ist ein Spiel. Es verbindet sich zurück zum
  Gateway.

Unter systemd gilt: Ein Gateway, das seinen Agenten selbst mitbringt, führt die
Partien in seiner eigenen Unit aus. Ein `MemoryMax=` dort zählt sie mit.

Verwende einen eigenen Installationsordner. Das Gateway prüft Eigentümer,
Zugriffsrechte und Verknüpfungen, bevor es Programme aus diesem Ordner
startet. Fehlt ein Programm, helfen das Startprotokoll und die
[genauen Prüfungen](../dev/environment.md#gateway-what-it-brings-along).

Siehe auch [Protokoll](../protocol.md) und [Umgebungsvariablen](../dev/environment.md).

## Datenbank

Richte eine private PostgreSQL-18-Datenbank ein und setze `DATABASE_URL`
für das Gateway. Es legt seine Tabellen an und migriert sie. Für lokale
Tests startet `docker compose up -d` im Stammverzeichnis des Quellcodes
nur die Datenbank. Die Datei aus Schritt 1 startet beide Dienste.

## Bauen und starten

Installiere zum Bauen die [Werkzeuge für den Server](../releasing.md#what-the-server-builds-with).
Baue beide Engines, damit Tische mit und ohne Schleifenerkennung starten.

```bash
cargo build --release -p baylee-gateway -p baylee-agent -p baylee-engine-server
cp target/release/baylee-engine-server target/release/baylee-engine-standard-loops
cargo build --release -p baylee-engine-server --no-default-features
```

Gib Gateway und Agent denselben geheimen, zufällig erzeugten
`BAYLEE_AGENT_TOKEN` über die Umgebung. Starte die beiden in getrennten
Terminals. Nur das Gateway braucht `DATABASE_URL`.

```bash
RUST_LOG=info BAYLEE_GATEWAY_NAME="Mein Tisch" ./target/release/baylee-gateway
RUST_LOG=info ./target/release/baylee-agent
```

Der Agent findet die Engines neben seinem Programm. Ohne verbundenen
Agenten kann das Gateway Räume anzeigen. Ein Spielstart liefert dann `503`.

Das Gateway lauscht nur auf diesem Rechner (`127.0.0.1`), bis du etwas
anderes sagst. Hinter einem HTTPS-Proxy genügt das. Sollen
andere Rechner es direkt erreichen, etwa im LAN, setze `BAYLEE_BIND=0.0.0.0`
(oder eine Adresse dieses Rechners). Mit `--help` siehst du die Befehle.

Laufen Gateway und Agent auf demselben Rechner, können sie statt über TCP
über einen **Unix-Socket** sprechen: `BAYLEE_UNIX_SOCKET=/run/baylee/gateway.sock`
für das Gateway und `BAYLEE_GATEWAY=unix:/run/baylee/gateway.sock` für den
Agenten. Siehe
[die Anleitung zum Unix-Socket](../protocol/hosting.md#on-the-same-machine-the-unix-socket).

Stelle `baylee-engine-server` nie allein ins Netz: Ohne die Argumente des
Gateways ist es ein Entwicklungswerkzeug ohne Anmeldung.

## Ein neueres Programm von dir

Das Programm, das du gestartet hast, wird nie von einem Update ersetzt. Deshalb
kann eines Tages auf der Seite stehen, dass eine Version ein neueres von dir
braucht. Hol es von `github.com/AceVik/baylee` und nirgends sonst, egal wer dir
etwas anderes sagt.

Mit Docker genügen `docker compose pull` und `docker compose up -d` neben deiner
Compose-Datei. Das Abbild heißt `ghcr.io/acevik/baylee-gateway`; das Release
füllt es aus dem signierten Paket, um das es unten geht.

Ohne Docker lädst du aus den [Baylee-Releases](https://github.com/AceVik/baylee/releases)
die drei Dateien zu `server/vVERSION` in einen neuen Ordner.
Sie heißen `baylee-server-VERSION-x86_64-unknown-linux-gnu` mit den
Endungen `.tar.gz`, `.manifest.json` und `.manifest.json.sig`.

**Prüfe die Signatur vor dem Entpacken.** Mit einer vertrauenswürdigen
Kopie von `baylee-server-package` brauchst du den Release-Tag, die volle
Commit-ID und [Baylees öffentliche Schlüssel](../../scripts/server/server-release-keys).
Ersetze die Platzhalter in Großbuchstaben.

```bash
baylee-server-package verify DIRECTORY --tag vVERSION --commit COMMIT --keys KEYFILE
```

Hast du nur OpenSSL zur Verfügung, prüfe das Paket von Hand.

1. Wähle eine Signaturzeile, deren öffentlicher Schlüssel auf der
   vertrauenswürdigen Liste steht. Fehlt der Schlüssel in der Zeile,
   gilt der [erste Schlüssel](../../crates/baylee-package/src/lib.rs)
   namens `UNNAMED`. Dekodiere das erste Feld aus Base64 in die Datei
   `signature`. Verwende den geprüften öffentlichen Ed25519-Schlüssel
   im PEM-Format als `baylee.pem`.
2. Führe `openssl pkeyutl -verify -pubin -inkey baylee.pem -rawin -in MANIFEST -sigfile signature`
   mit dem unveränderten Manifest aus. Die Ausgabe muss
   `Signature Verified Successfully` enthalten.
3. Prüfe Tag, Version, Commit und Zielplattform im signierten Manifest.
   Vergleiche Dateinamen, Bytezahl und `sha256sum` des Archivs mit
   dem Eintrag `archive`.

Brich bei jedem Fehler ab. Entpacke das geprüfte Archiv in einen leeren
Ordner. Stoppe das Gateway, ersetze sein Programm durch `baylee-gateway`
und starte es mit derselben Datenbank und demselben Zustandsordner.

## Wichtige Einstellungen

| Variable | Wirkung |
| --- | --- |
| `DATABASE_URL` | Pflicht. |
| `PORT` | Port, auf dem es lauscht (Standard `28766`). |
| `BAYLEE_BIND` | Adresse, auf der es lauscht (Standard `127.0.0.1`, nur dieser Rechner; `0.0.0.0` für alle Schnittstellen). |
| `BAYLEE_AGENT_TOKEN` | Das Geheimnis eines Agenten, den du selbst betreibst. Gesetzt startet das Gateway keinen. |
| `BAYLEE_GATEWAY_NAME` | Der Name, den Clients für das Gateway zeigen. |
| `BAYLEE_REGISTRATION` | [Wer zum ersten Mal beitreten kann](#wer-neu-hereinkommt). |
| `BAYLEE_AUTH_MODE` | Wen das Gateway hereinlässt: `guests` (Gäste), `central` (Accounts von Baylee Central) oder `mixed` (beide). Ist sie nicht gesetzt, entscheidet die Admin-Konsole (*Wer hereinkommt*); solange dort niemand gewählt hat, lässt ein mit Central verbundenes Gateway Baylee-Accounts herein und jedes andere Gäste. Gesetzt gilt sie und sperrt diese Wahl. `BAYLEE_GUEST_CAP` begrenzt die gleichzeitigen Gäste (Standard 1000). |
| `BAYLEE_TRUSTED_PROXIES` | Adresse deines Reverse Proxys, damit die Ratenbegrenzung die echte Client-IP sieht. |
| `BAYLEE_ART_PATH` / `BAYLEE_DECK_IMAGE_PATH` | Wo Kartenbilder zwischengespeichert und hochgeladene Hüllen/Matten abgelegt werden (`off` schaltet sie ab). |
| `BAYLEE_SOCIAL` / `BAYLEE_SOCIAL_KEEP_DAYS` | Freunde und Chat (`off` schaltet sie ab); wie viele Tage eine nicht zugestellte Nachricht bleibt (1–30, Standard 14). |
| `BAYLEE_CALL_RELAY` | `off` schaltet das Weiterleiten von [Anrufen unter Freunden](#4-was-es-von-selbst-tut) ab. [Wo UDP ankommt](../dev/environment.md#gateway-baylee-gateway), lässt sich auch festlegen. |
| `BAYLEE_REPLAY_JOBS` | Wie viele Replays gleichzeitig berechnet werden (Standard 4; `0` schaltet Replays ab). |
| `BAYLEE_TERMS_PATH` | Deine Nutzungsbedingungen: eine Markdown-Datei oder ein Ordner mit `terms.<lang>.md`-Dateien, darunter `terms.en.md`. Spieler stimmen ihnen bei der Anmeldung und nach jeder Änderung zu. |
| `BAYLEE_IMPRESSUM_URL` | Ein Link auf dein Impressum, den die Clients zeigen. |
| `BAYLEE_ENGINE_URL` | Setzen, wenn der Agent auf einem anderen Rechner läuft. |
| `BAYLEE_SOURCE_URL` | Wo der Quellcode deines Builds liegt, falls du ihn verändert hast (AGPL §13). |
| `BAYLEE_FEEDBACK_URL`, `…_TOKEN`, `…_KEY` | Optional: <kbd>F8</kbd>-Berichte an einen Feedback-Dienst weiterleiten. |

Lizenz, Version und Commit sind unter `GET /source` ohne Anmeldung
abrufbar. Wenn du Baylee änderst, veröffentliche den zugehörigen
Quellcode und prüfe, ob der Link für deine Spieler dorthin führt.

## Wer neu hereinkommt

Mit `BAYLEE_REGISTRATION=open` oder ohne diese Einstellung können
neue Central-Accounts beitreten. Bei `off` kommen bestehende Accounts
und neue Administratoren weiterhin herein. Mit `invite` startet das
Gateway nicht. Über Gäste entscheidet `BAYLEE_AUTH_MODE`.

## Die Kartentabelle

Das Gateway muss wissen, welche Karten jedes Format erlaubt und welche es
bannt. Das holt es sich selbst: Beim ersten Start lädt es Scryfalls englische
Massendatei (etwa 80 MB) im Hintergrund in seine Datenbank und frischt sie
einmal am Tag auf. Einzurichten ist nichts, und Spiele laufen derweil. Bis die
Tabelle da ist, werden Decks nicht gegen Bannlisten geprüft, und auf deinem
Gateway finden keine Ranglistenspiele statt. Deine Spieler kommen trotzdem in
die Rangliste: Die Partie läuft dann auf einem anderen Gateway. Wie die Tabelle
steht, sagen das Startprotokoll und die Admin-Konsole.
`BAYLEE_CATALOG_UPDATES=off` schaltet das ab; dann füllst du sie mit den
Befehlen unten selbst. Ein Neustart ist danach nicht nötig.

Für durchsuchbare Kartentexte in allen verfügbaren Sprachen führst du
im Quellverzeichnis den ersten Befehl aus, für Englisch allein den zweiten.

```bash
RUST_LOG=baylee_catalog=info cargo run --release -p baylee-catalog -- ingest                 # alle Sprachen, ~390 MB Download
RUST_LOG=baylee_catalog=info cargo run --release -p baylee-catalog -- ingest --english-only  # ~80 MB
```

## HTTPS davor

Das Gateway spricht einfaches HTTP und WebSocket; setze also einen
TLS-Proxy davor. Dieses minimale [Caddy](https://caddyserver.com/)-Beispiel
ist ein Anfang (`scripts/server/` enthält die des öffentlichen Servers):

```caddyfile
baylee.example.org {
    reverse_proxy 127.0.0.1:28766
}
```

Caddy besorgt ein Zertifikat, reicht WebSockets durch und setzt
`X-Forwarded-For`. Setze dann `BAYLEE_TRUSTED_PROXIES=127.0.0.1` beim
Gateway. Das Gateway authentifiziert mit Bearer-Tokens und setzt keine
Cookies; weitere CORS- oder Cookie-Einstellungen braucht es nicht.

## Fehlerberichte und Admin-Konsole (optional)

`baylee-feedback` ist ein eigener Dienst, der die Berichte sammelt, die
Gateways weiterleiten, mit einer Weboberfläche zum Lesen. Dieselbe
Oberfläche ist die **Admin-Konsole** für ein Gateway, für Admins, die du mit
`baylee-feedback admin add` anlegst: eine Übersicht mit der Serverlast, wer
online ist und an welchem Tisch, Accounts (sperren, löschen), ein laufendes
Spiel beenden, eine Karte für eine Zeit oder auf Dauer sperren (die Spieler
erfahren den Grund), wer hereinkommt (Gäste, Baylee-Accounts oder beide) und
die Gateway-Modelle (welcher Sitz-Agent welches Modell betreibt, ihre Schlüssel
und welche Spieler welches Modell setzen dürfen). Die Seite des Gateways
dafür lauscht nur auf dem eigenen Rechner (`BAYLEE_ADMIN_TOKEN`,
`BAYLEE_ADMIN_BIND`). Die Einrichtung beschreibt
[die Anleitung zum Feedback-Dienst](../feedback.md#running-it).
Standardmäßig gehen Berichte an diesen Dienst. Ein verbundenes Gateway
kann sie auch [an Central schicken](../feedback/gateway.md#to-baylee-central-instead).
Für gemeldete Chatnachrichten brauchst du weiterhin den Feedback-Dienst.

## Gateway-Modelle (optional)

Um deinen Spielern Modelle anzubieten, betreibst du neben dem Gateway einen
**Sitz-Agenten** (`baylee-seathost`), mit `BAYLEE_SEATHOST_TOKEN` auf beiden
Seiten. Seine Modelle, ihre Schlüssel und ihre Ausgabengrenzen liegen auf
dem Rechner des Sitz-Agenten; die Admin-Konsole richtet sie ein und
entscheidet, wer welches Modell setzen darf. Einzelheiten stehen in
[Gehostete Modelle](../llm-seat/tables.md#a-hosted-seat) und
[Protokoll](../protocol/seats.md#hosted-language-model-seats).
