# Die Dokumentation von Baylee

[English](README.md) · **Deutsch** · [zurück zur Projektseite](../README.de.md)

Baylee ist ein inoffizielles, kostenloses Fan-Programm, um Magic: The
Gathering zu spielen: ein Programm, das die Regeln kennt, die Server, auf denen
Partien laufen, und ein 3D-Tisch zum Spielen. Diese Seite schickt dich zum
richtigen Dokument. Nimm die Zeile, die auf dich passt.

Die Anleitungen gibt es auf Deutsch und Englisch, alles für Entwickler nur auf
Englisch.

| Du… | Fang hier an |
| --- | --- |
| willst **spielen** | [Baylee installieren](guide/install.de.md), dann [Baylee spielen](guide/playing.de.md) |
| willst **ein Gateway betreiben** (einen Server) für deine Gruppe | [Ein eigenes Gateway betreiben](guide/gateway.de.md) |
| **entwickelst** und bist zum ersten Mal hier | [The whole system](overview/system.md), dann [Your first hour](dev/first-hour.md) |
| willst **das Projekt beurteilen** | [Für Bevy-Leute](#für-bevy-leute) · [Für Sicherheitsleute](#für-sicherheitsleute) |

## Baylee in Bildern

Jede Seite ist ein Bildschirm Text und ein Bild. So verstehst du am schnellsten,
wie Baylee funktioniert. Die Seiten sind auf Englisch.

| Seite | Die Frage, die sie beantwortet |
| --- | --- |
| [The whole system](overview/system.md) | Welche Programme gibt es, und wer spricht mit wem? |
| [A game, from the table to the result](overview/a-game.md) | Was passiert zwischen „Tisch öffnen“ und „gewonnen“? |
| [Hidden information](overview/hidden-information.md) | Warum kann ein verändertes Programm des Gegners deine Hand nicht sehen? |
| [How a card gets into the game](overview/a-card.md) | Wie wird aus einem gedruckten Satz etwas, das die Regeln spielen können? |
| [What the client draws, and when](overview/a-frame.md) | Wie wird aus einer Nachricht ein Bild auf dem Tisch? |
| [How a gateway updates itself](overview/gateway-update.md) | Wie kommt eine neue Version, ohne dass Partien enden? |
| [How a release is made](overview/a-release.md) | Was liegt zwischen einer fertigen Änderung und einem signierten Download? |

## Für Spieler

| Du willst… | Lies |
| --- | --- |
| installieren, aktualisieren oder an der Warnung des Systems vorbei | [Baylee installieren](guide/install.de.md) |
| Tisch, Decks, Drafts, Replays und Tasten kennenlernen | [Baylee spielen](guide/playing.de.md) |
| einen Abend lang in einem Netzwerk spielen | [LAN-Party](guide/playing.de.md#lan-party) |
| gegen ein Sprachmodell spielen | [Gegen ein Sprachmodell spielen](guide/language-models.de.md) |
| wissen, was über dich gespeichert wird | [Privacy](privacy.md) (Englisch) |

## Für alle, die ein Gateway betreiben

| Du willst… | Lies |
| --- | --- |
| eins starten, benennen und HTTPS davorsetzen | [Ein eigenes Gateway betreiben](guide/gateway.de.md) |
| eine Einstellung nachschlagen | [Environment variables](dev/environment.md) (Englisch) |
| deine Spieler mit ihrem Baylee-Account hereinlassen und Ranglistenpartien ausrichten | [Mit Baylee Central verbinden](guide/gateway.de.md#3-mit-baylee-central-verbinden-optional) |
| verstehen, wie es sich aktualisiert | [How a gateway updates itself](overview/gateway-update.md) (Englisch) |

## Für Entwickler

Alles Weitere ist auf Englisch: [For developers](README.md#for-developers) führt
zu den Befehlen, zur Architektur und zu jedem Fachgebiet.

## Für Bevy-Leute

Das Programm ist eine einzige Bevy-Anwendung für den Desktop, mit einer
Android-Testversion und einer kleinen Browser-Version. Wie sie gebaut ist,
zeigen [What the client draws, and when](overview/a-frame.md), das lange
Nachschlagewerk [Client](client.md) und die
[End-to-end-Tests](dev/e2e.md), die das echte Programm bedienen.

## Für Sicherheitsleute

Programme der Spieler, Gateways und Baylee Central vertrauen einander nicht
mehr als nötig. Lies zuerst die Behauptungen, dann prüfe sie:

- [Hidden information](overview/hidden-information.md): was ein Platz am Tisch
  geschickt bekommt, und welche Tests das festhalten.
- [Signing in](central-login.md): was das Programm mit einem Passwort macht, und
  warum kein Gateway je eins bekommt.
- [The protocol](protocol.md): jede Verbindung, womit sie geöffnet wird, und
  ihre Grenzen.
- Etwas gefunden? [`SECURITY.md`](../SECURITY.md) sagt, wie du es uns
  vertraulich meldest.
