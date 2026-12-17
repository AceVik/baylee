HudNowTypes = Désormais : { $types }

HudSharedTypesAll = Désormais aussi { $types } : tous les permanents
HudSharedTypesSome =
    Désormais aussi { $types } : { $count ->
        [one] un permanent
       *[other] { $count } permanents
    }
HudTypeMark = +{ $types }
