## LAN parties: people on one network play together without an account

# The head of the sheet, the menu's item and a party nobody named.
LanTitle = LAN party

# Under the sheet's head.
LanLead = Play with people on your network. No account needed.

LanOpenCaption = Open a party

LanJoinCaption = Join a party

LanYourName = Your name

LanPartyName = Name of the party

# A field's hint; the address is an example.
LanAddress = Address, e.g. 192.168.0.12

LanCode = Six-digit code

LanOpen = Open party

# Asks at the address; the code comes next.
LanLook = Connect

# Comes in with the code.
LanComeIn = Join

LanLeave = Leave party

LanEnd = End party

LanNeedsName = Enter your name first.

LanNotHere = Baylee cannot open a party on this computer. You can join one that somebody else hosts.

LanKnocking = Connecting to the party…

LanNoAddress = This is not an address on a local network. Ask for the one the host sees in Baylee.

LanNobody = Nobody answers at this address. Check it, and whether you are both on the same network.

LanNoParty = Something answers at this address, but it is not a Baylee party.

# Arguments: host, party
LanHosts = { $host } hosts “{ $party }”.

LanHostSees = The game runs on the host's computer. Whoever controls that computer could see every hand.

LanLocked = The host lets nobody else in at the moment.

LanFull = The party is full.

# Arguments: seconds
LanWait = Too many attempts. You can try again in { $seconds } s.

LanVersion = The host plays another version of Baylee. You both need the same one.

LanChecking = Checking the code…

LanDigits = The code has six digits.

LanWrongCode = This code is wrong. Ask the host for the current one.

LanBadName = This name cannot be used. Choose another one.

LanLost = The connection to the party is lost.

LanOpening = Opening the party…

LanPort = TCP port 28799 is in use on this computer. Perhaps Baylee is running twice.

LanNoNetwork = This computer is on no network with an IPv4 address, so nobody else can join.

LanProgram = The party ended because of an error in Baylee.

LanEnded = The host has ended the party.

LanRemoved = The host has removed you from the party.

LanLeaveFirst = You are at a LAN party. Leave it first.

# Above the address and the code, which stand in large figures.
LanReadOut = Tell your guests this address and this code:

LanNewCode = New code

LanLock = Let nobody else in

LanUnlock = Let people in again

LanLockedHere = Nobody else can join now.

LanGuessed = Somebody tried too many wrong codes, so nobody else can join now.

LanCrowded = Many connections are waiting at the door. Somebody may be keeping others out. Whoever was here before still gets in.

LanChoose = This computer is on several networks. Choose the one your guests are on.

LanOnlyVpns = This computer is only on networks that look like a VPN. Choose one only if your guests are on it.

LanChooseThis = Choose

# After a network's name and address.
LanVpn = looks like a VPN

LanVpnMeans = Through a VPN, people outside your home could reach your party.

LanNetworkGone = The party's network is gone. Choose another, or wait until it is back.

LanWall = Windows does not let guests through any more. End the party and open it again: Windows will ask you then.

LanNobodyComes = If nobody can join, a firewall may be in the way: Baylee needs TCP port 28799. Your system may also ask whether Baylee may use the local network.

# Above the list of everybody at the party.
LanPeople = At the party

# Arguments: name
LanAway = { $name } (away)

# Arguments: number
LanTable = Table { $number }

# After a table's name: its game has not begun.
LanGathering = waiting

# After a table's name.
LanPlaying = playing

# After a table's name.
LanGameOver = game over

# After a table's name: its game ended by an error.
LanGameBroke = game broke off

LanSit = Take a seat

LanToTable = To the table

LanRemove = Remove

# A question to the host, with Yes and No under it.
# Arguments: name, address
LanSame = Is this { $name } from before? They come from { $address }. If you say yes, they get { $name }'s name, chair and hand, and the first { $name } cannot come back. Ask them if you are not sure.

# Arguments: host
LanCalling = The connection is lost. Trying to reach { $host } again…

LanEndsWith = The party ends when you close Baylee or leave offline play.

LanDeckShown = Everybody at the party sees the name, format and size of your deck, and what breaks its format.

LanRefusedChanged = That is not possible any more. The table has changed.

LanRefusedNoDeck = Choose a deck first.

LanRefusedSize = This deck is too large for a LAN party.

# Arguments: card
LanRefusedCard = The host's Baylee does not know this card: { $card }

LanRefusedShape = The host's Baylee cannot use this deck.

LanRefusedNotReady = Not everybody is ready with a deck.

LanRefusedSetup = These table settings do not go together.

LanRefusedEngine = The game could not be started. Try again.

# After somebody who left a running game.
LanLetHousePlay = Let the house play

LanAwayWaits = The game waits for whoever is away. If the house plays for them, it does so until this game is over.

# The step before a party on Windows: its firewall lets nobody in yet.
LanLetThrough = So that others can join, Windows has to let them through to your party.

# Quotes the button `LanAllow` and Windows' own question. “Network Command Shell” is what
# an English Windows calls the program that asks; “Microsoft Windows” stands there in every
# language.
LanAsksOnce = When you press “Allow”, Windows asks whether the “Network Command Shell” by “Microsoft Windows” may make changes to this computer. Answer “Yes”. This is needed only once.

# The same step where a rule of Windows keeps this program out.
LanShutOut = Windows keeps guests away from Baylee, mostly because its own question was closed once.

# As `LanAsksOnce`, with two or three questions. Windows cannot be told to remove only the
# rules that keep somebody out, so it says that all of them go.
LanAsksMore = When you press “Allow”, Baylee first has every rule removed that Windows has for incoming connections to its party program, also one that lets somebody in. Windows asks more than once whether the “Network Command Shell” by “Microsoft Windows” may make changes to this computer. Answer “Yes” each time.

# Under either. Quotes the settings' section `SectionNetwork`.
LanOpensPort = This opens TCP port 28799 to the other computers in every network that Windows counts as private, for whatever program on this computer listens there. Nobody can join in any other network. You can turn it off again in the settings, under “Gateway & downloads”.

LanAsking = Windows is asking now. Its question may be behind this window.

LanSaidNo = Windows did not allow it, so there is no party. Try again, or let somebody else host and join them.

# Nothing to press but Try again, here and in the four below.
LanBarred = A firewall rule on this computer blocks TCP port 28799. Whoever set it up can remove it.

# Quotes the names in Windows' own settings, here and in the next.
LanShut = Windows is set to block all incoming connections. You can change that under “Windows Security”, “Firewall & network protection”, “Private network”.

LanNotPrivate = Windows counts this network as public, and lets guests in only on a private one. If it is your own network, you can change that: in the Windows settings under “Network & internet”, open the network's properties and choose “Private network”. Baylee never changes this itself.

LanUnsaid = Windows does not say whether guests can come in.

# A button.
LanAllow = Allow

# A switch in the settings, on Windows only.
RowLanGuests = Let others on my private networks join my parties

HelpLanGuests = Opening a LAN party turns this on. When you turn it off, Windows asks you once and then lets nobody in any more. Turn it off before you uninstall Baylee; otherwise the rule stays in Windows.
