HudNowTypes = Ahora: { $types }

HudSharedTypesAll = Ahora también { $types }: todos los permanentes
HudSharedTypesSome =
    Ahora también { $types }: { $count ->
        [one] un permanente
       *[other] { $count } permanentes
    }
HudTypeMark = +{ $types }
