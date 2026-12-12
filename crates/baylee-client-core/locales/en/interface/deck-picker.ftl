# Main deck only. The sideboard count is displayed separately.
# Arguments: count
DeckPickerCount =
    { $count ->
        [one] { $count } card
       *[other] { $count } cards
    }
DeckPickerNotLegalHere = This deck isn’t legal in this ranked format.
DeckPickerRating = Deck rating
