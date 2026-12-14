# Includes damage to permanents.
# Arguments: total, combat
HistoryDamage = { $total } damage dealt, including { $combat } combat damage
# Life changes can occur independently of damage.
# Arguments: gained, lost
HistoryLife = All players gained { $gained } life and lost { $lost } life
# Counts actual zone changes only.
# Arguments: total
HistoryGraves = Battlefield → graveyard · { $total } permanents
# Only abilities explicitly recorded as triggered.
# Arguments: total
HistoryTriggers = Triggered abilities put on the stack · { $total }
# Seek from an entry in the open log.
HistoryJump = Pause at this event
# Earlier in the step, with no implication of causality.
# Arguments: amount
HistoryEarlier = Earlier damage this step · { $amount }
# Log access from the replay bar.
HistoryEvents = Show event history and jump to a play
HistoryPrev = Previous event of this kind
HistoryNext = Next event of this kind
HistoryPhaseBack = Previous phase
HistoryPhaseNext = Next phase
