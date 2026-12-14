DeckPickerCount =
    { $count ->
        [one] { $count } карта
        [few] { $count } карты
        [many] { $count } карт
       *[other] { $count } карты
    }
DeckPickerNotLegalHere = Эта колода недопустима в данном рейтинговом формате.
DeckPickerRating = Рейтинг колоды
