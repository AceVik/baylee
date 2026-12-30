SeenBook = Vistas
SeenSure = Seguras
SeenMaybe = Quizá aún en mano
SeenOwn = Lo que saben de mi mano
SeenShows =
    { $count ->
        [one] muestra { $count } carta
       *[other] muestra { $count } cartas
    }
SeenFirst = Vista por primera vez
SeenLands = Tierras enderezadas { $ready } de { $count }  ·  Coste { $mana } de maná
SeenPin = Fijar
SeenUnpin = Soltar
SeenFinish = Cerrar todo
SeenLarge = En grande
SeenSmall = En pequeño
SeenOnly = Solo libreta
SeenTeam = Equipo
SeenList = Lista
SeenCards = Cartas
SeenOf = { $at } de { $total }
SeenKnown = { $at } de { $total } vistas
SeenSum = Valores de maná
