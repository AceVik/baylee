# The button that rolls the planar die.
PlaneRoll = Roll

# In place of the cost, for the first roll of a turn.
PlaneRollFree = Free

# On the die while no roll is on offer.
PlaneRollWhy = Roll when you have priority in your main phase and the stack is empty.

# How the planar die works, on the plane's sheet.
PlaneDice = Four blanks, one chaos and one planeswalk. Your first roll each turn is free. Each further roll costs one more mana.

# The blank face of the planar die.
PlaneFaceBlank = Blank

# The chaos face of the planar die.
PlaneFaceChaos = Chaos

# The planeswalk face of the planar die.
PlaneFaceWalk = Planeswalk

# Under a plane: who its planar controller is.
# Arguments: player
PlaneController = Controlled by { $player }

# The reading seat rolled the planar die; `$face` is its face (`PlaneFace…`).
# Arguments: player, face, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogPlanarRollYou = { $you_subject } rolled the planar die: { $face }

# Another seat rolled the planar die.
# Arguments: player, face
LogPlanarRoll = { $player } rolled the planar die: { $face }

# The reading seat planeswalked; `$plane` is where to.
# Arguments: player, plane, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogPlaneswalkedYou = { $you_subject } planeswalked to { $plane }

# Another seat planeswalked.
# Arguments: player, plane
LogPlaneswalked = { $player } planeswalked to { $plane }

# The plane a game starts on: nobody planeswalked there.
# Arguments: unused_0, plane
LogPlaneStart = The game starts on { $plane }
