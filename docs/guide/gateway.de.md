# Ein eigenes Gateway betreiben

[English](gateway.md) · **Deutsch** · [zurück zum README](../../README.de.md)

Ein Gateway ist der Server, an dem sich Spieler anmelden. Du kannst eines für
deine eigene Runde betreiben: alles, was das öffentliche kann, auf deinem
eigenen Rechner. Für einen Abend in einem Netzwerk brauchst du das alles nicht:
Eine [LAN-Party](playing.de.md#lan-party) eröffnest du im Spiel selbst.

## 1. Starten

Auf einem Linux-Rechner (x86-64) mit Docker:

```bash
curl -fsSLO https://raw.githubusercontent.com/AceVik/baylee/main/deploy/gateway/compose.yaml
docker compose up -d
docker compose logs -f gateway      # was es tut und was ihm noch fehlt
```

Das ist ein ganzes Gateway, unter `http://127.0.0.1:28766`. Den Rest holt es
sich selbst: die Programme, die die Partien ausführen (etwa 620 MB, einmal), und
die Tabelle der Karten, die jedes Format erlaubt (etwa 80 MB, danach einmal am
Tag). Gäste können hereinkommen und spielen. Partien starten, sobald der erste
Download da ist, meist nach wenigen Minuten.

Ohne Docker brauchst du ein PostgreSQL 18 und das Programm des Gateways; dann
macht `DATABASE_URL=postgres://… baylee-gateway` dasselbe
([siehe unten](#wenn-du-es-selbst-machen-willst)).

## 2. Benennen und erreichbar machen

`BAYLEE_GATEWAY_NAME="Mein Tisch"` (in der Compose-Datei unter `environment`)
ist der Name, den die Spieler sehen. Erreichbar ist das Gateway nur vom eigenen
Rechner. Damit andere hereinkommen, setzt du einen
[HTTPS-Proxy](#https-davor) davor.

## 3. Mit Baylee Central verbinden (optional)

Bis dahin sind deine Spieler Gäste. Mit der Verbindung melden sie sich mit ihrem
Baylee-Account an, und auf deinem Gateway laufen Ranglistenspiele. Du brauchst
dafür eine öffentliche HTTPS-Adresse.

Damit sich Spieler mit ihrem Account von Baylee Central anmelden können, trägst
du die Adresse deines Gateways auf baylee.app unter **Deine Gateways** ein,
erstellst dort einen **Gateway-Token** und fügst ihn in der Admin-Konsole unter
**Baylee Central** ein. Danach können sich Spieler sofort anmelden. In der
öffentlichen Gateway-Liste steht dein Gateway erst, wenn die Verwaltung von
Central es freigegeben hat. Der Token wird nur einmal gezeigt, lässt sich auf
der Website jederzeit widerrufen und läuft nach spätestens einem Jahr ab.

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

- **Es betreibt seine Teile.** Das Startprotokoll zeigt sie als Tabelle: was
  läuft, woher es kommt und was zu tun ist, wo etwas fehlt. Dieselbe Tabelle
  sehen Administratoren im Spiel unter *Administration*, *Server*.
- **Es installiert neuere Versionen.** Alle fünf Minuten fragt es GitHub nach
  einer, prüft Baylees Signatur und installiert sie, sobald keine laufende
  Partie daran enden würde. Partien zwischen Menschen, auch
  Ranglistenspiele, gehen weiter, wo sie waren; die Spieler merken eine kurze
  Pause. Eine Partie, die enden würde, hält eine neue Version höchstens einen
  Tag auf. Läuft eine Version auf deinem Rechner nicht gut, nimmt das Gateway
  sie von selbst zurück und schreibt auf die Seite, warum. Steht dort, dass eine
  Version ein neueres Programm von dir braucht,
  [hol das Gateway neu](#ein-neueres-programm-von-dir) und starte das. Was
  beschädigt, noch nicht vollständig da oder nicht von Baylee signiert ist, wird
  nicht installiert und verlangt nichts von dir. Ändert eine Version die
  Datenbank endgültig, fragt es dich vorher. Unter *Administration*, *Server*
  wählst du zwischen *Von selbst installieren*, *Nur Bescheid sagen* und *Nicht
  nachsehen*; `BAYLEE_UPDATES` legt es fest.
- **Es richtet Ranglistenspiele aus**, sobald es verbunden, öffentlich
  erreichbar und seine Kartentabelle voll ist. `BAYLEE_RANKED_HOST=off` schaltet
  das ab; deine Spieler kommen trotzdem in die Rangliste, auf anderen Gateways.

Hast du den Quellcode geändert, erfährt dein Gateway zwar von neueren Versionen,
wird aber nie durch eine ersetzt, und es richtet keine Ranglistenspiele aus:
Beide Seiten müssen nach genau denselben Regeln spielen. Ein Bau des
unveränderten Release-Tags darf das.

## 5. Was deine Sache bleibt

- der Rechner, seine Sicherungen und eine Domain mit HTTPS;
- die Verbindung zu Baylee Central und ihr Token;
- deine Nutzungsbedingungen und dein Impressum (`BAYLEE_TERMS_PATH`, `BAYLEE_IMPRESSUM_URL`);
- Schlüssel für Sprachmodelle, falls du welche anbieten willst;
- Fehlerberichte und die Admin-Konsole im Browser, falls du sie willst.

# Wenn du es selbst machen willst

Was du selbst eingerichtet hast, bleibt deins: Ein Gateway, bei dem
`BAYLEE_AGENT_TOKEN` oder `BAYLEE_ENGINE_URL` gesetzt ist, startet, lädt und
installiert nichts. `BAYLEE_COMPANIONS=off` sagt dasselbe in einem Wort. Ein
Spiel läuft in drei Arten von Prozessen:

- **`baylee-gateway`** verwaltet Spieler, Decks, Räume, Freunde, Chat und
  Replays. Es führt selbst keine Regeln aus und braucht PostgreSQL.
- **`baylee-agent`** startet pro Spiel einen Engine-Prozess, wenn das
  Gateway darum bittet.
- **`baylee-engine-server`** ist ein Spiel. Es verbindet sich zurück zum
  Gateway.

Unter systemd gilt: Ein Gateway, das seinen Agenten selbst mitbringt, führt die
Partien in seiner eigenen Unit aus; ein `MemoryMax=` dort zählt sie mit.

Programme, die du neben das Gateway legst, startet es nur, wenn sie niemand
sonst auf dem Rechner dorthin gelegt haben kann: Sie und ihr Ordner gehören dem
Benutzer des Gateways oder root, sind keine Links, und niemand sonst darf hinein
schreiben. Das Startprotokoll nennt die Datei, an der es liegt.

Diese Seite ist eine Anleitung. Maßgeblich sind
[docs/protocol.md](../protocol.md) und der Abschnitt *Environment* in
[docs/dev/environment.md](../dev/environment.md).

## Datenbank

```bash
docker compose up -d          # PostgreSQL 18 aus compose.yaml
export DATABASE_URL=postgres://baylee:baylee@127.0.0.1:5432/baylee
```

Ändere das Passwort für alles, was von außen erreichbar ist. Seine Tabellen
legt das Gateway selbst an und migriert sie.

## Bauen und starten

```bash
cargo build --release -p baylee-gateway -p baylee-agent -p baylee-engine-server

export BAYLEE_AGENT_TOKEN=$(openssl rand -hex 32)   # gemeinsam für Gateway und Agent
RUST_LOG=info BAYLEE_GATEWAY_NAME="Mein Tisch" ./target/release/baylee-gateway   # lauscht auf 127.0.0.1:28766
RUST_LOG=info ./target/release/baylee-agent        # findet baylee-engine-server neben sich
```

Ohne `RUST_LOG=info` schreibt das Gateway nur Fehler, der Agent Warnungen, Fehler
und wann jede Engine begann und endete. Ohne verbundenen Agenten kann das Gateway Räume anzeigen, aber kein Spiel starten (`503`).

Das Gateway lauscht nur auf diesem Rechner (`127.0.0.1`), bis du etwas
anderes sagst. Hinter einem HTTPS-Proxy genügt das. Sollen
andere Rechner es direkt erreichen, etwa im LAN, setze `BAYLEE_BIND=0.0.0.0`
(oder eine Adresse dieses Rechners). Die Server lesen jede Einstellung aus
der Umgebung: `--help` zeigt, wie man sie startet, und jedes andere Argument
hält sie vor dem Start an.

Laufen Gateway und Agent auf demselben Rechner, können sie statt über TCP
über einen **Unix-Socket** sprechen: `BAYLEE_UNIX_SOCKET=/run/baylee/gateway.sock`
für das Gateway und `BAYLEE_GATEWAY=unix:/run/baylee/gateway.sock` für den
Agenten. Siehe
[docs/protocol.md § On the same machine](../protocol.md#on-the-same-machine-the-unix-socket).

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

Ohne Docker nimmst du das Paket dieser Version und prüfst es, bevor du es
entpackst. Drei Zeilen müssen erscheinen: `der Schlüssel ist von Baylee`,
`Signature Verified Successfully` und `das Archiv ist das signierte`. Fehlt eine,
starte nichts davon.

```bash
V=0.5.6-beta.o1                     # die Version, die auf der Seite steht
B=baylee-server-$V-x86_64-unknown-linux-gnu
for end in tar.gz manifest.json manifest.json.sig; do
  curl -fLO "https://github.com/AceVik/baylee/releases/download/server/v$V/$B.$end"
done
read -r SIGNATURE KEY < "$B.manifest.json.sig"
KEY=${KEY:-jsX4+DJ38w5pu6PoG4W2oj4FxM56KNj/vANGei/rb1g=}   # der erste Schlüssel signiert ohne seinen Namen
curl -fsSL https://raw.githubusercontent.com/AceVik/baylee/main/scripts/server/server-release-keys \
  | grep -qxF -- "$KEY" && echo "der Schlüssel ist von Baylee"
printf -- '-----BEGIN PUBLIC KEY-----\nMCowBQYDK2VwAyEA%s\n-----END PUBLIC KEY-----\n' "$KEY" > baylee.pem
echo "$SIGNATURE" | base64 -d > signature
openssl pkeyutl -verify -pubin -inkey baylee.pem -rawin -in "$B.manifest.json" -sigfile signature
SUM=$(sha256sum "$B.tar.gz" | cut -d' ' -f1)
[ "${#SUM}" = 64 ] && grep -qF -- "$SUM" "$B.manifest.json" \
  && grep -qF -- "\"version\": \"$V\"" "$B.manifest.json" && echo "das Archiv ist das signierte"
```

Dann entpackst du es (`tar -xzf "$B.tar.gz"`), legst sein `baylee-gateway` an
die Stelle von deinem und startest das. Zustandsordner und Datenbank bleiben, wie
sie sind.

## Wichtige Einstellungen

| Variable | Wirkung |
| --- | --- |
| `DATABASE_URL` | Pflicht. |
| `PORT` | Port, auf dem es lauscht (Standard `28766`). |
| `BAYLEE_BIND` | Adresse, auf der es lauscht (Standard `127.0.0.1`, nur dieser Rechner; `0.0.0.0` für alle Schnittstellen). |
| `BAYLEE_AGENT_TOKEN` | Das Geheimnis eines Agenten, den du selbst betreibst. Gesetzt startet das Gateway keinen. |
| `BAYLEE_GATEWAY_NAME` | Der Name, den Clients für das Gateway zeigen. |
| `BAYLEE_REGISTRATION` | Ob ein Baylee-Account, der neu auf diesem Gateway ist, hereinkommt. Nicht gesetzt oder `open`: jeder (die Einstellung der offenen Beta). `off`: niemand Neues. `invite`, die Einstellung der geschlossenen Beta, lässt das Gateway jetzt nicht mehr starten. Accounts gehören Baylee Central, nie dem Gateway. |
| `BAYLEE_AUTH_MODE` | Wen das Gateway hereinlässt: `guests` (Gäste), `central` (Accounts von Baylee Central) oder `mixed` (beide). Ist sie nicht gesetzt, entscheidet die Admin-Konsole (*Wer hereinkommt*); solange dort niemand gewählt hat, lässt ein mit Central verbundenes Gateway Baylee-Accounts herein und jedes andere Gäste. Gesetzt gilt sie und sperrt diese Wahl. `BAYLEE_GUEST_CAP` begrenzt die gleichzeitigen Gäste (Standard 1000). |
| `BAYLEE_TRUSTED_PROXIES` | Adresse deines Reverse Proxys, damit die Ratenbegrenzung die echte Client-IP sieht. |
| `BAYLEE_ART_PATH` / `BAYLEE_DECK_IMAGE_PATH` | Wo Kartenbilder zwischengespeichert und hochgeladene Hüllen/Matten abgelegt werden (`off` schaltet sie ab). |
| `BAYLEE_SOCIAL` / `BAYLEE_SOCIAL_KEEP_DAYS` | Freunde und Chat (`off` schaltet sie ab); wie viele Tage eine nicht zugestellte Nachricht bleibt (1–30, Standard 14). |
| `BAYLEE_REPLAY_JOBS` | Wie viele Replays gleichzeitig berechnet werden (Standard 4; `0` schaltet Replays ab). |
| `BAYLEE_TERMS_PATH` | Deine Nutzungsbedingungen: eine Markdown-Datei oder ein Ordner mit `terms.<lang>.md`-Dateien, darunter `terms.en.md`. Spieler stimmen ihnen bei der Anmeldung und nach jeder Änderung zu. |
| `BAYLEE_IMPRESSUM_URL` | Ein Link auf dein Impressum, den die Clients zeigen. |
| `BAYLEE_ENGINE_URL` | Setzen, wenn der Agent auf einem anderen Rechner läuft. |
| `BAYLEE_SOURCE_URL` | Wo der Quellcode deines Builds liegt, falls du ihn verändert hast (AGPL §13). |
| `BAYLEE_FEEDBACK_URL`, `…_TOKEN`, `…_KEY` | Optional: <kbd>F8</kbd>-Berichte an einen Feedback-Dienst weiterleiten. |

Das Gateway beantwortet `GET /source` mit Lizenz, Version und Commit, ohne
Anmeldung. Die AGPL verlangt, dass du den Nutzern deines Servers den
Quellcode anbietest, und diese Route erledigt das für dich.

## Wer neu hereinkommt

`BAYLEE_REGISTRATION=open`, oder die Variable nicht zu setzen, lässt jeden
Neuen herein; `off` lässt keinen Baylee-Account herein, der neu auf deinem
Gateway ist, und über Gäste entscheidet allein `BAYLEE_AUTH_MODE`. Die
Schlüssel der geschlossenen Beta und der Befehl `baylee-gateway invite` sind
weg: Ein Gateway, das noch auf `BAYLEE_REGISTRATION=invite` steht, startet
nicht, bis du `open` oder `off` wählst.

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

Für durchsuchbaren Kartentext in 19 Sprachen lädst du einmal alle Sprachen
(freiwillig):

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
[docs/feedback.md § Running it](../feedback.md#running-it); ohne den
Dienst lehnt das Gateway Berichte mit „reports are not configured“ ab.

## Gateway-Modelle (optional)

Um deinen Spielern Modelle anzubieten, betreibst du neben dem Gateway einen
**Sitz-Agenten** (`baylee-seathost`), mit `BAYLEE_SEATHOST_TOKEN` auf beiden
Seiten. Seine Modelle, ihre Schlüssel und ihre Ausgabengrenzen liegen auf
dem Rechner des Sitz-Agenten; die Admin-Konsole richtet sie ein und
entscheidet, wer welches Modell setzen darf. Einzelheiten stehen in
[docs/llm-seat.md § A hosted seat](../llm-seat.md#a-hosted-seat) und in
[docs/protocol.md](../protocol.md) §„Hosted language-model seats“.
