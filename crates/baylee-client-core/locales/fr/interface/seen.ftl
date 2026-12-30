SeenBook = Vues
SeenSure = Certaines
SeenMaybe = Peut-être encore en main
SeenOwn = Ma main vue des autres
SeenShows =
    { $count ->
        [one] révèle { $count } carte
       *[other] révèle { $count } cartes
    }
SeenFirst = Première apparition
SeenLands = Terrains dégagés { $ready } sur { $count }  ·  Coût { $mana } mana
SeenPin = Épingler
SeenUnpin = Détacher
SeenFinish = Tout fermer
SeenLarge = En grand
SeenSmall = En petit
SeenOnly = Carnet seul
SeenTeam = Équipe
SeenList = Liste
SeenCards = Cartes
SeenOf = { $at } sur { $total }
SeenKnown = { $at } sur { $total } vues
SeenSum = Valeurs de mana
