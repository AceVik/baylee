OptionTogether = { $first }, { $second }
OptionLoses = Perde { $ability }
AbilityBanding = branco
AbilityFlying = volare
AbilityFirstStrike = attacco improvviso
AbilityDoubleStrike = doppio attacco
AbilityTrample = travolgere
AbilityHaste = rapidità
AbilityVigilance = cautela
AbilityLifelink = legame vitale
AbilityDeathtouch = tocco letale
AbilityMenace = minacciare
AbilityReach = raggiungere
AbilityHexproof = anti-malocchio
AbilityIndestructible = indistruttibile
AbilityShadow = ombra
AbilitySwampwalk = passa-paludi
AbilityDefender = difensore
AbilityRampage = furia { $amount }
AbilityProtectionWhite = protezione dal bianco
AbilityProtectionBlue = protezione dal blu
AbilityProtectionBlack = protezione dal nero
AbilityProtectionRed = protezione dal rosso
AbilityProtectionGreen = protezione dal verde
AbilityProtectionArtifacts = protezione dagli artefatti
AbilityProtectionColorless = protezione da incolore
AbilityProtectionChosen = protezione da un colore a tua scelta
OptionBaseSize = Forza e costituzione base { $power }/{ $toughness }
OptionBasePower = Forza base { $power }
OptionBaseToughness = Costituzione base { $toughness }
OptionTap = TAPpare
OptionUntap = STAPpare
OptionPutCounters = Mettere { $count } { $counter }
OptionRemoveCounters = Rimuovere { $count } { $counter }
OptionDestroyEnchantments = Distruggere tutti gli incantesimi
OptionDestroyNonwhiteEnchantments = Distruggere tutti gli incantesimi non bianchi
OptionDestroyLands = Distruggere tutte le terre
OptionDestroyCreatures = Distruggere tutte le creature
OptionDestroyGreenCreatures = Distruggere tutte le creature verdi
OptionDestroyWhiteCreatures = Distruggere tutte le creature bianche
OptionDamageAttackers = { $amount } danni a ogni creatura attaccante
OptionDamageBlockers = { $amount } danni a ogni creatura bloccante
OptionColorWord = Cambiare una parola di colore
OptionLandTypeWord = Cambiare un tipo di terra base
OptionToBattlefield = Rimetterla sul campo di battaglia
OptionToHand = Riprenderla in mano al suo proprietario
OptionToLibraryTop = Metterla in cima al grimorio del suo proprietario
OptionToLibraryBottom = Metterla in fondo al grimorio del suo proprietario
OptionCreateToken = Creare una pedina { $token }
OptionEnergy = Ottenere { $amount } energia
OptionPlayExiled = Puoi giocare la carta esiliata in questo turno
OptionRevealLand = Rivelare carte fino a una carta terra
OptionRevealNonland = Rivelare carte fino a una carta non terra
OptionSacrificeLand = Sacrificare una terra
OptionSacrificeFood = Sacrificare un Cibo
OptionSacrificeNonland = Sacrificare un permanente non terra
OptionSacrificeOtherNonland = Sacrificare un altro permanente non terra
OptionDiscardCreature = Scartare una carta creatura
OptionDiscardNonland = Scartare una carta non terra
OptionLoseLife = Perdere { $amount } punti vita
OptionTakeDamage = Subire { $amount } danni
OptionPayNothing = Non pagare nulla
OptionErupt = Sacrificarla: danni pari ai suoi { $counter } a ogni creatura senza volare e a ogni giocatore
OptionSacrificeSelf = Sacrificare
# Arguments: count
OptionHandToTop =
    { $count ->
        [one] Mettere una carta dalla tua mano in cima al tuo grimorio
       *[other] Mettere { $count } carte dalla tua mano in cima al tuo grimorio
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
        [one] Mettere una carta dalla tua mano in fondo al tuo grimorio
       *[other] Mettere { $count } carte dalla tua mano in fondo al tuo grimorio
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $count } { $counter }
