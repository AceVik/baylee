SeenBook = Gesehen
SeenSure = Sicher
SeenMaybe = Vielleicht noch
SeenOwn = Was die anderen von mir wissen
SeenShows =
    { $count ->
        [one] zeigt { $count } Karte
       *[other] zeigt { $count } Karten
    }
SeenFirst = Zum ersten Mal gesehen
SeenLands =
    { $count ->
        [one] { $count } Land · { $ready } ungetappt  ·  Kosten { $mana } Mana
       *[other] { $ready } von { $count } Ländern ungetappt  ·  Kosten { $mana } Mana
    }
SeenPin = Anheften
SeenUnpin = Lösen
SeenFinish = Alle fertig
SeenLarge = Groß zeigen
SeenSmall = Klein zeigen
SeenOnly = Nur ins Buch
SeenTeam = Team
SeenList = Liste
SeenCards = Karten
SeenOf = { $at } von { $total }
SeenKnown = { $at } von { $total } gesehen
SeenSum = Manabeträge
