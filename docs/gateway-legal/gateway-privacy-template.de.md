<!-- version: 2026-10-21 -->
<!-- updated: 2026-10-21 -->

# Datenschutzhinweise dieses Gateways

Diese Hinweise gelten für dieses Baylee-Gateway. Für dein Konto bei Baylee
Central gilt deren [Datenschutzerklärung](https://baylee.app/datenschutz).

*Mustertext des Baylee-Projekts. Er beschreibt, was die Gateway-Software ab
Werk verarbeitet. Jeder Betreiber passt die Angaben in eckigen Klammern an
und ergänzt, was er zusätzlich tut. Er ersetzt keine Rechtsberatung.*

## 1. Verantwortlicher

Verantwortlich ist **[Name und Anschrift des Betreibers, wie im Impressum
des Gateways]**.

## 2. Was das Gateway verarbeitet

- **Anmeldung:** deine Konto-ID bei Baylee Central, dein Benutzer- und
  Anzeigename, Sitzungen (als Prüfwert gespeichert) und kurzlebige Tickets.
  Dein Passwort erreicht das Gateway nie. *Art. 6 Abs. 1 lit. b DSGVO*
- **Spielen:** Tische und Lobby (im Arbeitsspeicher), deine Decks samt
  Versionen, deine Einstellungen, hochgeladene Kartenhüllen und
  Spielmatten. *Art. 6 Abs. 1 lit. b DSGVO*
- **Freunde und Chat:** Freundschaften, Anfragen, Blockierungen, Gruppen, die
  öffentlichen Schlüssel deiner Geräte und deine Chat-Einstellungen.
  Nachrichten an Freunde, Gruppen und Tische sind Ende-zu-Ende-verschlüsselt;
  das Gateway hält noch nicht zugestellte Nachrichten verschlüsselt bereit
  und kann sie nicht lesen. Der Lobby-Chat ist öffentlich und nicht
  verschlüsselt: Das Gateway gibt ihn an alle Verbundenen weiter und hält die
  letzten 50 Nachrichten im Arbeitsspeicher, bis es neu startet.
  *Art. 6 Abs. 1 lit. b DSGVO*
- **Spielaufzeichnungen:** jede hier gespielte Partie mit allen Aktionen und
  Karten, daneben welches Konto auf welchem Platz saß und ob du deine
  verdeckten Karten im Replay zeigst. Für Replays und Fehlersuche. *Art. 6
  Abs. 1 lit. b DSGVO* Bei öffentlichem Profil sehen andere beendete
  Ranglistenpartien und offene Partien aus Zuschauersicht. *Art. 6 Abs. 1
  lit. f DSGVO* Eine laufende freie Partie steht bis zu ihrem Ende auch in
  der Datenbank, damit sie einen Neustart übersteht.
- **Annahme der Bedingungen:** welche Fassung du wann angenommen hast; der
  Nachweis liegt in deinem Konto bei Baylee Central. *Art. 6 Abs. 1 lit. b
  und c DSGVO*
- **Meldungen und Moderation:** gemeldete Inhalte (bei einer gemeldeten
  Chatnachricht deren Text, den dein Gerät mitschickt), Entscheidungen und
  Sperren. *Art. 6 Abs. 1 lit. c und f DSGVO*
- **Fehlerberichte**, die du sendest, mit den Anhängen, die du angehakt
  lässt; das Gateway leitet sie an [den Dienst, an den der Betreiber
  Fehlerberichte schickt] weiter. Sie bleiben deinem Konto über ein
  Pseudonym zugeordnet, damit der Betreiber nachfragen und dir antworten
  kann; ein Bildschirmfoto zeigt, was dein Fenster zeigte, auch Namen und
  Chat am Tisch. Sie dienen nur der Fehlersuche und der Antwort an dich.
  *Art. 6 Abs. 1 lit. f DSGVO* (ein Spiel ohne Fehler)
- **Betrieb und Moderation:** Administratoren sehen, wer gerade spielt, an
  welchem Tisch und mit wem, und die letzten Partien eines Kontos mit Farben
  und Kommandeur jedes Platzes. [Nur wenn `BAYLEE_ADMIN_WATCH_EVERYTHING`
  eingeschaltet ist: Sie sehen auch die Decks der Konten und Partien und beim
  Folgen einer Partie alle Hände und was verdeckt liegt, nie den Chat.] *Art. 6
  Abs. 1 lit. f DSGVO* (ein sicherer und fairer Betrieb)
- **Sicherheit:** IP-Adressen und eingegebene Anmeldenamen kurzzeitig im
  Arbeitsspeicher, um Missbrauch zu bremsen, und Server-Protokolle.
  *Art. 6 Abs. 1 lit. f DSGVO* (sicherer Betrieb)

- **Training der Spiel-KI und Balancing:** Aufzeichnungen, anonymisiert:
  ohne Konto, Partie-ID und Zeitpunkt. [Streiche diesen Punkt, wenn du
  Aufzeichnungen nicht dafür verwendest; nennst du weitere Zwecke, dann mit
  Rechtsgrundlage und wie man widerspricht.] *Art. 6 Abs. 1 lit. f DSGVO*
  (ein besserer Computergegner)

[Nur wenn das Gateway Sprachmodell-Plätze anbietet: Sitzt ein Sprachmodell
eines externen Anbieters am Tisch, erhält dieser Anbieter nur die Sicht
dieses Platzes; alle Spieler heißen dabei „P1“, „P2“ …, Namen, Konten und
Kennungen werden nie übermittelt. Nenne den Anbieter, die Rechtsgrundlage
und, falls er außerhalb des Europäischen Wirtschaftsraums sitzt, die
Grundlage der Übermittlung.]

## 3. Empfänger

- **Hosting:** [Anbieter und Ort; als Auftragsverarbeiter].
- **Baylee Central** bestätigt deine Anmeldung.
- **[Der Dienst für Fehlerberichte]** erhält die Berichte, die du sendest.
- **Andere Spieler** sehen, was das Spiel ihnen zeigt: deinen Anzeigenamen,
  deine öffentlich gespielten Karten, deine Kartenhüllen und Matten.

## 4. Speicherdauer

- Sitzungen: 12 Stunden ohne Nutzung; Tickets: Sekunden bis Minuten.
- Decks, Einstellungen, Freunde, Gruppen: bis du sie oder dein Konto löschst.
- Noch nicht zugestellte Nachrichten: bis zur Zustellung, höchstens
  [14] Tage.
- Kartenhüllen und Matten: solange ein Konto oder ein Deck sie verwendet.
- Spielaufzeichnungen: [Dauer]. Löschst du dein Konto, wird die Verbindung
  zu dir aufgehoben.
- Server-Protokolle: [Dauer].
- Sicherungen: [Dauer].

## 5. Deine Rechte

Du hast die Rechte aus Art. 15 bis 21 DSGVO (Auskunft, Berichtigung,
Löschung, Einschränkung, Übertragbarkeit, Widerspruch) und kannst dich bei
einer Datenschutz-Aufsichtsbehörde beschweren. Vieles kannst du in den
Einstellungen selbst erledigen; sonst genügt eine Nachricht an die
Kontaktdaten im Impressum des Gateways.
