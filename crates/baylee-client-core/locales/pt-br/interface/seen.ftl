SeenBook = Vistos
SeenSure = Certos
SeenMaybe = Talvez na mão
SeenOwn = O que sabem da minha mão
SeenShows =
    { $count ->
        [one] revela { $count } card
       *[other] revela { $count } cards
    }
SeenFirst = Visto pela primeira vez
SeenLands = Terrenos desvirados { $ready } de { $count }  ·  Custo { $mana } de mana
SeenPin = Fixar
SeenUnpin = Soltar
SeenFinish = Fechar tudo
SeenLarge = Grande
SeenSmall = Pequeno
SeenOnly = Só anotar
SeenTeam = Equipe
SeenList = Lista
SeenCards = Cards
SeenOf = { $at } de { $total }
SeenKnown = { $at } de { $total } vistos
SeenSum = Valores de mana
