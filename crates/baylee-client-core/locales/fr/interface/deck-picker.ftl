DeckPickerCount =
    { $count ->
        [one] { $count } carte
       *[other] { $count } cartes
    }
DeckPickerNotLegalHere = Ce deck n’est pas autorisé dans ce format classé.
DeckPickerRating = Cote du deck
