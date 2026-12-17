HudNowTypes = Jetzt: { $types }

HudSharedTypesAll = Jetzt auch { $types }: alle Permanents
HudSharedTypesSome =
    Jetzt auch { $types }: { $count ->
        [one] ein Permanent
       *[other] { $count } Permanents
    }
HudTypeMark = +{ $types }
