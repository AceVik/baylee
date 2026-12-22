OptionTogether = { $first }, { $second }
OptionLoses = Verliert { $ability }
AbilityBanding = Bündnisfähigkeit
AbilityFlying = Flugfähigkeit
AbilityFirstStrike = Erstschlag
AbilityDoubleStrike = Doppelschlag
AbilityTrample = Trampelschaden
AbilityHaste = Eile
AbilityVigilance = Wachsamkeit
AbilityLifelink = Lebensverknüpfung
AbilityDeathtouch = Todesberührung
AbilityMenace = bedrohlich
AbilityReach = Reichweite
AbilityHexproof = fluchsicher
AbilityIndestructible = unzerstörbar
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
OptionTap = Tappen
OptionUntap = Enttappen
OptionPutCounters = { $count } { $counter } darauf legen
OptionRemoveCounters = { $count } { $counter } davon entfernen
OptionDestroyEnchantments = Alle Verzauberungen zerstören
OptionDestroyNonwhiteEnchantments = Alle nichtweißen Verzauberungen zerstören
OptionDestroyLands = Alle Länder zerstören
OptionDestroyCreatures = Alle Kreaturen zerstören
OptionDestroyGreenCreatures = Alle grünen Kreaturen zerstören
OptionDestroyWhiteCreatures = Alle weißen Kreaturen zerstören
OptionDamageAttackers = { $amount } Schaden für jede angreifende Kreatur
OptionDamageBlockers = { $amount } Schaden für jede blockende Kreatur
OptionColorWord = Ein Farbwort ändern
OptionLandTypeWord = Einen Standardland-Typ ändern
OptionToBattlefield = Ins Spiel zurückbringen
OptionToHand = Auf die Hand des Besitzers zurückbringen
OptionToLibraryTop = Oben auf die Bibliothek des Besitzers legen
OptionToLibraryBottom = Unter die Bibliothek des Besitzers legen
OptionCreateToken = Einen { $token }-Spielstein erzeugen
OptionEnergy = { $amount } Energie erhalten
OptionPlayExiled = Du darfst die ins Exil geschickte Karte in diesem Zug spielen
OptionRevealLand = Karten aufdecken bis zu einer Länderkarte
OptionRevealNonland = Karten aufdecken bis zu einer Nichtland-Karte
OptionSacrificeLand = Ein Land opfern
OptionSacrificeFood = Eine Speise opfern
OptionSacrificeNonland = Ein Permanent opfern, das kein Land ist
OptionSacrificeOtherNonland = Ein anderes Permanent opfern, das kein Land ist
OptionDiscardCreature = Eine Kreaturenkarte abwerfen
OptionDiscardNonland = Eine Nichtland-Karte abwerfen
OptionLoseLife = { $amount } Lebenspunkte verlieren
OptionTakeDamage = { $amount } Schaden erhalten
OptionPayNothing = Nichts bezahlen
OptionErupt = Opfern: Schaden in Höhe seiner { $counter } für jede Kreatur ohne Flugfähigkeit und jeden Spieler
OptionSacrificeSelf = Opfern
# Arguments: count
OptionHandToTop =
    { $count ->
        [one] Eine Karte aus der Hand oben auf die Bibliothek legen
       *[other] { $count } Karten aus der Hand oben auf die Bibliothek legen
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
        [one] Eine Karte aus der Hand unter die Bibliothek legen
       *[other] { $count } Karten aus der Hand unter die Bibliothek legen
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $count } { $counter }
