RoomStepsHint = Sag, was sich am Tisch ändern soll. Du siehst jede Änderung vorher und entscheidest. Die KI bekommt deine Worte und die Plätze in Zahlen, Namen nur, wo du sie schreibst.
RoomStepsPrompt = z. B. Setz die beiden Teams abwechselnd
RoomStepsMore = Was soll anders sein?
RoomStepsTitle = Vorschlag
RoomStepsGroupLeaves = Vom Tisch entfernen
RoomStepsGroupSeats = Plätze und Teams
RoomStepsGroupPlayers = KIs und Decks
RoomStepsGroupRules = Regeln und Start
RoomStepsGroupRoom = Raum
RoomStepsGroupHost = Neuer Host
RoomStepsNow = Jetzt
RoomStepsThen = Danach
# Arguments: what, from, to
RoomStepsChange = { $what }: { $from } → { $to }
# Arguments: seat
RoomStepsSeat = Platz { $seat }
# Arguments: seat
RoomStepsAiAt = KI auf Platz { $seat }
RoomStepsSeating = Neue Sitzordnung
RoomStepsSpread = Teams abwechselnd setzen
# Arguments: player
RoomStepsFix = { $player } behält diesen Platz
# Arguments: player
RoomStepsUnfix = { $player } darf wieder den Platz wechseln
# Arguments: player, what
RoomStepsStart = { $player } beginnt mit { $what }
# Arguments: player, what
RoomStepsStartMore = { $player } beginnt zusätzlich mit { $what }
RoomStepsCardUnknown = einer unbekannten Karte
# Arguments: player
RoomStepsStartPlain = { $player } beginnt nach den Regeln, ohne Extras
# Arguments: player, other
RoomStepsStartLike = { $player } beginnt wie { $other }
# Arguments: player, decks
RoomStepsDeck = Deck für { $player }: { $decks }
# Arguments: count, player, decks
RoomStepsDecks =
    { $count ->
        [one] Deck für { $player }: { $decks }
       *[other] { $count } Decks für { $player }, eines wird gezogen: { $decks }
    }
# Arguments: player
RoomStepsDeckOwn = { $player } spielt das Standarddeck
# Arguments: player
RoomStepsRemove = { $player } vom Tisch entfernen
# Arguments: player
RoomStepsRemoveNote = { $player } erfährt, dass du das warst, und kann sich wieder setzen.
# Arguments: player
RoomStepsHost = { $player } wird Host
# Arguments: player
RoomStepsHostNote = Danach kann nur noch { $player } diesen Raum gestalten und ihn zurückgeben.
RoomStepsReady = Du bist bereit
RoomStepsNotReady = Du bist nicht bereit
RoomStepsBegin = Partie starten
RoomStepsModel = KI-Modell
RoomStepsAlready = Ist schon so
RoomStepsForGood = Endgültig
RoomStepsNews = Neu geprüft
RoomStepsNoRemove = Um jemanden zu entfernen, sag es klar und nenn die Person.
RoomStepsNoPlayerDeck = Spieler wählen ihr Deck selbst.
RoomStepsNoPlayerName = Spieler wählen ihren Namen selbst.
RoomStepsNoPlayerReady = Spieler melden sich selbst bereit.
# Arguments: control
RoomStepsNoPassword = Das Passwort setzt nur du selbst, unter „{ $control }“.
RoomStepsNoClock = Die Uhr lässt sich im offenen Raum nicht ändern.
RoomStepsNoSpectators = Zuschauer lassen sich im offenen Raum nicht ändern.
RoomStepsNoCardDetails = Marken und Bilder von Startkarten stellst du von Hand ein.
RoomStepsNoOwnModel = Deine eigene KI verbindest und trennst du von Hand.
RoomStepsNoLeave = Den Raum verlässt du selbst.
RoomStepsNoUnclear = Ein Teil war nicht klar. Sag es bitte anders.
RoomStepsNoStart = Das Spiel startet nur, wenn du es deutlich sagst.
RoomStepsNoOther = Dafür hat der Raum keine Einstellung.
RoomStepsNoSeat = Diesen Platz gibt es nicht.
RoomStepsNoGone = Auf dem Platz sitzt inzwischen jemand anderes.
RoomStepsNoTaken = Auf diesem Platz sitzt ein Spieler.
RoomStepsNoNobody = Auf diesem Platz sitzt niemand.
RoomStepsNoModelMove = Ein KI-Modell bleibt auf seinem Platz.
RoomStepsNoMoves = In diesem Raum lässt sich niemand umsetzen.
RoomStepsNoTeams = Es gibt noch keine zwei Teams.
RoomStepsNoPersonStays = Ein Spieler würde seinen Platz verlieren.
RoomStepsNoGiantSeats = Zweiköpfiger Riese hat vier Plätze.
RoomStepsNoGiantLife = Zweiköpfiger Riese beginnt mit 30 oder 60 Leben, für alle gleich.
RoomStepsNoCard = Eine dieser Karten kennt der Client nicht.
RoomStepsNoManyCards = Zu viele Startkarten für einen Platz.
RoomStepsNoDeck = Kein passendes Deck gefunden.
# Arguments: deck
RoomStepsNoDeckFits = „{ $deck }“ passt nicht zu diesem Raum.
RoomStepsNoOneDeck = Du spielst genau ein Deck.
RoomStepsNoManyDecks = Zu viele Decks für eine KI.
RoomStepsNoOldServer = Dieser Server kann das noch nicht.
RoomStepsNoWhichModel = Sag, welches KI-Modell du meinst.
RoomStepsNoModel = Hier ist kein KI-Modell verfügbar.
RoomStepsNoName = Dieser Name ist nicht erlaubt.
RoomStepsNoTeam = Dieses Team gibt es nicht.
RoomStepsNoPerson = Nur ein Spieler kann Host sein.
RoomStepsNoLocal = Das geht nur in einem Raum auf einem Server.
RoomStepsNoReady = Es sind noch nicht alle bereit.
RoomStepsNoHostReady = Mit einem Deck bist du immer bereit. Die Partie wartet auf deinen Start.
RoomStepsNoFreeSeats = Ein Platz ist noch frei.
RoomStepsNoOneSide = Alle wären im selben Team.
RoomStepsNoWay = Der Raum lässt das nicht zu.
# Arguments: count
RoomStepsAccept =
    { $count ->
        [one] { $count } Änderung annehmen
       *[other] { $count } Änderungen annehmen
    }
RoomStepsRefuse = Ablehnen
RoomStepsRefused = Abgelehnt, nichts wurde geändert. Sag, was anders sein soll.
RoomStepsChanged = Der Raum hat sich geändert. Die markierten Zeilen wurden neu geprüft.
# Arguments: piece
RoomStepsUnsure = „{ $piece }“ habe ich nicht als Namen eines Spielers verstanden, weil es hier mehrdeutig ist. Nenn stattdessen den Platz.
RoomStepsNothing = Der Assistent hat nichts zu ändern gefunden.
RoomStepsDraft = Speichere oder verwirf zuerst deine eigenen Änderungen.
RoomStepsAsking = Der Assistent denkt noch nach.
RoomStepsNoLine = Es ist keine mögliche Änderung ausgewählt.
RoomStepsNoEffect = Zusammen lassen diese Änderungen den Raum, wie er ist.
# Arguments: done, count
RoomStepsRunning = Schritt { $done } von { $count }
RoomStepsStopping = Hält nach dieser Änderung an
RoomStepsStop = Anhalten
# Arguments: count
RoomStepsDone =
    { $count ->
        [one] { $count } Änderung gemacht
       *[other] { $count } Änderungen gemacht
    }
RoomStepsUndone = Rückgängig gemacht. Der Raum ist wie vorher.
RoomStepsUndonePart = Rückgängig gemacht, bis auf:
RoomStepsStayPlayer = Wer den Tisch verlassen hat, kommt nicht von selbst zurück.
RoomStepsStayModel = Ein KI-Modell, das gegangen ist, kommt nicht von selbst zurück.
RoomStepsStayDecks = Dieses Gerät kennt die früheren Decks der KI nicht.
RoomStepsStayOwnDeck = Dein eigenes Deck bleibt, wie es jetzt ist.
RoomStepsStayList = Dieses Gerät kennt die frühere Bannliste nicht.
RoomStepsStayReady = Spieler müssen sich erneut bereit melden.
# Arguments: done, count
RoomStepsStopped = Angehalten. { $done } von { $count } Schritten sind gemacht.
# Arguments: change
RoomStepsStoppedAt = Nicht gemacht: { $change }
# Arguments: change
RoomStepsOpen = Unsicher: { $change }
RoomStepsStopRefused = Der Raum hat es nicht angenommen.
RoomStepsStopLost = Der Server war nicht erreichbar. Die Änderung kann trotzdem angekommen sein.
RoomStepsStopUnseen = Der Raum zeigt diese Änderung noch nicht. Sie kann trotzdem angekommen sein.
RoomStepsStopChanged = Jemand anderes hat den Raum inzwischen geändert.
RoomStepsStopHost = Du hast angehalten.
# Arguments: control
RoomStepsPassword = Passwörter gehen nie an die KI. Deines setzt du unter „{ $control }“.
RoomStepsTurns = Teams mischen
RoomStepsTurnsWords = Setz die Teams abwechselnd
RoomStepsTeams = Zwei Teams
RoomStepsTeamsWords = Bilde zwei Teams, abwechselnd gesetzt
RoomStepsFill = Mit KIs füllen
RoomStepsFillWords = Gib die freien Plätze KIs mit passenden Decks
RoomStepsQuick = Kürzere Partie
RoomStepsQuickWords = Beginnt mit 30 Leben und einem freien Mulligan
