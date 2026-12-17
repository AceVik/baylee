# The card types a permanent has now, on its label, where an effect changed them from its print (report 01a27b3afa14: a creature Vraska, the Silencer returned as a Treasure artifact).
# Arguments: types
HudNowTypes = Now: { $types }

# A card type every permanent on the battlefield gained together, said once
# at the table's middle with its source after " · " (report 01a280a4: a
# Mycosynth Lattice)
# Arguments: types
HudSharedTypesAll = Now also { $types }: every permanent

# A card type several permanents gained together, said once at the table's
# middle (report 01a280a4: Living Lands' Forests)
# Arguments: types, count
HudSharedTypesSome =
    Now also { $types }: { $count ->
        [one] one permanent
       *[other] { $count } permanents
    }

# The short mark beside a permanent that gained a card type with others
# (report 01a280a4); its whole type line is said where it is hovered
# Arguments: types
HudTypeMark = +{ $types }
