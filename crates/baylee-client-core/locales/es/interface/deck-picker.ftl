DeckPickerCount =
    { $count ->
        [one] { $count } carta
       *[other] { $count } cartas
    }
DeckPickerNotLegalHere = Este mazo no es legal en este formato clasificatorio.
DeckPickerRating = Puntuación del mazo
