OptionTogether = { $first }, { $second }
OptionLoses = verliert { $ability }
AbilityBanding = Bündnisfähigkeit
AbilityFlying = Flugfähigkeit
AbilityFirstStrike = Erstschlag
AbilityDoubleStrike = Doppelschlag
AbilityTrample = Trampelschaden
AbilityHaste = Eile
AbilityVigilance = Wachsamkeit
AbilityLifelink = Lebensverknüpfung
AbilityDeathtouch = Todesberührung
AbilityMenace = Bedrohlichkeit
AbilityReach = Reichweite
AbilityHexproof = Fluchsicherheit
AbilityIndestructible = Unzerstörbarkeit
AbilityShadow = Irrealität
AbilitySwampwalk = Sumpftarnung
AbilityDefender = Verteidiger
AbilityRampage = Raserei { $amount }
AbilityProtectionWhite = Schutz vor Weiß
AbilityProtectionBlue = Schutz vor Blau
AbilityProtectionBlack = Schutz vor Schwarz
AbilityProtectionRed = Schutz vor Rot
AbilityProtectionGreen = Schutz vor Grün
AbilityProtectionArtifacts = Schutz vor Artefakten
AbilityProtectionColorless = Schutz vor farblos
AbilityProtectionChosen = Schutz vor einer Farbe deiner Wahl
OptionBaseSize = Basis-Stärke und -Widerstandskraft { $power }/{ $toughness }
OptionBasePower = Basis-Stärke { $power }
OptionBaseToughness = Basis-Widerstandskraft { $toughness }
OptionTap = tappen
OptionUntap = enttappen
OptionPutCounters = { $count } { $counter } auf das Ziel legen
OptionPutCountersHere = { $count } { $counter } auf dieses Permanent legen
OptionRemoveCounters = { $count } { $counter } von diesem Permanent entfernen
OptionDestroyEnchantments = alle Verzauberungen zerstören
OptionDestroyNonwhiteEnchantments = alle nichtweißen Verzauberungen zerstören
OptionDestroyLands = alle Länder zerstören
OptionDestroyCreatures = alle Kreaturen zerstören
OptionDestroyGreenCreatures = alle grünen Kreaturen zerstören
OptionDestroyWhiteCreatures = alle weißen Kreaturen zerstören
OptionDestroyOddCreatures = alle Kreaturen mit ungeradem Manabetrag zerstören
OptionDestroyEvenCreatures = alle Kreaturen mit geradem Manabetrag zerstören
OptionDestroyOtherOddCreatures = alle anderen Kreaturen mit ungeradem Manabetrag zerstören
OptionDestroyOtherEvenCreatures = alle anderen Kreaturen mit geradem Manabetrag zerstören
OptionExileOddCreatures = alle Kreaturen mit ungeradem Manabetrag ins Exil schicken
OptionExileEvenCreatures = alle Kreaturen mit geradem Manabetrag ins Exil schicken
ReselectCreature = Welche Kreatur soll etwas anderes angreifen? Wähle eine oder keine, dann bleibt der Rest, wie er ist.
ReselectAttacked = Was soll sie stattdessen angreifen? Wähle eins davon oder keins, dann greift sie den Spieler an.
OptionDamageAttackers = { $count } Schaden für jede angreifende Kreatur
OptionDamageBlockers = { $count } Schaden für jede blockende Kreatur
OptionColorWord = ein Farbwort ändern
OptionLandTypeWord = einen Standardland-Typ ändern
OptionToBattlefield = ins Spiel zurückbringen
OptionToHand = auf die Hand des Besitzers zurückbringen
OptionToLibraryTop = oben auf die Bibliothek des Besitzers legen
OptionToLibraryBottom = unter die Bibliothek des Besitzers legen
OptionCreateToken = einen { $token }-Spielstein erzeugen
OptionScry = Hellsicht { $amount }
OptionEnergy =
    { $count ->
        [one] { $count } Energiemarke erhalten
       *[other] { $count } Energiemarken erhalten
    }
OptionPlayExiled = die ins Exil geschickte Karte in diesem Zug spielen dürfen
OptionRevealLand = Karten aufdecken, bis du eine Länderkarte aufdeckst
OptionRevealNonland = Karten aufdecken, bis du eine Nichtland-Karte aufdeckst
OptionSacrificeLand = Ein Land opfern
OptionSacrificeFood = Eine Speise opfern
OptionSacrificeNonland = Ein Permanent opfern, das kein Land ist
OptionSacrificeOtherNonland = Ein anderes Permanent opfern, das kein Land ist
OptionDiscardCreature = Eine Kreaturenkarte abwerfen
OptionDiscardNonland = Eine Nichtland-Karte abwerfen
OptionSacrificePermanent = ein Permanent opfern
OptionDiscard =
    { $count ->
        [one] eine Karte abwerfen
       *[other] { $count } Karten abwerfen
    }
OptionDiscardRandom =
    { $count ->
        [one] eine zufällige Karte abwerfen
       *[other] { $count } zufällige Karten abwerfen
    }
OptionPayLife =
    { $count ->
        [one] { $count } Lebenspunkt zahlen
       *[other] { $count } Lebenspunkte zahlen
    }
OptionLoseLife =
    { $count ->
        [one] { $count } Lebenspunkt verlieren
       *[other] { $count } Lebenspunkte verlieren
    }
OptionTakeDamage = { $count } Schaden erhalten
OptionControllerDraws =
    { $count ->
        [one] nichts bezahlen: der Beherrscher zieht eine Karte
       *[other] nichts bezahlen: der Beherrscher zieht { $count } Karten
    }
OptionErupt = opfern: je { $counter } 1 Schaden für jeden Spieler und jede Kreatur ohne Flugfähigkeit
OptionSacrificeSelf = opfern
OptionHandToTop =
    { $count ->
        [one] eine Karte aus der Hand oben auf die Bibliothek legen
       *[other] { $count } Karten aus der Hand oben auf die Bibliothek legen
    }
OptionHandToBottom =
    { $count ->
        [one] eine Karte aus der Hand unter die Bibliothek legen
       *[other] { $count } Karten aus der Hand unter die Bibliothek legen
    }
OptionWithCounters = { $count } { $counter }
OptionNothing = nichts tun
OptionExileHand = deine Hand ins Exil schicken
OptionDiscardHand = deine Hand abwerfen
OptionShuffleHandGraveyard = deine Hand und deinen Friedhof in die Bibliothek mischen
OptionDraw =
    { $count ->
        [one] eine Karte ziehen
       *[other] { $count } Karten ziehen
    }
OptionDrawPerEnergy = eine Karte je bezahlter Energie ziehen
OptionDrawCommander = Karten in Höhe des größten Manabetrags deines Commanders ziehen
SideKhans = Khane
SideDragons = Drachen
SideAbzan = Abzan
SideJeskai = Jeskai
SideMardu = Mardu
SideSultai = Sultai
SideTemur = Temur
SideWar = Krieg
SidePeace = Frieden
SideMoney = Geld
SideFriends = Freunde
SideSecrets = Geheimnisse
SideFame = Ruhm
SideFortune = Reichtum
SideSilence = Schweigen
SideSnitch = Verpfeifen
SideBelieve = Glauben
SideDoubt = Zweifeln
SideNcr = RNK
SideLegion = Legion
