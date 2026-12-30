ManageVersionUnavailable = Some readings need a newer gateway.
# Arguments: value
ManageSourceRelease = Release { $value }
# Arguments: value
ManageSourceEngine = Engine { $value }
ManageSourceToken = Gateway token
ManageSourceLocal = In the gateway folder
ManageSourceProxy = Your proxy
# Arguments: value
ManageSourceOwner = Run by the operator ({ $value } is set)
ManageSourceConsole = Set in the console
ManageSourceDefault = Default
ManageSourceDatabase = Database
ManageAccessAccounts = Baylee accounts
ManageAccessBoth = Guests and Baylee accounts
ManageAccessDefault = Guests until linked to Baylee Central, then Baylee accounts only
ManageAccessNone = Nobody can join. Baylee accounts require a link to Baylee Central.
ManagePartNoAgent = No agent with the required engine is connected.
ManagePartWaitCards = Waiting for the card table
ManagePartUnreadable = Cannot read the card table. Deck checks are unavailable.
# Arguments: value
ManagePartUnset = Leave { $value } unset.
ManagePartDisconnected = No connection. No game can start.
ManagePartStartAgain = Restart the gateway.
ManagePartLink = Connect this gateway to Baylee Central first.
# Arguments: value
ManagePartPublic = { $value } only works locally. Register a public HTTPS address.
ManagePartDeploy = No new games during deployment
ManagePartMaintenance = No new games during scheduled maintenance
# Arguments: value
ManagePartFetching = Downloading version { $value }
# Arguments: value
ManagePartFetched = Version { $value } downloaded and verified
ManagePartLocalOnly = Use a public HTTPS address or set BAYLEE_BIND=0.0.0.0 for your local network.
# Arguments: value
ManagePartRegister = For Baylee accounts and ranked play, register on baylee.app and save the gateway token in { $value }.
ManagePartAlone = Only an unmodified release can use a second host for ranked matches.
ManagePartLastAlone = The last match ran here alone. No other host had room and the same version.
ManagePartInstallFirst = The update waits for the games a restart would end.
# Arguments: value
ManagePartSigned = Waiting for the signed package of version { $value }
# Arguments: value
ManagePartMatchVersion = Install version { $value } to share matches with gateways running it.
