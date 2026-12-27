CardFillRoundLarge = große Bilder, Runde { $round } von { $rounds }
CardFillMissing = { $count ->
        [one] ein Bild, das der Server nicht hat
       *[other] { $count } Bilder, die der Server nicht hat
    }
CardFillDownloaded = { $size } geladen
CardFillHours = { $hours } h { $minutes } min
CardFillMinutes = { $minutes } min
CardFillSeconds = { $seconds } s
CardFillElapsed = bisher { $time }
CardFillLeft = noch etwa { $time }
CardFillCache = Cache: { $used } von { $budget }
CardFillIndicator = Kartenbilder: { $status } · { $detail }
CheckFormat = Format
CheckNoFormat = Kein Format
CheckList = Bannliste
CheckNoList = Die des Formats
CheckFree = Kein Format gewählt, also wird nichts geprüft.
CheckLegal = Legal für { $name }
CheckIllegal =
    { $count ->
        [one] Nicht legal für { $name }: ein Problem
       *[other] Nicht legal für { $name }: { $count } Probleme
    }
CheckUnknown = Ob das für { $name } legal ist, lässt sich nicht sagen
CheckCountAtLeast =
    { $have } { $have ->
        [one] Karte
       *[other] Karten
    }, mindestens { $need }
CheckCountExactly =
    { $have } von { $need } { $need ->
        [one] Karte
       *[other] Karten
    }
CheckCount =
    { $have } { $have ->
        [one] Karte
       *[other] Karten
    }
CheckWaitsForPool = Die Prüfung wartet auf den Kartenpool.
CheckNoStatuses = Bann, Beschränkung und welche Karten das Format kennt, konnten nicht geprüft werden: Dafür braucht es die Kartentabelle des Gateways.
CheckGatewayNoTable = Banns, Beschränkungen und welche Karten das Format kennt, konnten nicht geprüft werden: Dieses Gateway hat noch keine Kartentabelle. Sie zu füllen ist Aufgabe seines Betreibers. In die Rangliste kannst du trotzdem: Das Gateway der Partie prüft das Deck.
CheckNoShape = Deckgröße, Kopien und Anführer dieses Formats werden hier nicht geprüft.
CheckCardsUnknown =
    { $count ->
        [one] Eine Karte konnte nicht geprüft werden: Die Tabelle sagt zu ihr in diesem Format nichts.
       *[other] { $count } Karten konnten nicht geprüft werden: Die Tabelle sagt zu ihnen in diesem Format nichts.
    }
CheckUnscripted =
    { $count ->
        [one] Eine Karte hat kein Skript: Sie ist erlaubt und bewirkt im Spiel nichts.
       *[other] { $count } Karten haben kein Skript: Sie sind erlaubt und bewirken im Spiel nichts.
    }
ProblemUnknownCard = { $card } kennt dieser Build nicht.
ProblemTooFew = { $have } Karten im Deck; es braucht mindestens { $need }.
ProblemWrongSize = { $have } Karten im Deck; es braucht genau { $need }.
ProblemTooManyCopies = { $card }: { $have } Kopien, höchstens { $limit } erlaubt.
ProblemSideboardTooBig = { $have } Karten im Sideboard; höchstens { $limit } erlaubt.
ProblemNoSideboard = { $have } Karten im Sideboard; dieses Format hat keines.
ProblemNoLeader = Das Deck hat keinen Commander.
ProblemLeaders = { $have } Commander; ein Deck hat einen oder zwei, die gemeinsam führen dürfen.
ProblemNotALeader = { $card } kann kein Commander sein.
ProblemCannotLeadTogether = { $card } und { $other } können kein Deck gemeinsam führen.
ProblemOutsideIdentity = { $card } liegt außerhalb der Farbidentität des Commanders.
ProblemLeadersNotTaken = Dieses Format hat keine Commander.
ProblemBanned = { $card } ist in { $format } gebannt.
ProblemRestricted = { $card } ist in { $format } beschränkt: eine Kopie, nicht { $have }.
ProblemNotLegal = { $card } ist in { $format } nicht legal.
ProblemListBanned = { $card } ist durch { $list } gebannt.
ProblemListRestricted = { $card } ist durch { $list } beschränkt: eine Kopie, nicht { $have }.
ProblemListBannedAsCommander = { $card } darf unter { $list } kein Deck führen.
BadgeBanned = Gebannt
BadgeRestricted = Beschränkt
BadgeNotLegal = Nicht legal
BadgeTooMany = Zu viele
BadgeOffColour = Falsche Farbe
BadgeNoLeader = Kein Anführer
CheckOpen = Format und Liste
CheckTitle = Woran dieses Deck gemessen wird
CheckMore =
    { $count ->
        [one] und eins mehr
       *[other] und { $count } mehr
    }
RefusedNote = Die Liste { $list } weist dieses Deck ab.
RefusedTitle = Dieses Deck hält sich nicht an { $list }
ListNone = Keine
ListNew = Neue Liste
ListCopy = Kopieren
ListEdit = Bearbeiten
ListRead = Ansehen
ListDelete = Liste löschen
ListSave = Liste speichern
ListNameLabel = Name
ListSearchLabel = Karte suchen
ListOfficial = Offiziell
ListEmpty = Keine Karten auf dieser Liste.
ListStatusBanned = Gebannt
ListStatusRestricted = Beschränkt: eine Kopie
ListStatusBannedAsCommander = Als Commander gebannt
ListTitle = Bannliste
ListTitleOfficial = Offizielle Liste
ListCopyName = Kopie von { $name }
ListNewName = Meine Liste
ListNeedsGateway = Bannlisten liegen auf einem Gateway; melde dich bei einem an.
FilterKeyList = Auf Bannliste
FilterNoLists = Bannlisten kommen vom Gateway, und hier sind keine. Die Liste bleibt leer, solange eine solche Bedingung steht.
GatewayConnecting = Verbindung zum Gateway wird hergestellt …
GatewaySearchPlaceholder = Gateways nach Name, Adresse oder Version suchen…
GatewayGroupCompatible = Online · Kompatibel
GatewayGroupIncompatible = Online · Version inkompatibel
GatewayGroupOffline = Offline
GatewayFilterAll = Alle
GatewayFilterCompatible = Kompatibel
GatewayFilterIncompatible = Inkompatibel
GatewayFilterOffline = Offline
GatewaySortLastUsed = Sortierung: Zuletzt genutzt
GatewaySortName = Sortierung: Name
GatewaySortAddress = Sortierung: Adresse
GatewaySortVersion = Sortierung: Version
GatewayRefresh = Gateways aktualisieren
GatewayOfficialBadge = Offiziell
GatewayLastUsedBadge = Zuletzt genutzt
GatewayCompatibleShort = Kompatibel
GatewayIncompatibleShort = Inkompatibel
GatewayEmptyGroup = Keine Gateways in dieser Gruppe.
GatewayNoMatches = Keine Gateways entsprechen deiner Suche oder deinem Filter.
GatewayClearSearch = Alle Gateways anzeigen

SortDirAscHint = Reihenfolge: Aufsteigend (Asc)
SortDirDescHint = Reihenfolge: Absteigend (Desc)
SortDirUnsetHint = Reihenfolge: Standard (Unset)
