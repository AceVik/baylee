# Gegen ein Sprachmodell spielen

[English](language-models.md) · **Deutsch** · [zurück zum README](../../README.de.md)

Einen Platz kann auch ein Sprachmodell spielen, etwa eines hinter der API
von Anthropic oder einer OpenAI-kompatiblen API, oder ein lokales Modell in
LM Studio. Es spielt aus genau dem, was dieser Platz sehen würde, über
dieselben Fragen, die auch ein Mensch beantwortet. Der Name eines Spielers
wird nie an ein Modell geschickt: Die Plätze heißen `P1`, `P2`, … und der
eigene Platz des Modells „du“. Der Raum zeigt, welches Modell auf welchem
Platz sitzt, bevor jemand *Bereit* sagt.

Es gibt zwei Wege.

## Ein Modell, das der Server anbietet

Manche Gateways bieten **Gateway-Agenten** an: Modelle, die der Betreiber des
Servers betreibt und bezahlt. Der Betreiber legt für jedes Modell fest, welche
Spieler es an den Tisch setzen dürfen. Darfst du, bietet ein freier Platz in
deinem Raum **Gateway-Agent** an: Such einen aus, und er setzt sich. Auf
deinem Rechner brauchst du dafür nichts.

## Dein eigenes Modell, mit deinem eigenen Schlüssel

Das geht im Desktop-Client, auf jedem Gateway, und kostet, was dein Anbieter
berechnet.

1. **Ein Profil anlegen.** Öffne **Einstellungen → Sprachmodelle** und wähle
   eine Vorlage: Anthropic, OpenAI, DeepSeek, LM Studio auf diesem Rechner.
   Ein Profil sagt, welcher Anbieter und welches Modell spielen und wie
   gründlich das Modell nachdenkt.
2. **Einen Schlüssel geben.** Füge den Schlüssel ins Schlüsselfeld ein und
   drücke *Merken*. Er landet im Schlüsselbund deines Systems
   (macOS-Schlüsselbund, Windows-Anmeldeinformationsverwaltung, der Secret
   Service unter Linux), nie in einer Datei, und das Fenster zeigt ihn nie
   wieder an. Ein lokales Modell in LM Studio braucht keinen Schlüssel.
3. **Grenzen setzen.** Tages- und Monatsgrenzen in Dollar oder Tokens, dazu
   ein Budget pro Spiel. Jedes Spiel reserviert sein Budget, bevor es sich
   setzt, und rechnet danach ab; das Fenster zeigt, was heute und in diesem
   Monat ausgegeben wurde.
4. **Es an den Tisch setzen.** In einem Raum, den du leitest, drückst du auf
   einem freien Platz **Sprachmodell**, wählst Profil, Modell und Deck und
   wartest, bis der Platz *Bereit* zeigt: Vorher prüft die Brücke, ob das
   Modell antwortet.

Wie es hineinkommt: Dein Client holt sich beim Gateway ein kurzlebiges
**Platz-Ticket** (Chair Ticket) für diesen Platz und gibt es an die
Sitz-Brücke weiter (`baylee-seat`, die mit dem Client ausgeliefert wird).
Das Modell sitzt dann als *dein* Vertreter auf dem Platz, mit einem Namen
`LLM-…` und ohne eigenen Account; bist du mit einem Account angemeldet, klappt
das also auch auf einem Gateway ohne Gäste. Scheitert das Modell, läuft ihm die
Zeit davon oder antwortet es etwas Unzulässiges, beantwortet das Haus diese eine
Frage für es.

**Für Bastler** läuft dieselbe Brücke auch im Terminal. Starte ein lokales
Gateway und einen Agenten ([Ein eigenes Gateway betreiben](gateway.de.md))
und dann:

```bash
cargo run -p xtask -- dev-table --bridge profile:<name> --play   # du auf Platz 0, das Modell auf Platz 1
cargo run -p xtask -- dev-table --bridge house --play             # das Haus über dieselbe Brücke, zur Probe
```

Die Brücke schreibt, was sie gefragt und was das Modell geantwortet hat,
nach `target/seat-transcripts/`. Die Einstellungsdatei, die Grenzen und die
Anbieter beschreibt [docs/llm-seat.md](../llm-seat.md) (englisch). Auch ein
Agent, der MCP spricht, kann einen Platz nehmen:
[docs/client/client-mcp.md](../client/client-mcp.md) (englisch).
