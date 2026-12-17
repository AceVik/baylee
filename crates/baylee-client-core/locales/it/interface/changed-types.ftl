HudNowTypes = Ora: { $types }

HudSharedTypesAll = Ora anche { $types }: tutti i permanenti
HudSharedTypesSome =
    Ora anche { $types }: { $count ->
        [one] un permanente
       *[other] { $count } permanenti
    }
HudTypeMark = +{ $types }
