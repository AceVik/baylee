# The Ring tempts the reading seat (CR 701.54), and its Ring-bearer is `$bearer`.
# Arguments: player, bearer, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject, you_object
LogRingYou = The Ring tempts { $you_object }; Ring-bearer: { $bearer }

# The Ring tempts another seat, and its Ring-bearer is `$bearer`.
# Arguments: player, bearer
LogRing = The Ring tempts { $player }; Ring-bearer: { $bearer }

# The Ring tempts the reading seat, which controls no creature to bear it.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject, you_object
LogRingNoBearerYou = The Ring tempts { $you_object }

# The Ring tempts another seat, which controls no creature to bear it.
# Arguments: player
LogRingNoBearer = The Ring tempts { $player }

# The head of what a player’s Ring says (CR 701.54c): how many of its four
# abilities are in force.
# Arguments: level
RingTitle = The Ring · level { $level } of 4

# The Ring among what a player’s plate says of them, as `PlatePoison` is.
# Arguments: level
RingPlate = the Ring, level { $level }

# The creature that bears a player’s Ring.
# Arguments: name
RingBearerNamed = Ring-bearer: { $name }

# A player the Ring tempted has no creature that bears it now.
RingNoBearer = no Ring-bearer

# On the preview of a creature that bears its controller’s Ring.
# Arguments: level
RingBearerLevel = Ring-bearer · level { $level }

# Resolution choice: which creature bears the reader’s Ring.
ChooseRingBearer = Choose your Ring-bearer

# Beside a room of a dungeon’s map (CR 309): the player’s marker is in it.
DungeonHere = (here)

# In the head of a dungeon’s map: how many dungeons its player completed.
# Arguments: count
DungeonCompleted = Completed: { $count }

# On a player’s sheet: how many dungeons they completed this game (CR 309.7).
# Arguments: count
DungeonsCompleted = Dungeons completed: { $count }

# A dungeon the reader may enter, and how many rooms it has.
# Arguments: dungeon, count
DungeonOffered = { $dungeon } · { $count } rooms

# The button under a dungeon’s map: enter the chosen room or dungeon.
# Arguments: place
DungeonEnter = Enter { $place }
