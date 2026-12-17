HudNowTypes = Теперь: { $types }

HudSharedTypesAll = Теперь также { $types }: все перманенты
HudSharedTypesSome =
    Теперь также { $types }: { $count ->
        [one] { $count } перманент
        [few] { $count } перманента
        [many] { $count } перманентов
       *[other] { $count } перманента
    }
HudTypeMark = +{ $types }
