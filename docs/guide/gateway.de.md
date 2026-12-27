# Ein eigenes Gateway betreiben

[English](gateway.md) · **Deutsch** · [zurück zum README](../../README.de.md)

Ein Gateway ist der Server, an dem sich Spieler anmelden. Du kannst eines für
deine eigene Runde betreiben: alles, was das öffentliche kann, auf deinem
eigenen Rechner. Eigene Accounts legt ein Gateway nicht an: Deines lässt seine
Spieler als Gäste herein (`BAYLEE_AUTH_MODE=guests`), wo Baylee Sanctuary die
Accounts von Baylee Central nutzt. Für einen Abend in einem Netzwerk brauchst
du das alles nicht: Eine [LAN-Party](playing.de.md#lan-party) eröffnest du im
Spiel selbst. Ein Spiel läuft in drei Arten von Prozessen:

- **`baylee-gateway`** verwaltet Spieler, Decks, Räume, Freunde, Chat und
  Replays. Es führt selbst keine Regeln aus und braucht PostgreSQL.
- **`baylee-agent`** startet pro Spiel einen Engine-Prozess, wenn das
  Gateway darum bittet.
- **`baylee-engine-server`** ist ein Spiel. Es verbindet sich zurück zum
  Gateway.

Diese Seite ist eine Anleitung. Maßgeblich sind
[docs/protocol.md](../protocol.md) und der Abschnitt *Environment* in
[docs/dev/environment.md](../dev/environment.md).

## 1. Datenbank

```bash
docker compose up -d          # PostgreSQL 18 aus compose.yaml
export DATABASE_URL=postgres://baylee:baylee@127.0.0.1:5432/baylee
```

Ändere das Passwort für alles, was von außen erreichbar ist. Seine Tabellen
legt das Gateway selbst an und migriert sie.

## 2. Bauen und starten

```bash
cargo build --release -p baylee-gateway -p baylee-agent -p baylee-engine-server

export BAYLEE_AGENT_TOKEN=$(openssl rand -hex 32)   # gemeinsam für Gateway und Agent
RUST_LOG=info BAYLEE_GATEWAY_NAME="Mein Tisch" BAYLEE_AUTH_MODE=guests ./target/release/baylee-gateway   # lauscht auf 127.0.0.1:28766
RUST_LOG=info ./target/release/baylee-agent        # findet baylee-engine-server neben sich
```

Ohne `RUST_LOG=info` protokollieren die Server nichts. Ohne verbundenen
Agenten kann das Gateway Räume anzeigen, aber kein Spiel starten (`503`).

Das Gateway lauscht nur auf diesem Rechner (`127.0.0.1`), bis du etwas
anderes sagst. Hinter dem HTTPS-Proxy aus Schritt 6 genügt das. Sollen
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

## 3. Wichtige Einstellungen

| Variable | Wirkung |
| --- | --- |
| `DATABASE_URL` | Pflicht. |
| `PORT` | Port, auf dem es lauscht (Standard `28766`). |
| `BAYLEE_BIND` | Adresse, auf der es lauscht (Standard `127.0.0.1`, nur dieser Rechner; `0.0.0.0` für alle Schnittstellen). |
| `BAYLEE_AGENT_TOKEN` | Das Geheimnis des Agenten. Ohne es kann sich kein Agent verbinden. |
| `BAYLEE_GATEWAY_NAME` | Der Name, den Clients für das Gateway zeigen. |
| `BAYLEE_REGISTRATION` | Ob ein Baylee-Account, der neu auf diesem Gateway ist, hereinkommt. Nicht gesetzt oder `open`: jeder (die Einstellung der offenen Beta). `off`: niemand Neues. `invite`, die Einstellung der geschlossenen Beta, lässt das Gateway jetzt nicht mehr starten. Accounts gehören Baylee Central, nie dem Gateway. |
| `BAYLEE_AUTH_MODE` | Wen das Gateway hereinlässt: `guests` (Gäste), `central` (Accounts von Baylee Central, der Standard) oder `mixed` (beide). Ist sie nicht gesetzt, entscheidet die Admin-Konsole (*Wer hereinkommt*); gesetzt gilt sie und sperrt diese Wahl. Ein Gateway ohne Verbindung zu Central lässt noch keinen Central-Account herein, also setze für deine eigene Runde `guests`. `BAYLEE_GUEST_CAP` begrenzt die gleichzeitigen Gäste (Standard 1000). |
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

## 4. Wer neu hereinkommt

`BAYLEE_REGISTRATION=open`, oder die Variable nicht zu setzen, lässt jeden
Neuen herein; `off` lässt keinen Baylee-Account herein, der neu auf deinem
Gateway ist, und über Gäste entscheidet allein `BAYLEE_AUTH_MODE`. Die
Schlüssel der geschlossenen Beta und der Befehl `baylee-gateway invite` sind
weg: Ein Gateway, das noch auf `BAYLEE_REGISTRATION=invite` steht, startet
nicht, bis du `open` oder `off` wählst.

## 5. Die Kartentabelle

Das Gateway muss wissen, welche Karten jedes Format erlaubt und welche es
bannt. Das holt es sich selbst: Beim ersten Start lädt es Scryfalls englische
Massendatei (etwa 80 MB) im Hintergrund in seine Datenbank und frischt sie
einmal am Tag auf. Einzurichten ist nichts, und Spiele laufen derweil. Bis die
Tabelle da ist, werden Decks nicht gegen Bannlisten geprüft, und auf deinem
Gateway finden keine Ranglistenspiele statt. Deine Spieler kommen trotzdem in
die Rangliste: Die Partie läuft dann auf einem anderen Gateway. Wie die Tabelle
steht, sagen das Startprotokoll und die Admin-Konsole (Schritt 7).
`BAYLEE_CATALOG_UPDATES=off` schaltet das ab; dann füllst du sie mit den
Befehlen unten selbst. Ein Neustart ist danach nicht nötig.

Für durchsuchbaren Kartentext in 19 Sprachen lädst du einmal alle Sprachen
(freiwillig):

```bash
RUST_LOG=baylee_catalog=info cargo run --release -p baylee-catalog -- ingest                 # alle Sprachen, ~390 MB Download
RUST_LOG=baylee_catalog=info cargo run --release -p baylee-catalog -- ingest --english-only  # ~80 MB
```

## 6. HTTPS davor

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

## 7. Fehlerberichte und Admin-Konsole (optional)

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

## 8. Gateway-Modelle (optional)

Um deinen Spielern Modelle anzubieten, betreibst du neben dem Gateway einen
**Sitz-Agenten** (`baylee-seathost`), mit `BAYLEE_SEATHOST_TOKEN` auf beiden
Seiten. Seine Modelle, ihre Schlüssel und ihre Ausgabengrenzen liegen auf
dem Rechner des Sitz-Agenten; die Admin-Konsole richtet sie ein und
entscheidet, wer welches Modell setzen darf. Einzelheiten stehen in
[docs/llm-seat.md § A hosted seat](../llm-seat.md#a-hosted-seat) und in
[docs/protocol.md](../protocol.md) §„Hosted language-model seats“.

## 9. Anmeldung über Baylee Central (optional)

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
