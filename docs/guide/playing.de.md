# Baylee spielen

[English](playing.md) · **Deutsch** · [zurück zum README](../../README.de.md)

- [Der erste Start](#der-erste-start)
- [Accounts und Gäste](#accounts-und-gäste)
- [Decks](#decks)
- [Tische](#tische)
- [Die Tasten](#die-tasten)
- [Zuschauen und wiederkommen](#zuschauen-und-wiederkommen)
- [Booster-Draft](#booster-draft)
- [LAN-Party](#lan-party)
- [Freunde und Chat](#freunde-und-chat)
- [Replays](#replays)
- [Ein Problem melden](#ein-problem-melden)

## Der erste Start

Baylee beginnt auf seiner Anmeldeseite. Von dort geht es so weiter:

- **Offline spielen** bringt dich sofort in die Lobby: Decks, Deckbauer und
  Partien gegen die Haus-KI. Das braucht keinen Account und keinen Server. Die
  Kartenbilder lädt Baylee von Scryfall, wenn der Rechner online ist.
- **Anmelden** mit einem Baylee-Account und dann ein Gateway (einen
  Baylee-Server) wählen. **Baylee Sanctuary**, das öffentliche, steht schon in
  der Liste; weitere fügst du über ihre Adresse hinzu.
- **Ohne Konto weiter** zeigt dieselbe Liste, für Gateways, die Gäste
  hereinlassen.

<kbd>?</kbd> zeigt auf jedem Bildschirm jede Taste, die gerade wirkt.

Die **Lobby** ist eine Taverne mit einem runden Tisch. Die Dinge darauf sind
die Wege ins Spiel: Die Deckbox ist *Spielen*, der Schild *Ranked*, der kleine
Turm der *Turm*, die Sanduhr die *Aufgaben* für den Tag und die Woche, die Karte
das *Abenteuer*, und das Buch ist dein Profil mit deinen Rängen, Auszeichnungen,
Decks und Partien. In einem kleinen Fenster und auf dem Handy sind dieselben
Orte Kacheln in einer Liste.

## Accounts und Gäste

**Auf Baylee Sanctuary** meldest du dich mit einem **Baylee-Account** an, der
bei Baylee Central liegt, dem Account-Dienst des Projekts. Du legst ihn auf der
Website an, unter [baylee.app/register](https://baylee.app/register?lang=de):
ein *Benutzername* (3 bis 24 Zeichen: Buchstaben a–z, Ziffern und dazwischen
`.`, `_` oder `-`) und ein Passwort. Eine E-Mail-Adresse wird nicht verlangt.
Den Benutzernamen siehst nur du; andere sehen einen Anzeigenamen und ein kurzes
Kennzeichen, etwa `Alice#af03`. Die Anmeldung holt deine Gateway-Liste und
deine Einstellungen zurück. Die Sitzung verlängert sich selbst, solange Baylee
läuft, bis zu 12 Stunden, danach meldest du dich neu an.

Vor dem ersten Gateway zeigt der Client die **Nutzungsbedingungen von Baylee
Central**; deine Zustimmung bleibt beim Account, ein anderer Rechner fragt also
nicht noch einmal. Auf der Website kannst du in deinem Account unter dem
Datenschutz deine Daten exportieren und den Account löschen.

**Ein Account aus der Zeit vor beta.8** auf Baylee Sanctuary braucht keinen
neuen: Wenn du dich zum ersten Mal im Client damit anmeldest, mit demselben
Benutzernamen und Passwort, zieht er zu Baylee Central um, und deine Decks und
Einstellungen kommen mit. Das geht bis zum 30. Juni 2027; danach kann ein
Account, der nicht umgezogen ist, nicht mehr umziehen.

**Auf einem Gateway, das Gäste hereinlässt**, etwa einem, das ein Freund für
eure Runde betreibt, wählst du nur einen Anzeigenamen. Ein Gast kann Decks
bauen und spielen, aber keine Hüllen oder Spielmatten hochladen. Er wird
gelöscht, wenn er sich abmeldet, nach 30 Tagen ohne Nutzung oder jederzeit im
Client; alles, was dazugehört, geht mit. Wen ein Gateway hereinlässt (Gäste,
Baylee-Accounts oder beide), entscheidet sein Betreiber.

Ein Gateway kann eigene **Nutzungsbedingungen** haben: Du siehst sie, wenn du
dich dort zum ersten Mal anmeldest, und wieder, wenn sie sich ändern. Nennt der
Betreiber ein Impressum, verlinkt der Client es unter *Über*, bei den
Bedingungen und unter *Einstellungen → Netzwerk*.

## Decks

Im Deckbauer durchsuchst du den Kartenpool (auf Wunsch nur Karten, die genau
wie gedruckt spielen), stellst Hauptdeck, Sideboard und Commander zusammen,
behältst die Manakurve im Blick und wählst für jede Karte einen Druck. Ein Deck
lässt sich als Text importieren und exportieren: Baylees eigenes Format, JSON,
YAML und Moxfields Textexport
([docs/play/deck-format.md](../play/deck-format.md), englisch). Der Deckbauer
prüft das Deck gegen sein Format samt Bannliste und warnt, wenn eine Karte noch
nicht wie gedruckt spielt. Das Gateway hebt jede Version eines Online-Decks
auf, und ein registrierter Account kann einem Deck eine eigene Hülle und
Spielmatte geben. Eine Karte, die der Betreiber des Gateways gesperrt hat, ist
markiert, mit dem Grund.

Die **Bannlisten** stehen mit ihrem Verlauf im Client. European Highlander
folgt der Liste seines eigenen Rats und aktualisiert sich selbst
([docs/play/banlists-and-formats.md](../play/banlists-and-formats.md),
englisch).

## Tische

Eröffne einen Tisch mit 2 bis 8 Plätzen und, wenn du willst, einem Namen und
einem Passwort. Als Gastgeber bestimmst du

- **wer wo sitzt**: ein anderer Spieler, die Haus-KI in der Stufe, die du
  wählst, oder ein [Sprachmodell](language-models.de.md). Du kannst einen
  Spieler auch wieder vom Tisch nehmen;
- **die Teams**, auch Two-Headed Giant, das Startleben und freie Mulligans;
- **die Zeit für jede Entscheidung**, von 10 Sekunden bis 60 Minuten, oder
  ohne Uhr;
- **welche Formate** der Tisch zulässt, welche Bannliste für jedes davon gilt
  und ob sie bindend ist oder nur warnt;
- ob andere **zuschauen** dürfen.

Ein Deck mit Commander spielt Commander. Jeder wählt sein Deck und sagt
*Bereit*, und der Gastgeber startet. Ist das Spiel vorbei, kann der Tisch noch
einmal spielen.

Die **Haus-KI** spielt in fünf fairen Stufen, *Anfänger*, *Locker*, *Solide*,
*Scharf* und *Experte*: Sie sieht, was ihr Platz sieht. Eine sechste, *Seher
(unfair)*, schaut auch in verdeckte Karten und sagt das schon im Namen.

## Die Tasten

Das Spiel fragt, und du antwortest: Was du spielen kannst, leuchtet, und die
Leiste unten sagt, was gefragt ist. Im Team könnt ihr einander eure Hände
zeigen. Du spielst mit der Maus oder ganz mit der Tastatur. Die wichtigsten
Tasten:

| Taste | Bewirkt |
| --- | --- |
| <kbd>Leertaste</kbd> | Bestätigen / Priorität abgeben / bezahlen |
| <kbd>Enter</kbd> | Mit der Karte unter dem Cursor handeln, sonst passen |
| <kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd>, <kbd>E</kbd> | Karten-Cursor bewegen; die Karte darunter spielen oder wählen |
| <kbd>Esc</kbd> | Abbrechen (Schritt für Schritt), eine aufgedeckte Karte wegklicken |
| <kbd>Tab</kbd> / <kbd>⇧ Tab</kbd> | Vorspulen bis zur nächsten Phase / zum nächsten Zug (Entscheidungen bleiben deine) |
| <kbd>F6</kbd> / <kbd>F7</kbd> | Stapel abhandeln lassen / in diesem Zug nichts mehr |
| <kbd>K</kbd> / <kbd>B</kbd>, <kbd>Y</kbd> / <kbd>N</kbd> | Mulligan: behalten / Karte unter die Bibliothek; ja / nein |
| <kbd>T</kbd>, <kbd>Cmd</kbd>/<kbd>Alt</kbd> halten | Kartentext statt Bild (umschalten / nur solange gedrückt) |
| <kbd>Shift</kbd> über einer Vorschau | Karte auf Rückseite oder andere Hälfte drehen |
| <kbd>G</kbd>, <kbd>L</kbd> | Zonen-Browser (Friedhöfe, Exil, Stapel), Spielprotokoll |
| <kbd>F8</kbd> | Fehler melden |
| <kbd>?</kbd> | Alle Tasten, die gerade wirken |

Jede Taste lässt sich in den Einstellungen neu belegen, und ein angemeldeter
Account speichert die Belegung mit dem Account. Die vollständige Liste steht in
[docs/keyboard-map.md](../keyboard-map.md) (englisch).

## Zuschauen und wiederkommen

Lässt ein Tisch es zu, kann jeder, der am Gateway angemeldet ist, in der Lobby
*Zuschauen* drücken und das Spiel aus der öffentlichen Sicht verfolgen: keine
Hände, keine verdeckten Karten. Die Spieler sehen, wie viele zuschauen.

**Bricht deine Verbindung ab**, wartet dein Platz auf dich: Der Client
verbindet sich von selbst neu, bis das Fenster des Tisches vorbei ist (drei
Minuten, wenn der Tisch nichts anderes festlegt), und die anderen sehen einen
Countdown. Bist du nicht rechtzeitig zurück, spielt die Haus-KI deinen Platz,
bis du wieder da bist. Nach einem Neustart führt die Lobby zurück zu einer
Partie oder einem Tisch, der auf dich wartet.

## Booster-Draft

*Spielen → Draft*, auf einem Gateway. Jedes Set, dessen Karten alle spielbar
sind, wird mit Boostern gedraftet, die wie die gedruckten gebaut sind;
*Baylee-Packs* mischen aus allen Karten, und ein *Cube* nimmt deine eigene
Liste. Ein Draft hat zwei, vier, sechs oder acht Plätze und auf Wunsch ein
Passwort. Freie Plätze füllt das Haus, und es wählt für dich, wenn deine Zeit
abläuft. Danach baust du aus den gedrafteten Karten ein Deck mit mindestens 40
Karten und spielst die Runden
([docs/client-lobby.md § Booster draft](../client-lobby.md#booster-draft),
englisch).

## LAN-Party

Leute in einem Netzwerk spielen zusammen, ohne Account, ohne Server und ohne
Internet. Das geht zwischen Rechnern mit Windows, macOS und Linux; alle
brauchen dieselbe Version von Baylee.

**Eröffnen:** Wähle *Offline spielen*, dann *Spielen*, und öffne die Einladung,
die auf dem Tisch liegt (oder *LAN-Party* im Menü). Gib deinen Namen ein und
drücke *Party eröffnen*. Baylee zeigt eine Adresse und einen sechsstelligen
Code: Nenne beides deinen Gästen. Du kannst niemanden mehr hereinlassen, einen
neuen Code machen und jemanden wegschicken.

**Beitreten:** Öffne dasselbe Blatt, tippe die Adresse des Gastgebers und dann
den Code ein.

Gut zu wissen:

- Das Spiel läuft auf dem Rechner des Gastgebers. Wer diesen Rechner
  beherrscht, könnte alle Handkarten sehen, und Baylee sagt das, bevor du
  beitrittst. Wir erfahren von einer LAN-Party nichts.
- **Windows** fragt den Gastgeber einmal, ob andere im Netzwerk sich verbinden
  dürfen. Dein Netzwerk muss dort als *privat* gelten. Ein Schalter in den
  Einstellungen nimmt die Erlaubnis zurück.
- **macOS** fragt vielleicht, ob Baylee das lokale Netzwerk nutzen darf, nach
  einem Update auch noch einmal.
- **Linux** fragt nichts. Läuft eine Firewall, öffne den TCP-Port 28799.
- Ein Handy oder der Browser kann nicht mitspielen.

Wie es funktioniert und wie es geschützt ist, steht in
[docs/play/lan-party.md](../play/lan-party.md) (englisch).

## Freunde und Chat

Auf einem Gateway mit Chat (Baylee Sanctuary hat ihn) zeigt die
**Freundesleiste** deine Freunde und ob sie online sind, spielen oder
zuschauen. Einen Freund fügst du mit Name und Kennzeichen hinzu
(`Alice#af03`), mit einem Einladungslink oder aus den Spielern, mit denen du
zuletzt gespielt hast. Aus der Zeile eines Freundes heraus kannst du ihm
zuflüstern, an seinem Tisch zuschauen oder ihn an deinen einladen. Gruppen sind
Chats für mehrere Freunde. Am Tisch hat jeder, der dort sitzt, einen
Tischchat, und jedes Team seinen eigenen. Der Reiter *Lobby* ist ein Chat für
alle auf dem Gateway.

**Was verschlüsselt ist.** Flüstern, Gruppen-, Tisch- und Teamnachrichten
sind **Ende-zu-Ende-verschlüsselt**: Sie werden auf dem Rechner des
Absenders für die Rechner der Personen im Gespräch verschlossen, und nur
diese können sie öffnen. Der Lobby-Chat ist es nicht: Er ist öffentlich,
das Gateway reicht ihn als Klartext weiter und behält seine letzten 50
Zeilen nur im Speicher, bis es neu startet. Ehrlich gesagt heißt die
Verschlüsselung:

- **Der Server kann deine Nachrichten nicht lesen.** Er leitet sie weiter
  und bewahrt sie verschlüsselt auf, bis sie zugestellt sind, höchstens 14
  Tage (der Betreiber kann 1 bis 30 wählen; bei einem Gast 1 Tag).
- **Der Server sieht aber**, wer wem wann schreibt, wie lang eine Nachricht
  ist, wer in einer Gruppe ist und wie sie heißt, wer mit wem befreundet ist
  und wer online ist und an welchem Tisch. Darüber führt er kein Protokoll.
- **Deine Geräte sind die Schwachstelle.** Eine Nachricht lässt sich auf
  jedem Gerät lesen, auf dem die Personen im Gespräch Baylee nutzen – solange
  diese Geräte wirklich ihre sind. Um sicherzugehen, vergleicht ihr die
  **Sicherheitsnummern** (die Schloss-Zeile oben im Chat öffnet sie). Wer
  deinen Rechner benutzen kann, solange der Chat entsperrt ist, kann den
  darauf gespeicherten Verlauf lesen.
- **Deine Schlüssel schließt dein Passwort ab.** Auf deinem Rechner liegen
  Chat-Schlüssel und Verlauf in einem Tresor, den dein Account-Passwort
  öffnet (*Chat entsperren*; *Chat sperren* schließt ihn wieder). Mit einem
  Baylee-Account werden sie zusätzlich gesichert, schon auf deinem Rechner
  verschlüsselt, sodass ein neuer Rechner sie zurückbekommt. Die Schlüssel
  eines Gastes liegen nur im Speicher.
- **Der Tischchat** geht nur an die Personen, die am Tisch sitzen.
  Zuschauer, die Haus-KI und Sprachmodelle bekommen nie Chat, und Chat ist
  nie Teil einer Spielaufzeichnung oder eines Replays.
- **Meldest du eine Nachricht**, schickst du genau diese eine Nachricht an
  die Moderation des Gateways, nichts sonst aus dem Gespräch.

In den Einstellungen des Chats legst du fest, wer dir zuflüstern darf, wie lange
dein Verlauf bleibt, die Töne und die Liste deiner Geräte. Was das Gateway genau
speichert, steht in [docs/privacy.md](../privacy.md) (englisch).

## Replays

*Replays* in der Kopfzeile der Lobby schlägt dein Buch bei deinen Partien auf:

- **Spiele gegen das Haus**, auf deinem Rechner gespeichert (die letzten 20
  und alle, die du archivierst).
- **Online-Spiele**, an denen du gesessen hast, vom Gateway, auf jedem
  Rechner, an dem du dich anmeldest.

Ein Replay hat unten am Tisch eigene Bedienelemente: eine Zeitleiste
mit einem Feld pro Zug, Abspielen und Anhalten, einen Moment oder einen Zug
vor und zurück, Anfang und Ende und Geschwindigkeiten von ½× bis 8× (die
Tasten: <kbd>Leertaste</kbd>, <kbd>←</kbd> <kbd>→</kbd>, <kbd>⇧ ←</kbd>
<kbd>⇧ →</kbd>, <kbd>Pos1</kbd> <kbd>Ende</kbd>, <kbd>-</kbd> <kbd>=</kbd>).
Der Platz-Schalter wählt, **wessen Sicht** du siehst: deinen eigenen Platz,
den öffentlichen Tisch, alle Hände zugleich oder den Platz eines anderen
Spielers.

**Wer deine verdeckten Karten sieht.** Für jedes Online-Spiel entscheidest
du, ob die anderen Spieler in seinen Replays deine Hand und deine
Bibliothek sehen dürfen. Bei Spielen ab beta.7 ist die Freigabe **an**,
solange du sie nicht abschaltest (der Bildschirm am Spielende zeigt das
Häkchen, und das Menü des Spiels bei deinen Replays ändert es jederzeit). Bei
Spielen vor beta.7 ist sie aus, weil damals niemand gefragt wurde. Die Haus-KI
und Sprachmodelle geben immer frei. Ein Platz, dessen Spieler Nein gesagt hat,
trägt ein Schloss, und seine Hand bleibt verdeckt.

**Gelöscht wird nichts.** *Archivieren* nimmt ein Spiel aus deiner Liste (und
bringt es auch zurück); die Aufzeichnung bleibt auf dem Gateway, weil
Spielaufzeichnungen die Haus-KI trainieren und beim Ausbalancieren der Decks
helfen ([docs/privacy.md](../privacy.md) sagt, was eine Aufzeichnung enthält:
keinen Chat, und keine Namen mehr, sobald ein Account gelöscht ist). Ein Replay
spielt die heutige Version der Engine noch einmal; wo sich das nicht gegen das
prüfen lässt, was der Tisch damals zeigte, markiert es die Zeitleiste.

## Ein Problem melden

Drücke <kbd>F8</kbd> am Tisch oder in der Lobby, oder nimm *Problem melden* im
Menü. Ein Bericht geht an das Gateway, an dem du angemeldet bist. Er enthält
immer seine Art, deinen Text, die Client-Version und am Tisch die Kennung des
Spiels.

Alles Weitere hat **je ein Häkchen**, und jedes Häkchen ist zu Beginn gesetzt:
Nimm weg, was du lieber für dich behältst, bevor du *Senden* drückst. Die
Häkchen sind System und Hardware, der Tisch, wie du ihn siehst, dein
Spielprotokoll (mit Spielern umbenannt in „Spieler A“, „Spieler B“, …), deine
Einstellungen, ein Bild nur des Baylee-Fensters und am Tisch die ganze
Aufzeichnung des Spiels (jeder Zug und die Karten jedes Platzes, keine Namen).
„Was gesendet wird“ zeigt jedes Byte. Sitzungsschlüssel und Chat werden nie als
Text gesendet; ein offenes Chatfenster ist auf dem Bild, also schließe es oder
nimm das Häkchen beim Bild weg.

Nach einem Absturz fragt der nächste Start einmal, ob Absturzberichte gesendet
werden dürfen. Bist du an keinem Gateway angemeldet, geht der Bericht direkt an
die Adresse, die der Build nennt; nennt er keine, wird nichts gesendet.
[docs/privacy.md](../privacy.md) (englisch) listet alles, was Client, Gateway
und Feedback-Dienst speichern.
