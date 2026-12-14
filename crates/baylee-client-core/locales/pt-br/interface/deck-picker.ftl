DeckPickerCount =
    { $count ->
        [one] { $count } carta
       *[other] { $count } cartas
    }
DeckPickerNotLegalHere = Este deck não é permitido neste formato ranqueado.
DeckPickerRating = Pontuação do deck
