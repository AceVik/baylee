SeenBook = Viste
SeenSure = Certe
SeenMaybe = Forse ancora in mano
SeenOwn = Cosa sanno della mia mano
SeenShows =
    { $count ->
        [one] rivela { $count } carta
       *[other] rivela { $count } carte
    }
SeenFirst = Vista per la prima volta
SeenLands = Terre STAPpate { $ready } su { $count }  ·  Costo { $mana } mana
SeenPin = Fissa
SeenUnpin = Stacca
SeenFinish = Chiudi tutto
SeenLarge = Grande
SeenSmall = Piccola
SeenOnly = Solo note
SeenTeam = Squadra
SeenList = Lista
SeenCards = Carte
SeenOf = { $at } di { $total }
SeenKnown = Viste { $at } su { $total }
SeenSum = Valori di mana
