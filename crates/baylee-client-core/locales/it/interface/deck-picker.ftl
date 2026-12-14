DeckPickerCount =
    { $count ->
        [one] { $count } carta
       *[other] { $count } carte
    }
DeckPickerNotLegalHere = Questo mazzo non è legale in questo formato classificato.
DeckPickerRating = Punteggio mazzo
