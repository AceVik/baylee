DraftTitle = Booster-Draft
DraftSets = Vollständige Sets
DraftBaylee = Baylee-Packs
DraftCube = Cube
DraftOpen = Offene Runden
DraftAllSets = Alle Sets
DraftComplete = Vollständig
DraftMissing =
    { $count ->
        [one] { $count } fehlt
       *[other] { $count } fehlen
    }
DraftPackPlay = Play-Booster
DraftPackDraft = Draft-Booster
DraftPackOther = Booster
DraftPackBaylee = Baylee-Pack
DraftCards =
    { $count ->
        [one] { $count } Karte
       *[other] { $count } Karten
    }
DraftPacksEach =
    { $count ->
        [one] Alle öffnen { $count } Booster
       *[other] Alle öffnen je { $count } Booster
    }
DraftPacksOf = { $packs } Booster zu { $count } Karten
DraftHolds = { $size } Karten: { $parts }.
DraftSlotCommon =
    { $count ->
        [one] { $range } häufige
       *[other] { $range } häufige
    }
DraftSlotUncommon =
    { $count ->
        [one] { $range } nicht so häufige
       *[other] { $range } nicht so häufige
    }
DraftSlotRare =
    { $count ->
        [one] { $range } seltene
       *[other] { $range } seltene
    }
DraftSlotRareOrMythic =
    { $count ->
       *[other] { $range } seltene oder sagenhaft seltene
    }
DraftSlotAny = { $range } beliebiger Seltenheit
DraftSlotSpecial = { $range } besondere
DraftSlotLand =
    { $count ->
        [one] { $range } Land
       *[other] { $range } Länder
    }
DraftSlotOther = { $range } weitere
DraftReplaced = Wie gedruckt nicht spielbar, dafür kommt eine andere Karte: { $names }
DraftNotBuilt = { $missing } von { $all } Karten sind noch nicht gebaut und kommen nie vor.
DraftSearch = Set oder Code suchen
DraftYear = Jahr: { $year }
DraftYearAll = Alle
DraftDecade = { $year }er
DraftNoMatch = Kein Set passt zu „{ $query }“.
DraftClearSearch = Suche leeren
DraftNoneComplete = In dieser Version ist noch kein Set vollständig.
DraftSetsFailed = Die Sets konnten nicht geladen werden.
DraftNoPod = Keine offene Runde. Eröffne eine.
# The gateway is older than the draft.
DraftNone = Dieser Server bietet noch keine Drafts an.
DraftChooseSet = Wähle ein Set.
DraftCubeHelp = Füge eine Liste ein oder wähle eines deiner Decks.
DraftCubeCount = { $cards } Karten · benötigt { $need }
DraftCubeSmall =
    { $count ->
        [one] Es fehlt noch { $count } Karte
       *[other] Es fehlen noch { $count } Karten
    }
DraftCreate = Runde eröffnen
DraftJoin = Mitspielen
DraftSeats = Plätze
DraftRefresh = Neu laden
DraftBack = Zurück
DraftError = Draft nicht verfügbar
DraftConfirm = Bestätigen
DraftStart = Draft starten
DraftWaiting = Warten, bis der Gastgeber startet.
DraftHost = Gastgeber
DraftChairOpen = frei
DraftHouseFills = Freie Plätze besetzt das Haus.
DraftPodClosed = Die Runde wurde geschlossen.
# After eight wrong passwords. Said under the password box of a locked pod.
DraftAskInvite = Zu viele falsche Passwörter. Warte fünf Minuten oder lass dich einladen: Eine Einladung öffnet den Tisch sofort.
# A draft that had begun and is no longer there.
DraftGone = Dieser Draft ist beendet. Der Server wurde neu gestartet oder die Zeit lief ab.
DraftLeavePod = Diese Runde verlassen?
DraftLeaveAsk = Draft verlassen? Das Haus pickt für dich zu Ende und deine Spiele gehen verloren.
DraftLeaveDone = Der Draft ist vorbei. Nach dem Verlassen lassen sich die Ergebnisse und dieses Deck nicht mehr öffnen.
DraftStay = Bleiben
DraftLeave = Verlassen
DraftPackOf = Booster { $pack } von { $packs }
DraftPickOf = Pick { $pick } von { $picks }
DraftPackShort = B{ $pack } · { $pick }/{ $picks }
DraftPassLeft = weiter nach links an { $name }
DraftPassRight = weiter nach rechts an { $name }
DraftChoose = Wähle eine Karte
DraftPickCard = { $name } nehmen
DraftPick = Nehmen
DraftSending = Wird gesendet…
DraftPickedForYou = Für dich genommen: { $name }
DraftNextPack = Warten auf den nächsten Booster
DraftStillPicking =
    { $count ->
        [one] { $count } wählt noch
       *[other] { $count } wählen noch
    }
DraftLastPick = Letzter Pick
DraftPool = Pool
DraftMoved = Dieser Booster war schon weitergegeben. Wähle erneut.
DraftCreatures =
    { $count ->
        [one] { $count } Kreatur
       *[other] { $count } Kreaturen
    }
DraftOthers =
    { $count ->
        [one] { $count } andere
       *[other] { $count } andere
    }
DraftLands =
    { $count ->
        [one] { $count } Land
       *[other] { $count } Länder
    }
DraftPoolEmpty = Hier erscheinen deine Picks.
DraftByColour = Farbe
DraftByCurve = Kurve
DraftByOrder = Reihenfolge
DraftColourless = Farblos
DraftManaValue = Manawert { $value }
DraftSideboard = Sideboard · { $count }
DraftBuildTitle = Deck bauen
DraftAuto = Vorschlag
DraftSuggestLands = Länder vorschlagen
DraftReady = Bereit
DraftDeckCount = { $spells } + { $lands } Länder = { $total } / { $least }
DraftAddMore =
    { $count ->
        [one] Noch { $count } Karte
       *[other] Noch { $count } Karten
    }
DraftReadyAsk = Dieses Deck anmelden? Danach lässt es sich nicht mehr ändern.
DraftKeepBuilding = Weiterbauen
DraftAutoAsk = Dein Deck durch den Vorschlag ersetzen?
DraftReplace = Ersetzen
DraftLocked =
    { $count ->
        [one] Deck steht. Warten auf { $count } Spieler.
       *[other] Deck steht. Warten auf { $count } Spieler.
    }
DraftNotHandedIn = Dein Deck wurde nicht abgegeben: { $reason }
DraftTimeRanOut = Die Zeit ist um: Das vorgeschlagene Deck wurde angemeldet.
DraftRoundOf = Runde { $round } von { $rounds }
DraftYourMatch = Dein Spiel: { $name }
DraftPlay = Spielen
DraftMatchRunning = Dein Spiel läuft
DraftRejoin = Zurück ins Spiel
DraftWaitMatches =
    { $count ->
        [one] Warten auf die anderen Spiele ({ $count } läuft)
       *[other] Warten auf die anderen Spiele ({ $count } laufen)
    }
DraftDone = Draft beendet
DraftSaveDeck = Deck in meinen Decks speichern
DraftRank = Rang
DraftPlayer = Spieler
DraftRecord = Bilanz
DraftRoundShort = R{ $round }
DraftWon = S { $name }
DraftLost = N { $name }
# Lost because nobody was at the match for ten minutes.
# Arguments: name
DraftLostAway = N { $name } (abwesend)
DraftDrawn = U { $name }
DraftLegend = S gewonnen · N verloren · U unentschieden · – nicht gespielt
DraftPlaying = spielt gegen { $name }
DraftVersus = gegen { $name }
DraftLineLost = Verbindung verloren. Neuer Versuch…
DraftHousePicks = Wenn die Zeit abläuft, wählt das Haus für dich.
DraftNoConnection = Keine Verbindung
DraftNowPick = Dein Draft läuft · Booster { $pack }, Pick { $pick }
DraftNowBuild = Dein Draft läuft · Deck bauen
DraftNowRound = Dein Draft läuft · Runde { $round }
DraftNowPod = Deine Draft-Runde wartet auf den Start
DraftAway = In deiner Abwesenheit nahm das Haus: { $names }
DraftNewer = Dieser Draft braucht eine neuere Version von Baylee.
