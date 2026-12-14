ReplaysPerkTimeline = Zug-für-Zug Zeitachse
ReplaysPerkPerspectives = Alle Perspektiven & Hände
ReplaysPerkDeterministic = Deterministische Engine-Prüfung
ReplaysPlayNow = Jetzt spielen
ReplaysCount = { $shown } / { $total } Partien
ReplaysViewDetailed = Detail-Ansicht
ReplaysPlayers = { $count } Spieler
ReplaysExact = Exakt
TriggerOrderWins = Diese Reihenfolge gewinnt: Dein Gegner fällt zuerst.
TriggerOrderSurvives = Diese Reihenfolge verhindert deine Niederlage.
TriggerOrderRemembered = So hast du diese zuletzt sortiert.
TriggerOrderCountedLater = Erst entsteht, was danach gezählt wird.
TriggerOrderShuffleFirst = Erst mischen, dann die obersten Karten ansehen.
TriggerOrderLookFirst = Erst die obersten Karten ansehen, dann ziehen.
TriggerOrderInformFirst = Erst mehr sehen, dann entscheiden.
TriggerOrderSourceStays = Die Karte bleibt, bis ihre anderen Trigger erledigt sind.
TriggerOrderRemovalFirst = Erst entfernen, dann verstärken.
TriggerOrderOpponentFirst = Dein Gegner wird vor dir getroffen.
TriggerOrderGainFirst = Erst Leben gewinnen, dann verlieren.
TriggerOrderNoOpinion = Hier ist keine Reihenfolge klar besser.
RowTriggerOrder = Trigger sortieren
HelpTriggerOrder = Lösen mehrere deiner Trigger gleichzeitig aus, schlägt der Client eine Reihenfolge vor und merkt sich die Paare, die du umdrehst.
TriggerOrderAccept = Ohne Rückfrage übernehmen
TriggerOrderAcceptDetail = Übernimmt deine gemerkte Reihenfolge von selbst, wenn jedes Paar darin bekannt ist.
TriggerOrderNothingKept = Noch nichts gemerkt
TriggerOrderKept = Gemerkte Paare: { $count }
TriggerOrderHow = Oben löst zuerst auf. Zeile ziehen, oder mit der Leertaste aufnehmen und mit den Pfeilen bewegen.
TriggerOrderChooseTarget = Ziel danach wählen
TriggerOrderChooseMode = Modus danach wählen
TriggerOrderOptional = Optional
TriggerOrderMark = Gemerkt
TriggerOrderAbout = Zu { $about }
TriggerOrderMoveUp = Früher auflösen
TriggerOrderMoveDown = Später auflösen
TriggerOrderResolvesFirst = Löst zuerst auf
TriggerOrderResolvesLast = Löst zuletzt auf
TriggerOrderSplit = Einzeln sortieren
TriggerOrderJoin = Zusammenfassen
HistoryBackToVersion = Zurück auf Version { $version }
CalendarJanuary = Jan.
CalendarFebruary = Feb.
CalendarMarch = März
CalendarApril = Apr.
CalendarMay = Mai
CalendarJune = Juni
CalendarJuly = Juli
CalendarAugust = Aug.
CalendarSeptember = Sept.
CalendarOctober = Okt.
CalendarNovember = Nov.
CalendarDecember = Dez.

## Runenausrüstung: dieselben Regeln im Shop, Inventar und am Tisch.
# Arguments: vessel, sigil
RunicName = { $vessel } { $sigil }
RunicChalice = Kelch
RunicScepter = Zepter
RunicPrism = Prisma
RunicSeed = Saat
RunicTome = Foliant
RunicHorn = Horn
RunicFlask = Phiole
RunicBulwark = Bollwerk
RunicBanner = Banner
RunicLens = Linse
RunicDawn = des Morgens
RunicDusk = der Dämmerung
RunicRoot = der Wurzeln
RunicHearth = der Heimat
RunicBloom = der Blüte
RunicAsh = der Asche
RunicEmber = der Glut
RunicLore = des Wissens
RunicPulse = des Lebensbluts
RunicForge = der Schmiede
RunicVeil = des Schleiers
RunicValor = des Mutes
RunicFang = des Fangs
RunicEcho = des Echos
RunicWraith = der Geister
RunicStar = des Sternenfalls
RunicEventDawn = Zu Beginn deines Versorgungssegments
RunicEventDusk = Zu Beginn deines Endsegments
RunicEventRoot = Immer wenn ein Land unter deiner Kontrolle ins Spiel kommt
RunicEventHearth = Immer wenn eine Nichtspielsteinkreatur unter deiner Kontrolle ins Spiel kommt
RunicEventBloom = Immer wenn ein Kreaturenspielstein unter deiner Kontrolle ins Spiel kommt
RunicEventAsh = Immer wenn eine Kreatur unter deiner Kontrolle stirbt
RunicEventEmber = Immer wenn du einen Nichtkreaturenzauber wirkst
RunicEventLore = Immer wenn du eine Karte ziehst, außer der ersten in jedem deiner Ziehsegmente
RunicEventPulse = Immer wenn du Lebenspunkte dazuerhältst
RunicEventForge = Immer wenn ein Artefakt unter deiner Kontrolle ins Spiel kommt
RunicEventVeil = Immer wenn du einen Verzauberungszauber wirkst
RunicEventValor = Immer wenn eine oder mehrere Kreaturen unter deiner Kontrolle angreifen
RunicEventFang = Immer wenn eine Kreatur unter deiner Kontrolle einem Gegner Kampfschaden zufügt
RunicEventEcho = Immer wenn du eine Karte abwirfst
RunicEventWraith = Immer wenn eine Kreatur unter gegnerischer Kontrolle stirbt
RunicEventStar = Immer wenn du einen Spontanzauber oder eine Hexerei wirkst oder kopierst
# Arguments: event, count
RunicCharge =
    { $count ->
        [one] { $event }, lege { $count } Ladungsmarke auf diesen Gegenstand.
       *[other] { $event }, lege { $count } Ladungsmarken auf diesen Gegenstand.
    }
# Arguments: mana, charges, reward
RunicActivate =
    { $charges ->
        [one] { $mana }Entferne { $charges } Ladungsmarke von diesem Gegenstand: { $reward }. Aktiviere dies aus der Kommandozone.
       *[other] { $mana }Entferne { $charges } Ladungsmarken von diesem Gegenstand: { $reward }. Aktiviere dies aus der Kommandozone.
    }
RunicOnce = Aktiviere dies nur einmal pro Zug.
# Arguments: count
RunicLimit = Aktiviere dies nur { $count } Mal pro Zug.
# Arguments: reward
RunicLegend = Zu Beginn deines Versorgungssegments: { $reward }.
# Arguments: count
RunicRewardLife =
    { $count ->
        [one] Du erhältst { $count } Lebenspunkt dazu
       *[other] Du erhältst { $count } Lebenspunkte dazu
    }
