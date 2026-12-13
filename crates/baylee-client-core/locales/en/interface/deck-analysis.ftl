# Lands drawn through a chosen turn.
BuildAnalysisTitle = Lands by turn
# Probability of drawing at least one land per turn in total.
# Arguments: turn, chance
BuildAnalysisChance = Draw at least { $turn } · { $chance }%
# Assumptions of the estimate.
BuildAnalysisAssumption = Seven cards on the play, one draw per turn from turn 2. No mulligans, ramp or extra draws.
# Show limitations of estimating mana sources from printed abilities.
BuildAnalysisSources = A source can count for several colours. Conditional sources and fetches may be missing.
# No known source for a cost colour.
# Arguments: colour
BuildAnalysisNoSource = { $colour }: no source detected for this colour's costs. Check the mana base.
# Suggest reviewing the mana base below even odds.
BuildAnalysisLowOdds = The chance of drawing enough lands by this turn is below 50%. Review the land count and curve.
# Saved variants · same estimate.
BuildAnalysisCompare = Saved variants · same estimate
# Compare a saved variant under the same draw assumptions.
# Arguments: name, lands, cards, chance
BuildAnalysisVariant = { $name }: { $lands } lands / { $cards } cards · { $chance }%
# A variant with unresolved cards or a short library.
# Arguments: name
BuildAnalysisUnavailable = { $name } · Library too small or incomplete
