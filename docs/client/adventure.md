# An Adventure between games

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The world, character and encounter screens. **Normative.** **For** players and world developers.

**In short.** Choose a hero and follow the map to a task. Encounters open at the usual table. Only the realm confirms a move, a purchase or a change to your deck.

On desktop the lobby also opens [Adventure](../play/adventure.md). The
native client owns the authenticated world socket.
`baylee-world-client-core` holds shared state, `baylee-client-world`
renders the twelve regions and avatars, and `baylee-client-world-ui`
produces player intents. A private encounter uses the ordinary duel
client. Keep rules, prices, quest gates, movement authority and encounter
settlement on the server.

The recorded Adventure score has one instrumental loop per region.
Region changes blend tracks over 1.2 seconds. Each loop overlaps its own
tail by 3.5 seconds. The regular Music control also applies here. Atmosphere
controls the market, woods, vault, running water and nearby fires. Dialogue
has its own level. Both follow master volume, background mute and account
sound independently of the effects fader. Escape opens the Adventure menu
after dismissing text entry or a sheet. The menu captures local input while
the realm continues. Bloom and vignette scale each region's authored levels.
The shadow toggle applies only to the Adventure sun.
Each hero hears a recording once per visit
in the selected language. A quest offer takes priority over an introduction
when its speaker cue and visible objective match the local recording.
Personalised reunions stay in text. The [audio register](../../art/baylee/world/audio/README.md)
lists the cast, takes and source terms.

The regional map reads roads, waypoint positions, discoveries and
opponent ranges from the server. It draws only the
regions in the loaded pack. A route to a distant objective highlights the
first exit in the current area. Crossing it requires the usual movement
and reach checks. Signposts identify roads. A single portal opens the
waypoint list. In a town, the map offers immediate travel to any other
discovered region. Elsewhere the client approaches the local portal
before requesting the jump. A private return turns the Sonnenhain
portal gold until departure. Town recall always leads to Sonnenhain.

On the v4 map a wilderness square measures 96 metres across. The scene
and atlas share road geometry. Ground picks use the active map's extent.
The map darkens unexplored ground and clears it around confirmed hero
positions. Fog is local to this session. Waypoints persist per hero.
Snow, sunlit dust, falling petals and storm light distinguish the four
highland regions. Reduced motion also governs these effects.

The Amberfields mill and the winding house share the same rotating
mechanism. The marsh ponds occupy the server's rectangular obstacles.
The sea replaces the ground south of the quay at both terrain detail
levels. Three piers carry the walkable paths into the harbour. Each
district combines independent building fades with distant skyline
sectors. The brass instrument in High Town shares one finish across
its rotating frames, so it fades as one when it hides the hero.

An Adventure seat supplies a game ID, the encounter zone and the names of
the opponent and any reinforcements in both languages. On opening the table,
the client applies `TableTheme::Adventure` for the town, forest or vault to
the playing surface, sky and rail decorations. The client localizes the
opposing seats in seat order. A practice duel localizes the other hero
regardless of which seat the player holds. A seat reclaimed through the
ordinary lobby uses the host's roster and standard table.

## Camera and portraits

The Adventure camera has its own HDR, shadow, fog and bloom settings.
They belong to the region hierarchy and disappear on a switch to the
table. Terrain texture handles live for a visit. The ground projection
and picks stay in metres on the horizontal plane. Client animation
smooths successive server positions, turns towards the path and drives
foot placement from distance travelled. The editor and world use the
same rig. See the [art register](../../art/baylee/world/README.md).

The private portrait camera frames the whole character for equipment and
the current speaker's face during dialogue. A new conversation discards
the previous portrait. NPC anatomy and wardrobe choices apply only to the
named inhabitant. The speaker and the conversation portrait share an
animation clock. The separate world editor reads the same geometry,
vertex colours, skin coordinates and joint information for its turntable.
Only the skull uses the complexion map. UVs follow the unposed head
through turns and animations. The desktop material packs linear pigment
and hair side by side and reads perceptual roughness from a second map.
The WebGL preview samples the same skin tile. Mip levels filter out pores
at a distance. Fur, eyes, brows and ornaments keep their own surfaces.

The Adventure interface owns chat focus and modal panels. It handles
these before the scene reads a pointer click, a drag or the wheel.
Click another player's avatar or nameplate to open their social actions.
Follow sends the chosen character ID to the realm. The realm uses
confirmed positions to stay nearby and stops when the target disappears.
Taking over movement or losing the target ends the follow.
The map uses the same server quest step as the journal. Both maps move
markers with the current projection. The chat composer keeps plain text
separate from structured personal events. The equipment panel displays
confirmed possessions and the cheapest local offer for a missing piece.
Each ancestry has a painted landscape, reflected light and a characteristic
idle motion. The portrait follows the pointer while facing the viewer.
Face sculpting holds the rig and hair still for precise adjustments.

Adventure motion uses the shared reduced-motion preference. The world
surface keeps separate layers for the HUD, a foreground window and
short-lived notices and enemy inspections. Inspecting a creature leaves
the other controls in place. Switching sheets retains the disabled HUD,
but opening or closing the first sheet replaces its input shield. A
realm revision invalidates the displayed character and its controls.
Opening progress follows the logical window across those rebuilds.
Closing removes the contents and their input targets immediately and
fades a non-interactive glass outline for 100 ms. Reopening cancels it.
The 3D scene continues to interpolate distant actors at the locations
approved by the server, postponing costume assembly and joint animation
outside the camera and its shadow margin. The hero, the current speaker
and portraits remain active.

The character chooser can open a saved hero or create another. Character
and guild name fields and chat own keyboard focus before steering or deck
shortcuts. The guild sheet (**G**) shows the private member list, invitations
and merchant reputation. A guild change clears the old guild's transcript.
Membership changes clear the guild draft before a new audience can read it.
The equipment sheet uses an isolated offscreen camera and the same avatar
rig as the scene. The quick bar selects one of three Adventure loadouts.
The existing lobby deck builder opens an isolated collection for the active
loadout. The visit stays connected while the shell owns the screen. Only
the realm saves a loadout, and only its confirmed counts clear pending edits.
Only a server-confirmed loadout is used on entering the existing table.
The character sheet, minimap and world draw from the same projection.
NPCs and remote players receive only equipment that should be visible.
In the Echo Vault, the client builds masonry from the same closed rectangles
and discs that the workers enforce for movement. Wind displacement also
runs in shadow passes. See [the editor](../../web/world-editor/README.md)
for the separate developer client.
