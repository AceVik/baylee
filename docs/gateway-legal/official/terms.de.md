<!-- version: draft -->
<!-- updated: 2026-12-26 -->

# Nutzungsbedingungen für Baylee

Gateway unter https://gateway.baylee.app · Fassung [FASSUNG] · Stand: [DATUM]

**Entwurf für die Open Beta, nicht in Kraft.** Vor der Veröffentlichung werden alle Stellen [OFFEN: …] und [ANNAHME: …] geklärt und entfernt und [FASSUNG], [DATUM] und [STICHTAG] eingesetzt.

Diese Bedingungen sind verbindlich in deutscher Sprache. Eine englische Übersetzung gibt es; bei Abweichungen gilt die deutsche Fassung.

## Was ist neu in dieser Fassung

- Anmeldung über Baylee Central, kein Passwort auf dem Gateway, keine Beta-Schlüssel und Gastkonten mehr (Abschn. 3.5, 4, 16.3; Zahlen in Klammern auch unten).
- Mindestalter 13 Jahre (5).
- Freunde, Gruppen, Nachrichten über Baylee Central; alte Freundschaften und Gruppen am Gateway gelöscht (9a).
- Ranglistenpartien und Aufgaben (9.8), eigene Bannlisten (6.1), Kartenhüllen und Spielmatten aus dem Inventar (16.3).
- Fehlerberichte an Baylee Central, gemeldete Chat-Nachrichten an den Feedback-Dienst (10). [OFFEN: Vor der Veröffentlichung auf dem Server `BAYLEE_REPORTS_TO=central` und `BAYLEE_DIRECT_REPORT_KEY` setzen; der Code dafür ist fertig.]
- Sicherungen verschlüsselt bei Google Drive (16.3, 16.6, 16.8).
- Neue Adresse https://gateway.baylee.app; Impressum und Kontaktformular auf https://baylee.app (2.1, 10.9).
- Mana-Aufzeichnung mit pseudonymem Spielerschlüssel (9.1, 9.4, 16.3, 16.5).
- Gehostete KI-Sitze (8.11), Höchstfristen (10.7, 16.3), veränderte Clients (7.3).
- Hinweise von Rechteinhabern (14.6); Verantwortung nur für eigene Dienste (2.2, 15.4).
- Administratoren können Partien folgen (6.3, 16.6); KI-Gegner melden Fehler (10.1).

## Das Wichtigste in Kürze

Diese Kurzfassung hilft beim Lesen; verbindlich sind die nummerierten Abschnitte.

- Baylee ist ein kostenloses, privates Fan-Projekt in der Beta-Phase: Ausfälle, Fehler und Datenverlust sind möglich.
- Du spielst mit deinem Baylee-Konto von Baylee Central; der Gateway erfährt nie dein Passwort.
- Spiel fair, auch im Chat: kein Schummeln, keine Fehler ausnutzen (melde sie), kein Belästigen, keine Bots.
- Jede Partie wird vollständig und ohne zeitliche Grenze aufgezeichnet; Mitspieler sehen in Wiederholungen, was du sahst, wenn du nicht abwählst. Ich verkaufe keine Daten und betreibe kein Tracking.
- Nachrichten an Tisch, Team und einzelne Spieler sind Ende-zu-Ende-verschlüsselt, der Lobby-Chat nicht.
- Deine Daten auf diesem Gateway löschst du jederzeit im Client.

## 1. Begriffe

- **Baylee**: das Projekt insgesamt: Gateway, Baylee Central, Client, Feedback-Dienst, Quellcode.
- **Gateway**: der von mir betriebene Spielserver unter https://gateway.baylee.app mit den Spielprozessen, die dort Partien ausführen, der Startseite https://gateway.baylee.app/ (Zugang zur Verwaltung) und, soweit angeboten, der Web-Version des Clients unter https://gateway.baylee.app/play/.
- **Baylee Central**: der ebenfalls von mir betriebene Kontodienst unter https://baylee.app mit deinem Baylee-Konto; es gelten seine eigenen Nutzungsbedingungen und Datenschutzerklärung (https://baylee.app/datenschutz).
- **Feedback-Dienst**: der Dienst unter https://feedback.baylee.app, der gemeldete Chat-Nachrichten, Nachrichten aus dem Kontaktformular von baylee.app und die anonyme Zählung speichert und über den die Administratoren den Gateway verwalten.
- **Administratoren**: ich und Personen, die ich mit Betrieb, Fehlerbehebung oder Moderation betraue und zur Vertraulichkeit verpflichte; derzeit nur ich.
- **Baylee-Konto**: dein Konto bei Baylee Central. **Konto**: das mit ihm verknüpfte Konto auf dem Gateway. **Altkonto**: ein Konto, das vor dem 22. Oktober 2026 auf dem Gateway mit Benutzernamen und Passwort angelegt wurde (Abschn. 4.6).
- **Ranglistenpartie**: eine Partie, für die Baylee Central zwei Konten einander zuteilt und deren Ergebnis in die Wertung bei Baylee Central eingeht. **Aufgabe**: eine tägliche oder wöchentliche Aufgabe von Baylee Central, deren Partie auf dem Gateway gespielt wird.
- **Haus-KI**: die Computergegner und Stellvertreter, die der Gateway stellt. **Tisch**, **Sitz**, **Zuschauer**: ein Raum in der Lobby, an dem eine Partie gespielt wird; ein Platz an ihm; wer eine Partie ohne Teilnahme verfolgt.
- **KI-Sitz**: ein Sitz, an dem ein Sprachmodell spielt. **Seat-Bridge**: das Hilfsprogramm, das einen KI-Sitz mit dem Sprachmodell verbindet; außer bei gehosteten KI-Sitzen läuft es auf deinem Gerät. **Gehosteter KI-Sitz**: ein KI-Sitz, dessen Seat-Bridge und Modellzugang ich betreibe (Abschn. 8.10).
- **Stuhl-Ticket**: ein kurzlebiger Einmal-Schlüssel, mit dem eine Seat-Bridge einen Sitz einnimmt. **Sitz-Token**, **Verbindungs-Ticket**: Schlüssel für eine Spiel-, Lobby-, Zuschauer- oder Chat-Verbindung.
- **Aufzeichnung**: das vollständige Protokoll einer Partie (Abschn. 9). **Wiederholung**: eine aus ihr neu berechnete Ansicht (Abschn. 9.7). **Bericht**: ein Fehler-, Absturz- oder Ideenbericht oder eine gemeldete Chat-Nachricht (Abschn. 10). **Chat**: Tisch-, Team- und Lobby-Chat (Abschn. 9a); **Gerät** (im Chat): eine Installation des Clients mit eigenen Chat-Schlüsseln für dein Konto.
- **Inhalte**: alles, was du auf dem Gateway hinterlegst oder über ihn versendest (Namen, Decks, Bannlisten, Notizen, Bilder, Chat-Nachrichten, Berichtstexte). **Client**: das Programm, mit dem du spielst (Desktop, Mobilgerät, Browser).

## 2. Betreiber, Geltungsbereich und Vertragsschluss

**2.1 Betreiber.** Den Gateway und den Feedback-Dienst betreibt AceVik als Privatperson, unentgeltlich und nicht gewerblich („ich“). Du erreichst mich unter mail@baylee.app und über das Kontaktformular unter https://baylee.app/de/contact. Name und Anschrift stehen im Impressum: https://baylee.app/impressum.

**2.2 Geltungsbereich.** Diese Bedingungen regeln deine Nutzung des Gateways und des Feedback-Dienstes. Für dein Baylee-Konto und alles bei Baylee Central (Freunde, Gruppen, persönliche Nachrichten, Online-Status, Ranglisten, Aufgaben, Inventar) gelten dessen Bedingungen und Datenschutzerklärung. Fremde Gateways, Forks (Kopien und Abwandlungen von Baylee), Server und Websites betreiben andere in eigener Verantwortung nach eigenen Bedingungen; ich kontrolliere sie nicht. Ich bin nur für Dienste und Programme verantwortlich, die ich selbst betreibe oder veröffentliche (diesen Gateway, den Feedback-Dienst, Baylee Central) und nur sie kann ich ändern oder offline nehmen. Offline gegen den Computer gelten nur die Lizenzen nach Abschn. 14, bei einem Bericht oder der anonymen Zählung die Abschn. 10 und 16.

**2.3 Vertragsschluss.** Der Nutzungsvertrag kommt zustande, wenn du diese Bedingungen im Client mit „Annehmen & weiter“ annimmst. Der Client fragt bei der ersten Anmeldung und nach jeder Änderung; annehmen kannst du erst nach Anzeige des ganzen Textes. Baylee Central speichert, welche Fassung du wann angenommen hast.

**2.4 Unentgeltlichkeit.** Die Nutzung ist kostenlos: keine kostenpflichtigen Funktionen, keine Käufe im Spiel, keine Werbung; ich werde keine Zahlung von dir verlangen.

**2.5 Verhältnis zur Softwarelizenz.** Die Software von Baylee steht unter der GNU Affero General Public License 3.0 (Abschn. 14.4). Diese Bedingungen schränken deine Rechte daraus nicht ein; sie regeln nur die Nutzung meines Gateways.

**2.6 Abrufbarkeit.** Die geltende Fassung zeigt der Client und liefert der Gateway unter https://gateway.baylee.app/terms als Datensatz aus.

## 3. Der Dienst und seine Beta-Phase

**3.1 Leistung.** Der Gateway ermöglicht dir, eine Umsetzung der Regeln eines Sammelkartenspiels online zu spielen: gegen Menschen, die Haus-KI oder mit KI-Sitzen, mit Lobby, Tischen, Deckverwaltung, eigenen Bannlisten, Kartentexten und -bildern, Zuschauen, Wiederholungen und Chat, und trägt Ranglistenpartien und Partien von Aufgaben aus, die Baylee Central vermittelt.

**3.2 Beta.** Baylee ist in der Beta-Phase. Das bedeutet insbesondere:

- Funktionen können unvollständig oder fehlerhaft sein, Karten oder Regeln falsch umgesetzt; sie können sich ändern, hinzukommen oder wegfallen.
- Daten, auch Decks und Einstellungen, können verloren gehen oder zurückgesetzt werden; über Rücksetzungen informiere ich vorher, soweit möglich.
- Laufende Partien können abbrechen.

Sichere wichtige Decks über die Exportfunktion des Deckbaus.

**3.3 Kein Anspruch auf Verfügbarkeit.** Ich stelle den Gateway freiwillig bereit; einen Anspruch auf Verfügbarkeit, Leistung oder Funktion gibt es nicht (Abschn. 11).

**3.4 Versionen.** Client und Gateway müssen zur selben Version passen. Einen veralteten Client kann der Gateway abweisen.

**3.5 Zugang.** Ich kann die Anmeldung neuer Konten zulassen, beschränken oder ausschließen; bestehende bleiben unberührt. Gäste ohne Baylee-Konto lässt der Gateway nicht zu (Abschn. 4.5).

**3.6 Angebote Dritter.** Kartendaten und -bilder stammen von Scryfall, Downloads und Quellcode liegen bei GitHub, für eigene KI-Sitze nutzt du Anbieter deiner Wahl. Es gelten deren Bedingungen; ich habe keinen Einfluss darauf. Den Anbieter eines gehosteten KI-Sitzes wähle ich (Abschn. 8.10).

## 4. Baylee-Konto und Altkonto

**4.1 Baylee-Konto.** Du meldest dich mit deinem Baylee-Konto an, das du bei Baylee Central anlegst (https://baylee.app). Anmeldenamen, Passwort und eine freiwillige E-Mail-Adresse verwaltet Baylee Central; der Gateway erhält sie nicht. Bei der Anmeldung bestätigt Baylee Central dem Gateway dein Baylee-Konto und nennt den Anzeigenamen mit Kürzel („Name#1a2b“), unter dem dich andere sehen. Der Gateway führt dazu ein eigenes, verknüpftes Konto.

**4.2 Namen.** Alle Namen (Anzeige-, Tisch-, Deck-, Bannlisten- und KI-Sitz-Namen) müssen Abschn. 7 entsprechen.

**4.3 Persönliche Nutzung.** Dein Konto ist persönlich; du darfst es nicht verkaufen, vermieten oder weitergeben. Mehrere Konten sind erlaubt, solange du sie nicht nutzt, um Sperren oder Begrenzungen zu umgehen oder Ergebnisse oder Ranglisten zu manipulieren.

**4.4 Sicherheit.** Für die Sicherheit deines Baylee-Kontos (Passwort, Wiederherstellungscode) gelten die Bedingungen von Baylee Central. Eine Anmeldung am Gateway bleibt 12 Stunden gültig und verlängert sich bei Benutzung; endet deine Sitzung bei Baylee Central, endet sie hier ebenfalls. Missbrauch deines Kontos melde mir.

**4.5 Keine Gäste.** Dieser Gateway lässt keine Gäste ohne Baylee-Konto zu (Abschn. 4.1). Das ändert nur eine neue Fassung dieser Bedingungen.

**4.6 Altkonten.** Ein Altkonto meldet sich über Baylee Central an und zieht bei der ersten Anmeldung dorthin um; Einstellungen, Decks und Versionsgeschichte nimmt es mit. Auf dem Gateway bleibt es unter Anzeigenamen und Kürzel bestehen, verknüpft mit deinem Baylee-Konto. Ein Passwort speichert der Gateway seit dem 19. November 2026 nicht mehr; was Baylee Central für noch nicht umgezogene Altkonten aufbewahrt und wie lange, beschreibt dessen Datenschutzerklärung.

**4.7 Daten löschen.** Deine Daten auf diesem Gateway löschst du jederzeit im Client unter Einstellungen → „Account löschen“. In einem Schritt werden gelöscht: Konto und Anmeldungen hier, Decks mit Versionsgeschichte, Bannlisten, Einstellungen, Ansprüche an hochgeladenen Bildern (ein Bild ohne anderen Anspruch mit seiner Datei), Chat-Geräte, Blockierungen aus der Zeit vor Baylee Central, noch nicht zugestellte Nachrichten von und an dich und Archivierungen von Wiederholungen. Deine Plätze werden geräumt, eine laufende Partie spielt die Haus-KI zu Ende. Was bleibt, steht in Abschn. 16.10. Dein Baylee-Konto löschst du bei Baylee Central; löschst du nur dieses, bleiben deine Daten hier, bis du sie löschst oder mich bittest, und du kannst dich nicht mehr anmelden: lösche sie zuerst hier. Kannst du den Client nicht nutzen, schreib mir mit Anzeigenamen samt Kürzel; ich kann einen Nachweis verlangen, dass das Konto dir gehört.

## 5. Mindestalter und Minderjährige

**5.1** Baylee ist für Menschen ab 13 Jahren gedacht; jüngere Kinder dürfen den Gateway nicht nutzen. Dasselbe verlangt Baylee Central für das Baylee-Konto.

**5.2** Bist du noch nicht 18, brauchst du für diese Bedingungen die Zustimmung deiner Eltern oder anderer Erziehungsberechtigter.

**5.3** Bist du noch nicht 16, darfst du Absturzberichte, die auf einer Einwilligung beruhen (Abschn. 10.5), nur mit Zustimmung eines Elternteils senden (Art. 8 DSGVO).

**5.4** Ich prüfe kein Alter. Erfahre ich, dass ein Konto einem Kind unter der Altersgrenze gehört, darf ich es löschen.

## 6. Deine Inhalte und Rechte daran

**6.1 Was dazugehört.** Inhalte sind insbesondere Namen von Tischen und KI-Sitzen, Tischpasswörter, Decks (mit Namen, Beschreibung, Kartennotizen), Bannlisten (mit Namen, Anmerkungen), hochgeladene Kartenhüllen und Spielmatten, Chat-Nachrichten sowie Texte und Fensterbilder von Berichten.

**6.2 Deine Rechte bleiben deine.** Du behältst alle Rechte an deinen Inhalten und räumst mir nur das einfache, unentgeltliche, nicht übertragbare Recht ein, sie zu speichern, zu vervielfältigen und darzustellen, soweit der Betrieb es braucht; bei Bildern auch, sie zuzuschneiden, zu verkleinern, neu zu kodieren, Mitspielern an deinem Tisch zu zeigen und unter ihrer Bildadresse auszuliefern. Eine gemeldete Chat-Nachricht darf ich zur Moderation verwenden. Das Recht endet mit dem Löschen; Kopien in Sicherungen und Zwischenspeichern verschwinden mit deren Ablauf. Für Berichte gilt auch 10.6.

**6.3 Wer was sieht.** Alle Angemeldeten finden dein Konto über „Name#Kürzel“ und sehen Anzeigenamen und Kürzel. In der Lobby sehen sie offene und laufende Tische mit Tischnamen, Gastgeber, Namen und Decknamen der Sitzenden, Spieldauer, Zahl der Zuschauer und Anbieter eines gehosteten KI-Sitzes. Mitspieler sehen, was die Regeln zeigen, und deine Kartenhüllen und Spielmatten. Wählt der Gastgeber eine deiner Bannlisten, sehen alle am Tisch ihren Namen und ihre Karten, nie, wem sie gehört; andere sehen nur, dass der Tisch eine Bannliste hat. Erlaubt der Gastgeber Zuschauer (voreingestellt), kann jeder Angemeldete zusehen, auch an einem Tisch mit Passwort, und sieht Namen der Sitzenden und den offenen Tisch, nichts Verborgenes. Administratoren können einer laufenden Partie folgen, auch wenn der Gastgeber keine Zuschauer erlaubt, und der Tisch erfährt davon nichts. Anders als Zuschauer sehen sie auch alle Hände, Bibliotheken und Sideboards und was verdeckt liegt, aber keinen Chat; niemand sonst bekommt davon etwas gezeigt. Wer mit dir saß, sieht in Wiederholungen deinen aktuellen Anzeigenamen samt Kürzel, die Partie und deine verborgenen Karten (Abschn. 9.7). Deine Decks sieht sonst niemand, außer in einer Partie, der ein Administrator zusieht. Hochgeladene Bilder ruft jeder mit der Adresse ab, auch ohne Anmeldung; Browser und Zwischenspeicher dürfen sie bis zu einem Jahr aufbewahren. Was Freunde über Baylee Central sehen, steht in Abschn. 9a.1.

**6.4 Deine Zusicherung.** Lade nur Bilder hoch und verwende nur Texte, an denen du die nötigen Rechte hast. Auf Bildern dürfen keine Personen ohne Einwilligung erkennbar sein und keine fremden Marken oder Logos, die du nicht verwenden darfst. Inhalte, auch Chat-Nachrichten, dürfen nicht gegen Gesetze oder Abschn. 7 verstoßen.

**6.5 Löschen.** Decks und Bannlisten löschst du im Client. Ein hochgeladenes Bild wird gelöscht, sobald kein Konto es mehr beansprucht, spätestens mit deinen Daten auf dem Gateway; einzelne Bilder entferne ich auf Anfrage. Zum Chat siehe Abschn. 9a.4.

**6.6 Rechtswidrige Inhalte melden.** Hältst du einen Inhalt für rechtswidrig oder verstoßend, schreib mir an mail@baylee.app, wo er ist und warum; eine Chat-Nachricht meldest du im Client (Abschn. 10.8). Ich prüfe jede Meldung zügig.

**6.7 Entfernen durch mich.** Ich darf Inhalte entfernen oder sperren, die rechtswidrig sind oder gegen Abschn. 7 verstoßen; das Verfahren regelt Abschn. 12.

## 7. Verhalten und Fair Play

**7.1 Respekt.** Belästige, bedrohe oder beleidige niemanden. Verboten sind insbesondere Hassrede, Diskriminierung, sexuelle oder pornografische Inhalte, Gewaltverherrlichung und verfassungswidrige Kennzeichen, auch in Namen, Decks, Bildern, Chat-Nachrichten oder Berichten.

**7.2 Keine Täuschung.** Gib dich nicht als andere Person aus, auch nicht als mich oder als Vertreter von Wizards of the Coast oder Scryfall.

**7.3 Fair Play.** Verschaffe dir keinen unfairen Vorteil. Verboten ist insbesondere, verborgene Informationen auszuspähen oder zuspielen zu lassen, Spielzüge zu verfälschen, außerhalb der Teams (auch im Chat) Absprachen zu Lasten anderer zu treffen oder Partien zu verschenken, um Ergebnisse oder Ranglisten zu verfälschen. Veränderte Clients darfst du nach der AGPL nutzen, aber nicht für einen solchen Vorteil oder um Begrenzungen zu umgehen; für die Anmeldung über Baylee Central gilt Abschn. 5 von dessen Bedingungen.

**7.4 Fehler und Lücken melden, nicht ausnutzen.** Nutze Fehler in Regeln oder Programm nicht aus, sondern melde sie über das Berichtsformular oder an mail@baylee.app. Sicherheitslücken meldest du nur mir und veröffentlichst sie erst, wenn ich sie angemessen beheben konnte. Wer in gutem Glauben eine Lücke meldet, verstößt nicht gegen diese Bedingungen, solange er keine fremden Daten abruft, niemandem schadet und nicht mehr testet als nötig.

**7.5 Automatisierung.** Spiele selbst. Bots, Skripte und automatisiertes Spielen sind nicht erlaubt, außer der Haus-KI und den KI-Sitzen der App (Abschn. 8); in Ranglistenpartien spielst du ausschließlich selbst. Verboten ist auch, Konten oder Nachrichten automatisiert anzulegen oder zu senden und Daten über den Gateway massenhaft abzurufen oder weiterzuverbreiten.

**7.6 Technische Integrität.** Greife den Gateway nicht an: keine Überlastung, kein Umgehen von Begrenzungen, kein Ausprobieren fremder Zugangsdaten, kein Zugriff auf fremde Konten, kein Weiterleiten des Gateways an Dritte.

**7.7 Schlüssel und Tickets.** Sitz-Tokens, Tickets, Anmeldungen und Spiel-Links mit einem Sitz-Token gibst du nicht weiter; ein Stuhl-Ticket gehört nur deiner eigenen Seat-Bridge. Tischpasswörter gibst du nur an Menschen, die du an deinen Tisch einlädst.

**7.8 Keine kommerzielle Nutzung.** Keine gewerbliche Nutzung, etwa Verkauf von Konten oder Plätzen.

**7.9 Folgen.** Verstöße können zu Maßnahmen nach Abschn. 12 führen.

**7.10 Chat.** Im Chat gelten die Abschn. 7.1 bis 7.3 ebenso. Verboten sind außerdem Spam, Werbung und kommerzielle Angebote, das Weitergeben personenbezogener Daten anderer ohne deren Einwilligung, das Erfragen von Passwörtern oder Zugangsdaten, das Umgehen einer Blockierung (etwa mit einem anderen Konto) und wissentlich falsche Meldungen. Ich handle meist erst auf eine Meldung (Abschn. 10.8).

## 8. Haus-KI, KI-Sitze und Seat-Bridges

**8.1 Haus-KI.** Der Gateway stellt Computergegner. Verlässt du eine laufende Partie oder bricht deine Verbindung ab, spielt nach der Wiederverbindungsfrist die Haus-KI deinen Sitz, bis du zurückkehrst; ihre Züge zählen wie deine. In einer Ranglistenpartie gibst du auf, wenn du sie absichtlich verlässt oder deine Bedenkzeit abläuft; bei Verbindungsabbruch hast du eine Wiederverbindungsfrist, brechen beide ab, endet die Partie ohne Sieger.

**8.2 KI-Sitze.** Der Desktop-Client kann über die Seat-Bridge auf deinem Gerät ein Sprachmodell an einen Sitz deines Tisches setzen. Du wählst den Anbieter (etwa Anthropic, eine OpenAI-kompatible Schnittstelle oder ein KI-Kommandozeilenwerkzeug mit deinem Abonnement). Für gehostete KI-Sitze gelten statt 8.3 bis 8.8 die Abschn. 8.10 bis 8.12.

**8.3 Dein Vertrag mit dem Anbieter.** Du brauchst ein eigenes Konto und gegebenenfalls einen eigenen Schlüssel beim Anbieter. Ich bin nicht Partei dieses Vertrags. Du trägst die Kosten und musst die Bedingungen des Anbieters einhalten, auch zu automatisiertem Spielen mit deinem Abonnement.

**8.4 Schlüssel.** Deine Anbieter-Schlüssel bleiben auf deinem Gerät (Schlüsselspeicher des Betriebssystems oder Umgebungsvariable, nie die Einstellungsdatei) und gehen nur an die Adresse des Anbieters, für die sie gespeichert sind, nie an den Gateway oder an mich. Für dein Gerät bist du selbst verantwortlich.

**8.5 Kosten und Grenzen.** Der Client bietet Ausgabegrenzen je Partie, Tag und Monat und ein Ausgabenbuch. Sie sind Schätzungen, keine Garantie; maßgeblich ist allein die Abrechnung deines Anbieters. Wird die Seat-Bridge hart beendet, zählt ihre Reservierung voll. Kosten bei deinem Anbieter erstatte ich nicht (Abschn. 15).

**8.6 Was an den Anbieter geht.** Die Seat-Bridge schickt dem Modell, was dein Sitz sieht: Spielfeld, deine Hand, die Liste deines Decks, das Spielprotokoll deines Sitzes und die jeweilige Frage. Andere Spieler erscheinen nur als „P1“, „P2“ usw.; keine Kennung der Partie, nichts vor deinem Sitz Verborgenes. Ist ein Profil deiner Seat-Bridge so eingestellt, fragt sie außerdem Scryfall nach Karten und ihren Regelhinweisen, nur mit dem Kartennamen. Das veranlasst du; der Anbieter verarbeitet sie in eigener Verantwortung, möglicherweise außerhalb der EU (etwa in den USA oder in China).

**8.7 Deine Verantwortung.** Ein KI-Sitz spielt in deinem Auftrag. Sein Name beginnt mit „LLM-“, Tisch und Aufzeichnung nennen dich; für sein Verhalten gilt Abschn. 7, als hättest du selbst gespielt.

**8.8 Stuhl-Tickets.** Für einen KI-Sitz holt dein Client ein Stuhl-Ticket, das nur einmal und nur kurz gilt (standardmäßig 120 Sekunden) und das er an deine Seat-Bridge weitergibt.

**8.9 Was die Aufzeichnung vermerkt.** Die Aufzeichnung hält fest, wer einen Sitz beantwortet hat: ein Mensch, die Haus-KI, ein Skript oder ein Sprachmodell mit Anbieter, Modellkennung und Denkstufe, auch bei gehosteten KI-Sitzen; Schlüssel, Profilnamen oder Anweisungstext enthält sie nie.

**8.10 Gehostete KI-Sitze.** Der Gastgeber eines Tisches kann einen gehosteten KI-Sitz wählen: ein Sprachmodell, das ich mit einer Seat-Bridge auf meinem Server und über meinen eigenen Zugang zum Anbieter betreibe, ohne dass du einen Schlüssel brauchst. Je Modell lege ich fest, ob alle Konten es nutzen dürfen, nur freigeschaltete oder niemand. Welche Modelle ich anbiete, bestimme ich; einen Anspruch darauf gibt es nicht. Die Kosten trage ich.

**8.11 Was beim gehosteten KI-Sitz an den Anbieter geht.** Wie in Abschn. 8.6 schickt die Seat-Bridge dem Anbieter nur den Spielstand, wie dieser Sitz ihn sieht, dazu Sitzordnung und Teams, Lebenspunkte und Kartenzahlen aller Sitze, Stapel und offene Zonen, Regeltexte der Karten und die Züge aller Sitze seit der letzten Frage. Nicht übermittelt werden Namen, Benutzernamen, Kontokennungen, IP-Adressen, Sprache oder Standort von Spielern, Decks und verborgene Karten anderer und Chat-Nachrichten; die Anfragen kommen von meinem Server. Das sind Spielzustände ohne Personenbezug: Der Anbieter kann keinen Spieler ermitteln und erhält nie die Zuordnung von Konto zu Sitz (Abschn. 9.1). Der Raum am Sitz zeigt den Anbieter, bevor jemand bereit ist; wer das nicht möchte, verlässt den Tisch vorher. Ich veranlasse diese Übermittlung; der Anbieter kann seinen Sitz überall haben, auch außerhalb der EU, und bewahrt Daten nach seinen Bedingungen auf.

**8.12 Wofür ein gehosteter KI-Sitz steht.** Er spielt für den Gastgeber, der ihn bestellt hat: Sein Name beginnt mit „LLM-“, und Tisch und Aufzeichnung nennen den Gastgeber. Ist sein Modell ausgelastet oder an seiner Grenze, spielt ein anderes, von mir bestimmtes Modell desselben Anbieters weiter, auch von Beginn an; erst wenn auch das nicht geht, spielt die Haus-KI den Sitz.

## 9. Aufzeichnungen, Wiederholungen, Auswertung und Training

**9.1 Was aufgezeichnet wird.** Jede Partie auf dem Gateway wird vollständig aufgezeichnet: Ausgangslage mit allen Decks, jeder Spielzug in Reihenfolge, alle Hände und Bibliotheken, auch verborgene Karten, sowie Angaben nach Abschn. 8.9. Die Aufzeichnung nennt keine Namen (nummerierte Sitze). Getrennt speichere ich, welches Konto auf welchem Sitz saß oder für wen eine Seat-Bridge spielte, und für die Liste der Wiederholungen Angaben wie Ergebnis, Zugzahl und je Sitz, ob ein Mensch, die Haus-KI oder ein Modell spielte.

Außerdem schreibt der Client bei jeder Partie auf dem Gateway für deinen Sitz auf, wie du Mana bezahlst (Mana-Aufzeichnung): welche Bezahlung er dir vorschlug, welche Quellen und Handkarten du hattest, was du getappt, gewählt und korrigiert hast, Zeiten in Millisekunden ab Beginn der Aufzeichnung, welche Zeilen der Aufzeichnung daraus wurden, Version des Clients und des vorschlagenden Programmteils und, wenn Baylee Central ihm eine gezeigt hat, deine Elo-Zahl. Der Gateway fügt Spielerschlüssel (Abschn. 9.4), Zahl deiner bisher aufgezeichneten Partien, Art des Sitzes und die Fassung dieser Bedingungen hinzu, unter der er sie annimmt, und nimmt sie nur an, wenn du die geltende Fassung angenommen hast. Namen, Chat und freien Text enthält sie nicht. Sie dient dem Training der KIs von Baylee (9.3) und ist Teil dieses Vertrags: Mit der Annahme stimmst du zu; ohne Zustimmung kannst du auf dem Gateway nicht spielen; abstellen kannst du sie nicht.

**9.2 Verborgene Informationen.** Die Aufzeichnung erhält niemand am Tisch. Außer zu meiner Auswertung (Abschn. 9.3) geht sie nur an einen Spielprozess, der eine Wiederholung berechnet (Abschn. 9.7), und mit allen Händen an Baylee Central, wenn jemand, der an der Partie saß, einen Bericht dazu sendet (Abschn. 10.2).

**9.3 Wozu ich Aufzeichnungen nutze.** Intern, um Fehler zu finden, die Regelumsetzung zu prüfen, Decks und Karten auszubalancieren und die KIs von Baylee zu entwickeln und zu trainieren, etwa die Haus-KI und die Mana-KI (sie lernt, wie Menschen Mana bezahlen). Dafür nutze ich die ganze Aufzeichnung; Freigaben (9.7) betreffen nur, was andere Spieler sehen.

**9.4 Pseudonymisiert, nicht anonym.** Solange gespeichert ist, welches Konto auf welchem Sitz saß, ist eine Aufzeichnung pseudonymisiert, nicht anonym. Für Balancing und Training verwende ich nur Auszüge des Spielinhalts ohne Kontokennungen und Namen; die Zuordnung von Konto zu Sitz geht nie ein. Der Auszug einer Mana-Aufzeichnung trägt aber einen pseudonymen Spielerschlüssel: einen Wert, den der Gateway mit einem geheimen Schlüssel aus deiner Kontokennung bildet und der für alle deine Partien gleich ist. Der geheime Schlüssel verlässt den Gateway nicht; wer ihn und deine Kontokennung hätte, könnte dich zuordnen, was ich nicht tue. Löschst du deine Daten, wird deine Kontokennung in der Zuordnung von Konto zu Sitz gelöscht (auch bei Seat-Bridge-Sitzen für dich) und dein Spielerschlüssel in den gespeicherten Mana-Aufzeichnungen geleert; die Partie bleibt als Spiel zwischen nummerierten Sitzen erhalten. Bereits exportierte Auszüge behalten den Spielerschlüssel (Abschn. 16).

**9.5 Aufbewahrung.** Aufzeichnungen lösche ich nicht, sondern bewahre sie ohne zeitliche Grenze auf. Archivierst du eine Partie, verschwindet sie nur aus deiner Liste der Wiederholungen („Archiviert“); Aufzeichnung, Listen deiner Mitspieler und deine Freigabe bleiben; deine Rechte nach Abschn. 16.9 bleiben unberührt.

**9.6 Partien auf deinem Gerät.** Spielst du im Client ohne Gateway gegen den Computer, speichert der Client die letzten 20 solcher Partien nur auf deinem Gerät. Sie verlassen es nur, wenn du sie einem Bericht ausdrücklich beifügst.

**9.7 Wiederholungen.** Jede Partie auf dem Gateway, an der du gesessen hast, kannst du im Client noch einmal ansehen, auch auf einem anderen Gerät; der Gateway berechnet sie bei jeder Anfrage neu und speichert sie nicht. Deinen Sitz zeigt sie, wie du ihn sahst. Ein anderer Sitz zeigt nur, was offen lag, außer er ist freigegeben oder gehört der Haus-KI oder einem KI-Sitz; dann zeigt sie, was dieser Sitz sah (Hand, Deckliste, was er sich ansehen durfte, verdeckte Karten, sein Spielprotokoll, seine automatischen Antworten), nie Uhren, Chat oder die übrige Reihenfolge seiner Bibliothek, und kann die Hände weiterer freigegebener Sitze zeigen. Was ein freigegebener Sitz von deinen Karten sehen durfte, kann in seiner Wiederholung erscheinen, auch wenn du nicht freigibst. Deine Freigabe ist für Partien seit dem [STICHTAG] voreingestellt an, für ältere aus; du änderst sie je Partie im Dialog am Ende oder später in der Liste, mit Wirkung für spätere Wiederholungen; sie bleibt, wenn du deine Daten auf dem Gateway löschst.

**9.8 Ranglistenpartien und Aufgaben.** Eine Ranglistenpartie teilt dir Baylee Central zu; der Gateway erhält dafür die Kennung der Zuteilung, das Format und die beiden Konten. Du reichst ein Deck ein, das danach nicht mehr geändert werden kann; der Gateway prüft es, bildet einen Prüfwert und lässt ihn sich von Baylee Central bestätigen. Am Ende meldet er Baylee Central das Ergebnis; die Wertung führt und veröffentlicht Baylee Central nach seinen Bedingungen. Bei einer Aufgabe meldet er das Ergebnis und die gemessene Spielzeit dieses Versuchs. Beide Partien werden wie jede andere aufgezeichnet (Abschn. 9.1 bis 9.5). Ab Spielbeginn zeigt Central deinem Gegner den übermittelten Decknamen und die Werte des Decks aus der Rangliste. Die eingereichte Deckliste bleibt dabei verborgen.

## 9a. Chat am Gateway

**9a.1 Was es gibt.** Am Gateway schreibst du an deinen Tisch, dein Team und, wenn sie es zulassen, an einzelne Spieler (flüstern). In der Lobby gibt es außerdem den öffentlichen Lobby-Chat für alle Angemeldeten. Er ist nicht verschlüsselt; alle Verbundenen und ich können ihn lesen. Der Gateway hält seine letzten 50 Nachrichten im Arbeitsspeicher, bis er neu startet. Freunde, Freundschaftsanfragen, Blockierungen, Gruppen, persönliche Nachrichten und Online-Status bietet Baylee Central an (es gelten dessen Bedingungen). Mit „Freunden zeigen, an welchem Tisch ich sitze“ (voreingestellt an; Einstellungen → Chat & Privatsphäre) teilt dein Client Baylee Central, solange du an einem Tisch ohne Passwort sitzt, Adresse des Gateways, Kennung der Partie, Tischnamen und Zahl der besetzten Plätze mit; dort stellst du auch ein, wer dir flüstern darf.

**9a.2 Ende-zu-Ende-Verschlüsselung.** Der Inhalt jeder Nachricht außer im Lobby-Chat (Text, Kartenverweise, Erwähnungen) wird auf dem Gerät des Absenders für die Geräte der Empfänger verschlüsselt und erst dort entschlüsselt. Der Gateway speichert nur Verschlüsseltes und hat keinen Schlüssel dafür; ich kann den Inhalt deiner Nachrichten deshalb weder lesen noch herausgeben, außer einer Nachricht, die jemand meldet (Abschn. 10.8). Das gilt, solange die Geräte, für die verschlüsselt wird, den Personen im Gespräch gehören: Der Gateway verwaltet das Verzeichnis der Geräteschlüssel für den Chat am Tisch, und ein manipulierter Server könnte ein fremdes Gerät hinzufügen und neue Nachrichten mitlesen. Dein Client zeigt jedes neue Gerät an; mit der Sicherheitsnummer prüfst du es.

**9a.3 Was ich trotzdem sehe.** Verschlüsselt ist nur der Inhalt. Der Gateway speichert die Geräte jedes Kontos (zufällige Kennung, öffentliche Schlüssel, Betriebssystem-Familie, wann eingerichtet und zuletzt verbunden) und zu jeder Nachricht bis zur Zustellung, welches Konto sie von welchem Gerät an welches Gespräch geschickt hat, wann und wie groß sie ist; im Arbeitsspeicher, wer verbunden ist und an welchem Tisch, und Einladungen an Tische. Daraus ist erkennbar, wer wann mit wem schreibt. Freundschaften, Anfragen und Gruppen aus der Zeit vor dem Umzug zu Baylee Central hat der Gateway mit den noch nicht zugestellten Nachrichten dieser Gruppen gelöscht. Blockierungen aus dieser Zeit bleiben gespeichert, bis du deine Daten auf dem Gateway löschst oder mich bittest, eine zu löschen. Nichts davon schreibe ich in ein Protokoll. Wer dir schreiben darf, sieht die öffentlichen Schlüssel deiner Geräte mit Betriebssystem-Familie und Einrichtungsdatum.

**9a.4 Speicherung und Löschen.** Der Gateway bewahrt eine Nachricht verschlüsselt nur auf, bis jedes Empfängergerät sie abgerufen hat, höchstens 14 Tage. Einen Verlauf speichert er nicht; er liegt verschlüsselt auf deinen Geräten, standardmäßig 30 Tage (einstellbar unter „Chat-Verlauf auf diesem Gerät behalten“). Zugestellte Nachrichten bleiben auf den Geräten der Empfänger, auch wenn du sie bei dir oder deine Daten löschst. Sicherungskopien können noch nicht zugestellte Nachrichten, weiter verschlüsselt, höchstens 14 Tage enthalten (Abschn. 16.3).

**9a.5 Deine Geräte.** Die Chat-Schlüssel eines Geräts verwahrt der Client verschlüsselt auf dem Gerät und in deinem verschlüsselten Konto bei Baylee Central, das nur du öffnen kannst. Wer dein entsperrtes Gerät benutzt, kann lesen und in deinem Namen schreiben. Verlierst du ein Gerät, entferne es von einem anderen aus unter Einstellungen → Chat & Privatsphäre und ändere dein Passwort bei Baylee Central. Nachrichten sind vom Gerät signiert; ein Empfänger kann nachweisen, dass eine von deinem Gerät stammt. Bis zu 5 Geräte je Konto.

**9a.6 Wer Nachrichten erhält.** Tisch- und Teamnachrichten gehen an die Konten, die beim Senden an diesem Tisch oder in diesem Team sitzen. Zuschauer, die Haus-KI und KI-Sitze, auch gehostete, erhalten keine. Chat gelangt nie in Spielprozesse, Aufzeichnungen, Wiederholungen, das Training der KIs von Baylee oder Berichte, außer einer gemeldeten Nachricht (Abschn. 10.8).

## 10. Fehlerberichte und Rückmeldungen

**10.1 Freiwillig.** Berichte sendest du nur, wenn du im Berichtsformular auf „Senden“ drückst. Absturzberichte sendet der Client erst, nachdem du dem einmal zugestimmt hast. Fällt einem KI-Gegner der Rangliste ein Fehler des Programms auf, meldet er ihn selbst: mit der Kennung der Partie, dem Zug, den beteiligten Karten und seiner Beschreibung, ohne deinen Namen. Der Client sagt dir das, bevor die Partie beginnt.

**10.2 Inhalt.** Ein Bericht enthält immer die Art des Berichts, deinen Text, die Version des Clients und, wenn du ihn an einem Tisch schreibst, die Kennung der Partie; der Gateway fügt die Aufzeichnung dieser Partie hinzu, wenn du dort saßt, mit den verborgenen Karten aller Mitspieler, aber ohne Namen. Verweist dein Text auf Karten oder Spieler, vermerkt der Bericht, welche Karte und welcher Sitz gemeint ist. Weitere Angaben kommen hinzu, wenn ihr Kästchen angehakt ist. Anfangs sind alle angehakt; was du abwählst, bleibt auf diesem Gerät abgewählt, nur die Aufzeichnung einer eigenen Partie ist bei jedem Bericht neu angehakt, außer du hast „Nie anbieten“ gewählt. „Zeigen, was gesendet wird“ zeigt vorher alles:

- System und Hardware: Betriebssystem, Prozessoranzahl, Grafikkarte, Fenstergröße, Sprache.
- Der Tisch, wie du ihn siehst, ohne Verborgenes und Spielernamen.
- Dein Spielprotokoll: auf Englisch, mit dir als „You“ und den anderen als „Player A“, „Player B“ usw.
- Einstellungen: Sprache, Anzeige, Lautstärke, Zahl der gespeicherten Gateways, Tastenbelegung und Automatik; nie Benutzername, Adressen oder Schlüssel.
- Bild des Baylee-Fensters: nur das Fenster des Clients beim Öffnen des Formulars, nie der Bildschirm oder andere Programme; es kann Namen anderer Spieler zeigen.
- Die Aufzeichnung einer Partie, die dein Client selbst ausgeführt hat; nur für diesen einen Bericht und erst nach einer weiteren Nachfrage.

Anmelde- und Sitzschlüssel enthält ein Bericht nie; der Client prüft das vor dem Senden.

**10.3 Pseudonym und Empfänger.** Der Gateway leitet den Bericht mit einem Pseudonym statt deines Kontos an Baylee Central weiter, wo die Administratoren ihn bearbeiten. Das Pseudonym ist ein mit einem geheimen Schlüssel gebildeter Hashwert deiner Kontokennung. Name, Benutzername, E-Mail-Adresse, IP-Adresse und Anmeldeschlüssel gehen nicht mit, wohl aber Name, Adresse und Version des Gateways.

**10.4 Bericht ohne Anmeldung.** Bist du an keinem Gateway angemeldet, sendet der Client den Bericht an diesen Gateway, der ihn ohne Konto an Baylee Central weiterleitet; der Client zeigt vorher, wohin er geht und was er enthält. Er nutzt eine zufällige Gerätekennung, die nur auf deinem Gerät liegt; weitergegeben wird nur ein mit einem geheimen Schlüssel gebildeter Hashwert davon. Deine IP-Adresse zählt der Gateway eine Stunde lang im Arbeitsspeicher gegen Missbrauch, ohne sie zu speichern.

**10.5 Grundlage, Abwahl und Widerruf.** Absturzberichte beruhen auf deiner Einwilligung, um die der Client einmal bittet; du widerrufst sie im Formular oder unter Einstellungen → „Absturzberichte“, ab dem nächsten Absturz. Die übrigen Angaben nach Abschn. 10.2 kannst du vor dem Senden abwählen; sie beruhen nicht auf einer Einwilligung. Gesendete Berichte lösche ich auf Anfrage.

**10.6 Berichte bleiben bei mir; Ideen.** Berichte bleiben bei mir und den Personen nach 16.6 und werden nicht veröffentlicht. Die Arbeit an einem Fehler kann ich öffentlich verfolgen, etwa in einem Ticket bei GitHub, nur mit einer neutralen technischen Beschreibung, die ein Administrator selbst verfasst, nie mit deinem Berichtstext, Pseudonym, Spielernamen, Aufzeichnungen, Fensterbildern oder anderen Angaben über Personen. Ideen aus Berichten darf ich unentgeltlich umsetzen; einen Anspruch auf Umsetzung oder Vergütung gibt es nicht.

**10.7 Aufbewahrung.** Ein Bericht bei Baylee Central wird 90 Tage nach Erledigung gelöscht, spätestens nach drei Jahren; ein gelöschter liegt noch 30 Tage im Papierkorb. Wer ihn wann wie bearbeitet hat, bleibt vermerkt, nie sein Inhalt. Eine gemeldete Chat-Nachricht löscht der Feedback-Dienst 90 Tage nach Erledigung, spätestens ein Jahr nach Eingang, auf Anfrage oder durch einen Administrator auch früher; sie liegt dann noch 30 Tage im Papierkorb. Mit deinen Daten auf dem Gateway werden Berichte nicht automatisch gelöscht.

**10.8 Chat-Nachrichten melden.** Mit „Nachricht melden“ schickt dein Client genau diese eine Nachricht mit dem Schlüssel, der nur sie öffnet, und deiner Anmerkung an den Gateway. Dieser prüft die Signatur des Absenders und dass der Schlüssel genau diesen Text öffnet, und leitet sie als Bericht an den Feedback-Dienst weiter: Text, Anmerkung, Art des Gesprächs, Sendezeitpunkt, Ergebnis der Prüfung, bei Tisch- und Teamnachrichten die Kennung der Partie und ein Pseudonym nach Abschn. 10.3 für dich. Andere Nachrichten und dein Verlauf gehen nicht mit. Mit der Meldung legst du mir diese Nachricht offen. Gelang die Prüfung, nennt der Bericht den Absender mit seinem Kürzel; sonst nennt er ihn nicht, und dich nie. Im Übrigen gelten 10.6 und 10.7.

**10.9 Kontaktformular.** Über das Kontaktformular unter https://baylee.app/de/contact kannst du mir schreiben; der Feedback-Dienst nimmt die Nachricht entgegen und löscht sie 90 Tage nach Erledigung, spätestens ein Jahr nach Eingang (weiteres in der Datenschutzerklärung von Baylee Central).

**10.10 Anonyme Zählung von Offline-Partien.** Solange der Client selbst eine Partie gegen den Computer ausführt, sendet er dem Feedback-Dienst, sofern er einen kennt, einmal pro Minute eine Zufallszahl. Sie wird je Partie neu erzeugt, nur im Arbeitsspeicher gehalten und sagt nichts über dich. Der Feedback-Dienst hält sie bis 150 Sekunden nach dem letzten Signal und zählt deine IP-Adresse eine Stunde lang gegen Missbrauch. Voreingestellt an; aus unter Einstellungen → Datenschutz & Daten mit „Anonyme Nutzungszahl senden“.

## 11. Verfügbarkeit, Wartung, Änderung und Einstellung des Dienstes

**11.1 Wartung.** Ich darf den Gateway jederzeit für Wartung, Aktualisierungen und Neustarts unterbrechen. Längere geplante Unterbrechungen kündige ich möglichst an.

**11.2 Änderungen des Dienstes.** Ich darf Funktionen ändern, einschränken oder entfernen, wenn es einen sachlichen Grund gibt, etwa Weiterentwicklung, Sicherheit, Fehlerbehebung oder Vorgaben von Gesetzen, Wizards of the Coast oder Scryfall; ich berücksichtige deine Interessen.

**11.3 Einstellung.** Ich darf den Gateway ganz einstellen. Das kündige ich in der Regel mindestens zwei Wochen vorher im Client oder auf dem Gateway an. Ohne Vorankündigung nur aus wichtigem Grund, etwa wegen einer Sicherheitslage, einer behördlichen oder gerichtlichen Anordnung oder einer Aufforderung von Wizards of the Coast oder eines anderen Rechteinhabers.

**11.4 Gesperrte Karten.** Ich darf einzelne Karten auf dem Gateway dauerhaft oder befristet sperren, etwa bei fehlerhafter Umsetzung; der Client zeigt sie mit Grund an. Ein Deck mit einer gesperrten Karte kann an keinem Tisch Platz nehmen; laufende Partien und Offline-Spiel sind nicht betroffen.

**11.5 Beenden laufender Partien.** Ich darf eine laufende Partie aus sachlichem Grund beenden, etwa einen Fehler, einen Verstoß gegen Abschn. 7 oder dringende Wartung. Alle am Tisch sehen den Grund; niemand gewinnt oder verliert, und die Aufzeichnung endet dort.

## 12. Sperrung, Löschung und Kündigung

**12.1 Durch dich.** Du kannst den Vertrag jederzeit beenden, indem du deine Daten auf dem Gateway löschst: in den Einstellungen (Abschn. 4.7) oder, wenn dir eine neue Fassung dieser Bedingungen gezeigt wird, direkt dort (Abschn. 13.4).

**12.2 Ordentliche Kündigung durch mich.** Ich kann ein einzelnes Konto mit einer Frist von zwei Wochen kündigen, wenn ein sachlicher Grund besteht.

**12.3 Maßnahmen bei Verstößen.** Verstößt du gegen diese Bedingungen oder Gesetze, darf ich angemessen und gestuft reagieren: Hinweis oder Verwarnung, Entfernen von Inhalten, Beenden einer laufenden Partie (Abschn. 11.5), vorübergehende oder dauerhafte Sperre, Löschung des Kontos auf dem Gateway und Kündigung aus wichtigem Grund; ich berücksichtige Schwere, Häufigkeit, Verschulden und deine berechtigten Interessen.

**12.4 Verfahren.** Vor einer Sperre oder Löschung warne ich dich und lasse dich Stellung nehmen, soweit möglich und zumutbar. Eine Sperre nennt Grund und, wenn befristet, Ende; der Client zeigt beides bei der Anmeldung. Schreib mir an mail@baylee.app, um einer Maßnahme zu widersprechen; ich prüfe das und antworte dir.

**12.5 Sofortmaßnahmen.** Ohne vorherige Warnung darf ich handeln bei Angriffen auf den Gateway, bei offensichtlich rechtswidrigen Inhalten, bei schwerer Belästigung oder wenn Schaden für andere droht.

**12.6 Folgen.** Mit der Löschung eines Kontos gilt Abschn. 4.7 entsprechend; gelöschte Daten kann ich nicht wiederherstellen. Während einer Sperre kannst du dich am Gateway nicht anmelden, keinen Tisch betreten und dort nicht chatten. Eine Sperre auf diesem Gateway betrifft dein Baylee-Konto bei Baylee Central und andere Gateways nicht.

## 13. Änderungen dieser Bedingungen

**13.1 Gründe.** Ich darf diese Bedingungen ändern, wenn ein sachlicher Grund besteht, insbesondere bei geänderten Gesetzen oder Rechtsprechung, neuen oder geänderten Funktionen, Sicherheitsanforderungen, dem Schließen von Lücken und Missbrauchsmöglichkeiten oder Klarstellungen.

**13.2 Grenzen.** Die Hauptpflichten des Vertrags ändere ich nicht einseitig zu deinem Nachteil. Die Nutzung bleibt kostenlos, das Gleichgewicht der Rechte verschiebe ich nicht zu deinen Lasten.

**13.3 Verfahren.** Jede neue Fassung trägt ein Datum und beginnt mit der Übersicht „Was ist neu in dieser Fassung“. Bei deiner nächsten Anmeldung bittet dich der Client, sie anzunehmen. Eine Änderung wird erst mit deiner Annahme wirksam; Schweigen gilt nie als Zustimmung. Bis dahin kannst du auf dem Gateway nicht spielen. Reine Korrekturen, die den Inhalt nicht ändern (etwa Tippfehler), kann ich ohne neue Annahme vornehmen.

**13.4 Ablehnen.** Du kannst eine neue Fassung ablehnen, ohne Kosten oder Nachteile über den Verlust des Zugangs hinaus. Dann kannst du deine Daten auf dem Gateway direkt dort mit „Meine Daten auf diesem Gateway löschen“ löschen (gelöscht wird, was Abschn. 4.7 nennt; dein Baylee-Konto bleibt); mit „Später (dieses Gateway verlassen)“ verlässt du nur den Gateway. Solange du weder löschst noch die neue Fassung annimmst, gilt für dein Konto die bisherige Fassung; ich darf den Vertrag dann nach Abschn. 12.2 kündigen.

## 14. Rechte Dritter, Lizenzen und Hinweise

**14.1 Fan-Inhalt.** Baylee ist ein inoffizieller Fan-Inhalt. Der Hinweis nach der Fan Content Policy von Wizards of the Coast lautet im Original:

„baylee is unofficial Fan Content permitted under the Fan Content Policy. Not approved/endorsed by Wizards. Portions of the materials used are property of Wizards of the Coast. ©Wizards of the Coast LLC.“

Auf Deutsch: Baylee ist ein inoffizieller Fan-Inhalt, der nach der Fan Content Policy erlaubt ist. Er ist von Wizards nicht genehmigt oder unterstützt. Teile der verwendeten Materialien sind Eigentum von Wizards of the Coast. ©Wizards of the Coast LLC. Baylee steht in keiner Verbindung zu Wizards of the Coast.

**14.2 Rechte von Wizards.** Kartennamen, Regeltexte, Kartenbilder und Symbole gehören Wizards of the Coast. Du erwirbst daran keine Rechte und nutzt sie nur im Rahmen des Spiels auf dem Gateway. Schränkt Wizards of the Coast die Nutzung seines geistigen Eigentums in Fan-Inhalten ein, muss ich den Dienst anpassen oder einstellen (Abschn. 11).

**14.3 Scryfall.** Kartendaten und -bilder stellt Scryfall bereit (https://scryfall.com). Abgreifen und Weiterverbreiten über den Gateway ist verboten (Abschn. 7.5).

**14.4 Quellcode.** Die Software von Baylee ist freie Software unter der GNU Affero General Public License, Version 3 (AGPL-3.0-only). Wo der Quellcode der laufenden Version liegt, nennen der Client und der Gateway unter https://gateway.baylee.app/source; derzeit https://github.com/AceVik/baylee.

**14.5 Weitere Lizenzen.** Der Client enthält Werke Dritter unter eigenen Lizenzen: Schriften unter der SIL Open Font License 1.1, Musik unter CC0 und gemeinfreie Musikstücke, Decklisten von MTGJSON unter der MIT-Lizenz. Einzelheiten stehen in den NOTICE-Dateien, die mit dem Client ausgeliefert werden.

**14.6 Hinweise von Rechteinhabern.** Wer meint, dass etwas auf dem Gateway, im Feedback-Dienst oder in einem anderen Dienst, den ich betreibe, seine Rechte verletzt, kann mir an mail@baylee.app oder über das Kontaktformular unter https://baylee.app/de/contact schreiben: was betroffen ist und wo, welches Recht verletzt sein soll und wie ich ihn erreiche. Ich prüfe jeden Hinweis zügig; ist er nachvollziehbar, nehme ich das Beanstandete unverzüglich offline oder sperre den Zugang, wenn nötig vor abschließender Klärung, und passe den Dienst nach Abschn. 11 an. Für Forks und fremde Gateways wende dich an deren Betreiber.

## 15. Haftung

**15.1 Unbeschränkte Haftung.** Ich hafte unbeschränkt bei Vorsatz und grober Fahrlässigkeit, bei Verletzung des Lebens, des Körpers oder der Gesundheit, nach dem Produkthaftungsgesetz, im Umfang einer übernommenen Garantie und wenn ich einen Mangel arglistig verschwiegen habe.

**15.2 Leichte Fahrlässigkeit.** Bei leichter Fahrlässigkeit hafte ich nur, wenn ich eine wesentliche Vertragspflicht verletze, also eine Pflicht, deren Erfüllung die ordnungsgemäße Durchführung des Vertrags überhaupt erst ermöglicht und auf deren Einhaltung du regelmäßig vertrauen darfst. Die Haftung ist dann auf den bei Vertragsschluss vorhersehbaren, vertragstypischen Schaden begrenzt. Im Übrigen ist die Haftung für leichte Fahrlässigkeit ausgeschlossen.

**15.3 Unentgeltlichkeit.** Baylee ist kostenlos. Soweit das Gesetz für unentgeltliche Leistungen eine mildere Haftung vorsieht (vergleiche §§ 521 und 599 BGB, die die Haftung auf Vorsatz und grobe Fahrlässigkeit beschränken), bleibt diese unberührt.

**15.4 Daten und Dienste Dritter.** Abschnitt 3.2 beschreibt die Risiken der Beta. Für Leistungen Dritter, die du selbst nutzt, etwa Anbieter deiner KI-Sitze, Scryfall oder GitHub, und für deren Kosten bin ich nicht verantwortlich. Dasselbe gilt für Dienste und Programme, die ich nicht selbst betreibe oder veröffentliche (Abschnitt 2.2), etwa fremde Gateways, Forks und Kopien von Baylee; sie sind nicht Teil meines Dienstes, und ich mache mir ihre Inhalte nicht zu eigen. Abschnitt 15.1 bleibt unberührt.

**15.5 Deine Haftung.** Für deine Inhalte und dein Verhalten haftest du nach den gesetzlichen Vorschriften.

## 16. Datenschutzinformation nach Art. 13 DSGVO

**16.1 Verantwortlicher.** Verantwortlich für Gateway und Feedback-Dienst ist AceVik, erreichbar unter mail@baylee.app; Name und Anschrift stehen im Impressum (Abschn. 2.1). Einen Datenschutzbeauftragten habe ich nicht benannt (keine Pflicht). Für Baylee Central gilt dessen Datenschutzerklärung (https://baylee.app/datenschutz).

**16.2 Keine Einwilligung durch Annahme.** Mit der Annahme dieser Bedingungen willigst du nicht in eine Datenverarbeitung ein; dieser Abschnitt informiert nur. Eine Einwilligung gibt es nur bei Absturzberichten (Abschn. 10.5).

**16.3 Was ich verarbeite, wozu und auf welcher Grundlage.**

- **Konto:** zufällige Kennung, Kennung deines Baylee-Kontos mit Verknüpfungszeitpunkt, Anzeigename mit Kürzel (bei jeder Anmeldung übernommen), Sprache, Anlagezeitpunkt, Chat-Einstellungen (wer dir flüstern darf, ob Freunde deinen Tisch sehen), Freischaltungen gehosteter Modelle mit Zeitpunkt und Administrator; bei Altkonten Benutzername und gegebenenfalls E-Mail-Adresse aus einer früheren Version, kein Passwort oder Passwort-Hashwert. Zweck: Anmeldung, Spielbetrieb. Grundlage: Art. 6 Abs. 1 lit. b DSGVO. Dauer: bis du deine Daten auf dem Gateway löschst.
- **Annahme dieser Bedingungen:** Baylee Central speichert Fassung und Zeitpunkt; der Gateway erfährt bei jeder Anmeldung nur, ob es die geltende ist. Zweck: Nachweis der Annahme. Grundlage: Art. 6 Abs. 1 lit. f DSGVO. Dauer: solange dein Baylee-Konto besteht.
- **Anmeldungen:** Hashwert des Anmeldeschlüssels, Konto, Ablauf (12 Stunden, bei Benutzung verlängert); im Arbeitsspeicher deren Kennung und ein Hashwert bei Anmeldung über Baylee Central (ohne Erneuerung höchstens eine Stunde), Kennungen beendeter Sitzungen ohne Konto (gut anderthalb Stunden), für Ranglistenpartien eine auf die Partie beschränkte Anmeldung, Verbindungs-Tickets (standardmäßig höchstens 45 Sekunden) und Stuhl-Tickets (standardmäßig höchstens 120 Sekunden) nur als Hashwert. IP-Adresse und Zeitpunkt der letzten Anmeldung speichere ich nicht. Grundlage: Art. 6 Abs. 1 lit. b DSGVO.
- **Decks, Bannlisten, Einstellungen:** Decks (Name, Format, Beschreibung, Kartenliste, Notizen, Versionsgeschichte), eigene Bannlisten (Name, Format, Karten, Anmerkungen), Einstellungen (etwa Tastenbelegung, Automatik, Anzeige, Ton). Grundlage: Art. 6 Abs. 1 lit. b DSGVO. Dauer: bis du sie oder deine Daten auf dem Gateway löschst.
- **Kartenhüllen und Spielmatten:** hochgeladenes Bild, neu kodiert ohne Metadaten, und hochladendes Konto, solange ein Konto es beansprucht. Bei einer Kartenhülle oder Spielmatte aus deinem Inventar bei Baylee Central erlaubt diese dem Gateway, sie in dieser Partie den anderen am Tisch zu zeigen; Freigabe und Bildangaben bleiben bis zum Ende der Partie im Arbeitsspeicher. Grundlage: Art. 6 Abs. 1 lit. b DSGVO.
- **Tische und laufende Partien:** nur im Arbeitsspeicher: wer wo sitzt, Deckname und Deckkopie, Tischname, Hashwert des Tischpassworts, Bannliste des Tisches ohne Besitzer, Zuschauer erlaubt oder nicht, wer zusieht (gezeigt wird nur die Zahl; Administratoren, die einer Partie nach Abschn. 6.3 folgen, zählen dabei nicht mit); ein wartender Tisch höchstens 2 Stunden, ein beendetes Spiel 1 Stunde nach dem Ende. Der Spielprozess erhält Namen, Decks und Spielzüge und endet mit der Partie. Grundlage: Art. 6 Abs. 1 lit. b DSGVO.
- **Ranglistenpartien und Aufgaben:** was Abschn. 9.8 nennt, dazu welche Partie zu welcher Zuteilung oder welchem Versuch gehört. Zweck: Partie austragen, Ergebnis melden. Grundlage: Art. 6 Abs. 1 lit. b DSGVO. Dauer: die Partie wie ihre Aufzeichnung (Abschn. 9.5); die Zuordnung löscht der Gateway, sobald Baylee Central das Ergebnis angenommen hat.
- **Chat am Gateway:** was Abschn. 9a nennt; im Arbeitsspeicher bis zum Neustart: Verbundene und ihre Tische, Einladungen an Tische (10 Minuten), die letzten 50 Nachrichten des Lobby-Chats mit Anzeigenamen und Kürzel. Zweck: Chat. Grundlage: Art. 6 Abs. 1 lit. b DSGVO. Dauer: Geräte, bis du sie oder deine Daten auf dem Gateway löschst; Blockierungen und Nachrichten nach Abschn. 9a.3 und 9a.4.
- **Aufzeichnungen und Wiederholungen:** Abschn. 9, mit Zuordnung von Konto zu Sitz, Archivierungen und Freigaben (Abschn. 9.7). Zweck: Fehlersuche, Regelprüfung, Balancing, Entwicklung und Training der KIs von Baylee, Wiederholungen. Grundlage: Art. 6 Abs. 1 lit. f DSGVO (mein berechtigtes Interesse: ein fehlerarmes, ausgewogenes Spiel mit guten Computergegnern; bei der Freigabe das Interesse deiner Mitspieler, ihre Partien nachzuvollziehen, du widersprichst durch Abwählen); für Wiederholungen, Archivierungen, Ranglistenpartien und Aufgaben lit. b. Dauer: ohne zeitliche Grenze; Zuordnung und Archivierungen enden mit der Löschung deiner Daten auf dem Gateway.
- **Mana-Aufzeichnungen:** was Abschn. 9.1 nennt, mit Spielerschlüssel und Zahl deiner bisher aufgezeichneten Partien (Abschn. 9.4). Zweck: Entwicklung und Training der KIs von Baylee, etwa der Mana-KI (Abschn. 9.3). Grundlage: Art. 6 Abs. 1 lit. b DSGVO (Teil des Vertrags, Abschn. 9.1). Dauer: wie ihre Partie (Abschn. 9.5); der Spielerschlüssel bis zur Löschung deiner Daten, in exportierten Auszügen ohne zeitliche Grenze (Abschn. 9.4).
- **Gehostete KI-Sitze:** was Abschn. 8.11 nennt, an den Anbieter des Modells. Grundlage: für den Gastgeber Art. 6 Abs. 1 lit. b DSGVO, für die anderen am Tisch lit. f (mein berechtigtes Interesse: Computergegner mit Sprachmodellen ohne eigenen Schlüssel).
- **Berichte:** wie in Abschn. 10, auch gemeldete Chat-Nachrichten. Grundlage: für Absturzberichte deine Einwilligung (Art. 6 Abs. 1 lit. a DSGVO), im Übrigen Art. 6 Abs. 1 lit. b und f DSGVO (Bearbeitung des Berichts, Fehlerbehebung, Moderation); für die Spieldaten deiner Mitspieler in einer beigefügten Aufzeichnung und den Absender einer gemeldeten Nachricht Art. 6 Abs. 1 lit. f DSGVO. Dauer: Abschn. 10.7.
- **Moderation:** am Konto Grund, Beginn, Ende und Administrator einer Sperre bis zur nächsten Sperre, Aufhebung oder Löschung deiner Daten auf dem Gateway. Jede Maßnahme, auch eine Freischaltung (8.10), wird mit Zeit, Administrator, Art, Kennung von Konto, Partie oder Karte und Ende einer Sperre, nie mit Begründung, protokolliert: im Server-Protokoll höchstens 14 Tage, im Prüfprotokoll des Feedback-Dienstes höchstens drei Jahre. Grundlage: Art. 6 Abs. 1 lit. b und f DSGVO (sicherer, fairer Betrieb; Nachweis meiner Maßnahmen).
- **Kontaktformular:** Abschn. 10.9. Zweck: deine Anfrage beantworten. Grundlage: Art. 6 Abs. 1 lit. f DSGVO, bei Fragen zu deinem Konto lit. b. Dauer: 90 Tage nach Erledigung, höchstens ein Jahr.
- **Anonyme Zählung:** Abschn. 10.10. Zweck: wissen, wie viel offline gespielt wird. Grundlage: Art. 6 Abs. 1 lit. f DSGVO. Dauer: 150 Sekunden, die IP-Adresse eine Stunde, beides nur im Arbeitsspeicher.
- **Schutz vor Missbrauch:** Zähler für falsche Tischpasswörter, Berichte, Stuhl-Tickets, Chat-Funktionen, Wiederholungen, Kartenbilder, Anmeldung an der Verwaltung, Kontaktformular und anonyme Zählung, je nach Zweck nach IP-Adresse oder Konto, nur im Arbeitsspeicher und nur für das Zeitfenster (je nach Zweck eine Minute bis ein Tag). Grundlage: Art. 6 Abs. 1 lit. f DSGVO (mein berechtigtes Interesse: Sicherheit der Konten, Verfügbarkeit).
- **Server-Protokolle:** Betriebsmeldungen wie Kennungen von Partien, Sitznummern, Anzahlen und Fehlermeldungen; keine Zeile nennt Benutzernamen, Anzeigenamen, E-Mail-Adresse, IP-Adresse, Schlüssel, Chat-Inhalte oder Gespräche, die Kennung eines Kontos nur Zeilen zu Maßnahmen der Administratoren. Der vorgeschaltete Webserver führt kein Zugriffsprotokoll. Grundlage: Art. 6 Abs. 1 lit. f DSGVO (Betrieb, Fehlersuche, Abwehr von Angriffen). Dauer: höchstens 14 Tage (Systemjournal und Protokolldateien des Betriebssystems).
- **Sicherungskopien:** Datenbanken von Gateway und Feedback-Dienst und hochgeladene Bilder sichere ich regelmäßig zur Wiederherstellung nach einem Ausfall, auf dem Server verschlüsselt (den Schlüssel habe nur ich) und abgelegt bei Google Drive (Abschn. 16.6, 16.8). Noch nicht zugestellte Chat-Nachrichten und Nachrichten aus dem Kontaktformular bleiben höchstens 14 Tage in den Sicherungen, alles andere höchstens 12 Monate; Protokolle und Anmeldesitzungen sichere ich nicht. Sicherungen dienen nur der Wiederherstellung. Gelöschte Daten können bis dahin noch enthalten sein; spiele ich eine zurück, lösche ich die seither gelöschten Konten erneut. Grundlage: Art. 6 Abs. 1 lit. f DSGVO (mein berechtigtes Interesse: Verfügbarkeit und Wiederherstellbarkeit, Art. 32 Abs. 1 lit. c DSGVO).
- **Statistik:** Der Gateway zählt, wie viele Spieler online sind und wie viele Tische warten oder laufen (angemeldeten Nutzern angezeigt), und meldet Baylee Central für dessen Verzeichnis der Gateways diese Anzahlen, ohne Kennungen und Namen.

**16.4 Auf deinem Gerät.** Der Client speichert auf deinem Gerät: Einstellungen und Sprache, Anmeldename, Gateway-Liste, Berichtsauswahl, angenommene Fassung je Gateway, Decks, Zwischenspeicher für Kartentexte und -bilder, gegebenenfalls eine Absturzdatei, Aufzeichnungen eigener Offline-Partien, eine zufällige Gerätekennung für Berichte, Einstellungen und Ausgabenbuch deiner KI-Sitze, Chat-Schlüssel und -Verlauf, welche Decks du KI-Gegnern zuletzt gegeben hast (je Konto, bis du das Merken abschaltest) und wie oft du mit welchem deiner Decks und welcher Karte welche Karten gesucht hast (bis du es löschst). Beides verlässt dein Gerät nicht. In der Web-Version liegen sie im Speicher deines Browsers. Wenn du dich im Browser anmeldest, setzt der Gateway das Sitzungscookie __Host-baylee-play für das Neuladen der Seite. Er speichert dazu dein Konto, die Sitzungskennung von Central und Prüfwerte des Cookies bis zur Abmeldung oder zum Sitzungsende, spätestens zwölf Stunden nach der Passwortanmeldung. Eine neue Browser-Anmeldung am selben Gateway ersetzt die bisherige. Das Speichern ist unbedingt erforderlich (§ 25 Abs. 2 Nr. 2 TDDDG); die Daten verlassen dein Gerät nur wie hier beschrieben, und du kannst sie jederzeit löschen.

**16.5 Anonymisiert und pseudonymisiert.** Anonymisierte Daten lassen sich keiner Person mehr zuordnen, pseudonymisierte nur mit einer getrennt aufbewahrten Zusatzinformation. Decks, Bannlisten, Einstellungen und Konto verwende ich nur für dich. Aufzeichnungen, Mana-Aufzeichnungen und Berichte sind pseudonymisiert (Abschn. 9.4, 10.3), nach Löschung deiner Daten auf dem Gateway ohne Bezug zu deinem Konto. Ein ungewöhnliches Deck kann in Einzelfällen Rückschlüsse zulassen; ich versuche nicht, Aufzeichnungen Personen zuzuordnen.

**16.6 Keine Weitergabe, mit klaren Ausnahmen.** Ich verkaufe keine Daten, nutze sie nicht für Werbung, betreibe kein Tracking und keine Profilbildung zu Werbe- oder Marketingzwecken und treffe keine automatisierten Entscheidungen im Sinne von Art. 22 DSGVO (Haus-KI und KI-Sitze treffen nur Spielzüge). Weitergabe nur so:

- **Hosting:** Gateway, Spielprozesse, Feedback-Dienst, Datenbanken, die Seat-Bridges gehosteter KI-Sitze und die Sicherungen laufen auf einem gemieteten Server der netcup GmbH in Karlsruhe, Deutschland, die nach meinen Weisungen handelt; es besteht ein Vertrag zur Auftragsverarbeitung (Art. 28 DSGVO).
- **Ablage der Sicherungen:** Die verschlüsselten Sicherungen liegen in meinem Speicherplatz bei Google Drive (Google Ireland Limited, Gordon House, Barrow Street, Dublin 4, Irland); Google erhält den Schlüssel nicht und kann den Inhalt nicht lesen.
- **Baylee Central:** bestätigt deine Anmeldung und die angenommene Fassung dieser Bedingungen und erhält vom Gateway Berichte (Abschn. 10), Ergebnisse von Ranglistenpartien und Aufgaben (Abschn. 9.8), die Bestätigung von Kartenhüllen und Spielmatten aus deinem Inventar und Anzahlen für das Verzeichnis der Gateways.
- **Mitspieler und andere Nutzer:** sehen, was die Abschn. 6.3 und 9a beschreiben.
- **Anbieter gehosteter KI-Sitze:** erhalten die Spielzustände nach Abschn. 8.11; welcher Anbieter es ist, zeigt der Raum am Sitz.
- **Administratoren:** Berichte, Kontaktnachrichten und die Verwaltung des Gateways sehen nur sie: Konten mit Anzeigename samt Kürzel, bei Altkonten Benutzername, Sprache, Anlagezeitpunkt, ob eine E-Mail-Adresse hinterlegt ist (nie die Adresse), Sperren und Freischaltungen, wann zuletzt aktiv, Name, Format und Größe der Decks (nicht ihre Karten, außer in einer Partie, der ein Administrator zusieht), die letzten Partien samt Mitspielern und wer seit wann wo online ist. Sie sehen, welche Partien laufen, können ihnen nach Abschn. 6.3 folgen und sie mit einer Begründung beenden, die den Spielern angezeigt wird. Zum Freischalten suchen sie Konten nach dem Namensanfang. Chat-Inhalte sehen sie nicht, außer gemeldeten und dem Lobby-Chat.
- **Gesetzliche Pflichten:** Behörden oder Gerichten, wenn ich dazu verpflichtet bin; verschlüsselte Chat-Nachrichten kann ich nicht offenlegen, außer gemeldeten (Abschn. 10.8).

Von dir veranlasst, nicht von mir weitergegeben sind: Daten, die dein Client unmittelbar mit Baylee Central austauscht (es gilt dessen Datenschutzerklärung); Daten, die deine eigene Seat-Bridge an den Anbieter deines KI-Sitzes und gegebenenfalls an Scryfall schickt (Abschn. 8.6); und Verbindungen deines Clients oder Browsers direkt zu Scryfall (Scryfall, LLC, USA) für Kartenbilder, Kartentexte und Druckversionen und beim Desktop-Client beim Start und alle sechs Stunden zu GitHub für die Update-Suche (abschaltbar in den Einstellungen). Diese sehen deine IP-Adresse und die Anfrage, aber weder Konto noch Anmeldeschlüssel.

**16.7 Wenn andere einen KI-Sitz einsetzen.** Sitzt an deinem Tisch ein KI-Sitz eines anderen Spielers oder ein gehosteter KI-Sitz (erkennbar am Namen „LLM-…“), sieht dessen Anbieter auch deine offen gespielten Karten und Spielzüge, aber weder deinen Namen noch Chat-Nachrichten (Abschn. 8.6, 8.11).

**16.8 Drittländer.** Ich selbst lege Daten nur so ab, dass sie in ein Land außerhalb der EU und des EWR gelangen können: Google kann die verschlüsselten Sicherungen (Abschn. 16.3) auch in Rechenzentren außerhalb der EU speichern, etwa in den USA. Grundlage ist der Angemessenheitsbeschluss der EU-Kommission vom 10.07.2023 zum EU-US-Datenschutzrahmen (Data Privacy Framework), unter dem Google LLC zertifiziert ist; soweit er nicht greift, die Standardvertragsklauseln der EU-Kommission, auf die Google seine Übermittlungen stützt (Art. 46 Abs. 2 lit. c DSGVO). Anbieter gehosteter KI-Sitze erhalten nur Spielzustände ohne Personenbezug (Abschn. 8.11); bei von dir veranlassten Verbindungen gehen die Daten direkt von deinem Gerät an den Anbieter.

**16.9 Deine Rechte.** Du hast das Recht auf Auskunft (Art. 15 DSGVO), Berichtigung (Art. 16), Löschung (Art. 17), Einschränkung der Verarbeitung (Art. 18) und Datenübertragbarkeit (Art. 20). Eine Einwilligung kannst du jederzeit mit Wirkung für die Zukunft widerrufen (Art. 7 Abs. 3 DSGVO). Schreib dazu an mail@baylee.app mit Anzeigenamen samt Kürzel; ich kann einen Nachweis verlangen, dass das Konto dir gehört. Du kannst dich außerdem bei einer Aufsichtsbehörde beschweren (Art. 77 DSGVO), insbesondere in dem Mitgliedstaat deines Aufenthaltsorts. Für mich zuständig ist die Landesbeauftragte für Datenschutz und Informationsfreiheit Nordrhein-Westfalen (LDI NRW), https://www.ldi.nrw.de.

**16.10 Nach der Löschung deiner Daten auf dem Gateway.** Erhalten bleiben die Aufzeichnungen ohne Zuordnung zu deinem Konto, deine Freigaben nach Abschn. 9.7 (Mitspieler sehen deinen Sitz als ehemaligen Spieler), zugestellte Nachrichten auf den Geräten der Empfänger, gesendete Berichte bei Baylee Central und gemeldete Nachrichten im Feedback-Dienst (auf Anfrage lösche ich sie), Einträge im Prüfprotokoll und Sicherungskopien bis zu ihrem Ablauf. Dein Baylee-Konto bei Baylee Central bleibt, bis du es dort löschst.

**16.11 Pflicht zur Bereitstellung.** Du bist nicht verpflichtet, mir Daten zu geben. Ohne Baylee-Konto kannst du auf dem Gateway nicht spielen; offline gegen den Computer geht es ohne Konto.

**16.12 Dein Widerspruchsrecht.** Soweit ich Daten auf Grundlage von Art. 6 Abs. 1 lit. f DSGVO verarbeite (Abschn. 16.3), kannst du dem aus Gründen, die sich aus deiner besonderen Situation ergeben, jederzeit widersprechen (Art. 21 DSGVO), auch der Nutzung deiner Aufzeichnungen. Ich verarbeite sie dann nicht weiter, außer ich weise zwingende schutzwürdige Gründe nach, die deine Interessen überwiegen, oder die Verarbeitung dient der Geltendmachung, Ausübung oder Verteidigung von Rechtsansprüchen. Eine formlose Nachricht an mail@baylee.app genügt.

## 17. Schlussbestimmungen

**17.1 Anwendbares Recht.** Es gilt das Recht der Bundesrepublik Deutschland. Bist du Verbraucher mit gewöhnlichem Aufenthalt in einem anderen Staat, bleiben dir die zwingenden Verbraucherschutzvorschriften dieses Staates erhalten.

**17.2 Streitbeilegung.** Ich bin als privater, nicht gewerblicher Betreiber nicht verpflichtet und nicht bereit, an Streitbeilegungsverfahren vor einer Verbraucherschlichtungsstelle teilzunehmen.

**17.3 Unwirksame Bestimmungen.** Ist eine Bestimmung dieser Bedingungen ganz oder teilweise unwirksam, bleibt der Vertrag im Übrigen wirksam. An die Stelle der unwirksamen Bestimmung treten die gesetzlichen Vorschriften.

**17.4 Kontakt.** Fragen zu diesen Bedingungen, Meldungen und Anfragen zu deinen Daten richtest du an mail@baylee.app.
