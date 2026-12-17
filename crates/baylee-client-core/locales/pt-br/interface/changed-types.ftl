HudNowTypes = Agora: { $types }

HudSharedTypesAll = Agora também { $types }: todas as permanentes
HudSharedTypesSome =
    Agora também { $types }: { $count ->
        [one] uma permanente
       *[other] { $count } permanentes
    }
HudTypeMark = +{ $types }
