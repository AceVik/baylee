# Stille Nacht for guitar, violin, flute, clarinet, strings and harp. Arrangement and harmony ours.
# A unit is a sixteenth, a bar is six eighths.
title: Stille Nacht
tune: stille-nacht.tune
bar: 12
beat: 6

shape G    3 2 0 0 0 3
shape G/B  x 2 0 0 3 3
shape G/D  x x 0 0 0 3
shape C    x 3 2 0 1 0
shape C/G  3 3 2 0 1 0
shape Cj   x 3 2 0 0 0
shape C/E  0 3 2 0 1 0
shape D7   x x 0 2 1 2
shape D7a  x 0 0 2 1 2
shape Am7  x 0 2 0 1 0
shape Em   0 2 2 0 0 0
shape Em7  0 2 2 0 3 0
# Rocking eighths for the cradle, and what varies them.
pat rock = b:2 3 2 1 2 3
pat half = b:2 3 2
pat turn = b:2 3 {1 2}
pat lull = b:2 {3 2 1} {3 2 1} a:2 {3 2 1} {3 2 1}
pat lulh = b:2 {3 2 1} {3 2 1}

part violin   violin   gain=0    pan=-0.28 depth=0.12 voice=1 lag=6
part flute    flute    gain=0    pan=0.02  depth=0.25 voice=1 lag=6
part clarinet clarinet gain=-4   pan=-0.12 depth=0.35 voice=1.2
part violins  violins  gain=-8   pan=-0.45 depth=0.55 voice=2
part violas   violas   gain=-9   pan=0.28  depth=0.60 voice=3
part celli    celli    gain=-6   pan=0.42  depth=0.45 voice=4
part cello    celli    gain=1    pan=0.12  depth=0.18 voice=1 lag=4
part bass     bass     gain=-9   pan=0.14  depth=0.55 voice=4
part pluck    bass.pizz gain=-8  pan=0.14  depth=0.45 voice=4
part guitar   guitar   gain=-5.5 pan=0.20  depth=0.05
part harp     harp     gain=-7   pan=-0.50 depth=0.45
part glock    glock    gain=-17  pan=0.45  depth=0.75

section intro upm=250
chords: G:12 C:6 D7:6
guitar: !mp @G %rock | @C %half @D7 b:2 3 2 |

section one upm=256 lead=violin slow=134-144:1.12
chords: G:12 G:12 D7:12 G:12 C:12 G:12 Am7:12 G:6 Em:6 D7:12 G:12 G:6 D7:6 C:6 G:6
violin: !mp ( d5:3 e5:1 d5:2 ) b4:6 | !< ( d5:3 e5:1 d5:2 ) !mf b4:6' | a5:4 a5:2 f#5:6 | !> ( g5:4 g5:2 ) !mp d5:6' |
  !< e5:4 e5:2 ( g5:3 f#5:1 e5:2 ) | ( d5:3 e5:1 d5:2 ) !mf b4:6' | e5:4 e5:2 ( g5:3 f#5:1 e5:2 ) | !> ( d5:3 e5:1 d5:2 ) !mp b4:6' |
  !< a5:4 a5:2 ( c6:3 a5:1 f#5:2 ) | !f ( g5:6 !> b5:6 ) | !mf ( g5:3 d5:1 b4:2 ) !> ( d5:3 c5:1 a4:2 ) | !mp g4:12' |
guitar: !mp @G %rock | %rock | @D7 %rock | @G %rock | @C %rock | @G/B %rock | @Am7 %rock | @G b:2 3 2 @Em b:2 3 2 |
  @D7 %rock | @G/B %rock | @G/D b:2 3 2 @D7 b:2 3 2 | @C/G b:2 4 3 @G b:2 3 {1 2} |
# The cello comes in with a voice of its own when the tune goes to the subdominant.
celli: r:48 | !p !< ( g3:6 c3:6 ) | !mp ( b2:3 d3:3 g3:3 f#3:3 ) | ( e3:6 c3:6 ) | ( b2:6 !> e3:6 ) |
  !p ( f#3:6 !< a3:6 ) | !mp ( g3:6 d3:6 ) | !> b3:6 ( a3:3 f#3:3 ) | !p ( e3:6 d3:6 ) |

section two upm=262 lead=flute slow=132-144:1.18
chords: G:12 G:6 Em7:6 D7:12 G:12 C:12 G:6 Em:6 C:6 Am7:6 G:12 Am7:6 D7:6 Em:6 Cmaj7:6 G:6 D7:6 C:6 G:6
flute: !mf ( d5:3 e5:1 d5:2 ) b4:6' | !< ( d5:3 e5:1 d5:2 ) !f b4:6' | a5:4 a5:2 f#5:6 | !> ( g5:4 g5:2 ) !mf d5:6' |
  !< e5:4 e5:2 ( g5:3 f#5:1 e5:2 ) | !f ( d5:3 e5:1 d5:2 ) !mf b4:6' | !< e5:4 e5:2 ( g5:3 f#5:1 e5:2 ) | !f ( d5:3 e5:1 d5:2 ) !mf b4:6' |
  !< a5:4 a5:2 ( c6:3 a5:1 f#5:2 ) | !ff ( g5:6 b5:6 ) | !f !> ( g5:3 d5:1 b4:2 ) ( d5:3 c5:1 a4:2 ) | !mp g4:12' |
violins: !p ( b4:3 c5:1 b4:2 ) g4:6 | !< ( b4:3 c5:1 b4:2 ) !mp g4:6 | c5:12 | b4:12 |
  c5:12 | ( b4:3 c5:1 b4:2 ) g4:6 | c5:4 c5:2 ( e5:3 d5:1 c5:2 ) | ( b4:3 c5:1 b4:2 ) g4:6 |
  !< ( e5:6 d5:6 ) | !mf ( b4:6 c5:6 ) | !> ( b4:4 g4:2 ) f#4:6 | !p ( e4:6 d4:6 ) |
violas: !p d4:12 | !< ( d4:6 !mp e4:6 ) | ( f#4:6 a4:6 ) | g4:12 |
  g4:12 | ( d4:6 e4:6 ) | g4:12 | ( g4:6 d4:6 ) |
  !< ( g4:6 a4:6 ) | !mf ( g4:6 e4:6 ) | !> d4:6 c4:6 | !p c4:6 b3:6 |
celli: !p ( g3:6 d3:6 ) | !< ( b2:6 !mp e3:6 ) | ( d3:6 a2:6 ) | ( b2:6 g2:6 ) |
  ( c3:6 e3:6 ) | ( b2:6 e3:6 ) | ( c3:6 a2:6 ) | ( b2:6 d3:6 ) |
  !< ( a2:6 d3:6 ) | !mf ( e3:6 c3:6 ) | !> d3:6 d3:3 d2:3 | !p g2:12 |
pluck: !mp g2:6 d2:6 | b1:6 e2:6 | d2:6 a1:6 | b1:6 g1:6 | c2:6 e2:6 | b1:6 e2:6 | c2:6 a1:6 | b1:6 d2:6 |
  a1:6 d2:6 | e2:6 c2:6 | d2:6 d2:6 | g1:12 |
guitar: !mp @G %lull | @G %lulh @Em7 %lulh | @D7a a:2 {3 2 1} {3 2 1} b:2 {3 2 1} {3 2 1} | @G/B %lulh @G b:2 {3 2 1} {3 2 1} |
  @C %lulh @C/E %lulh | @G/B %lulh @Em %lulh | @C %lulh @Am7 %lulh | @G/B %lulh @G/D %lulh |
  @Am7 %lulh @D7 %lulh | @Em %lulh @Cj %lulh | @G/D %lulh @D7 %lulh | @C/G b:2 {4 3 2} {4 3 2} @G b:2 3 {1 2} |

section three upm=250 lead=cello+flute slow=132-144:1.10
chords: G:12 G:12 D7:12 G:12 C:12 G:6 Em:6 Am7:12 G:12 Am7:6 D7:6 Em:6 Cmaj7:6 G:6 D7:6 Em:6 C:6
cello: !mp ( d4:3 e4:1 d4:2 ) b3:6' | !< ( d4:3 e4:1 d4:2 ) !mf b3:6' | a4:4 a4:2 f#4:6 | !> ( g4:4 g4:2 ) !mp d4:6' |
  !< e4:4 e4:2 ( g4:3 f#4:1 e4:2 ) | !mf ( d4:3 e4:1 d4:2 ) b3:6' | e4:4 e4:2 ( g4:3 f#4:1 e4:2 ) | ( d4:3 e4:1 d4:2 ) !mp b3:6' |
  r:48 |
celli: r:96 | !p !< ( a2:6 d3:6 ) | !mf ( e3:6 c3:6 ) | d3:6 !> ( d3:3 d2:3 ) | !p ( e2:6 !< c3:6 ) |
clarinet: r:48 | !p !< ( c5:6 e5:6 ) | !mp ( g5:6 e5:6 ) | ( c5:6 e5:3 f#5:3 ) | !> ( g5:6 !p d5:6 ) |
  r:48 |
violas: r:48 | !p g3:12 | g3:12 | g3:12 | g3:12 |
  !< ( g4:6 a4:6 ) | !mf ( g4:6 e4:6 ) | !> d4:6 c4:6 | !p ( b3:6 e4:6 ) |
bass: !p r:36 | !p g1:12 | c2:12 | ( b1:6 e2:6 ) | a1:12 | b1:12 |
  !< ( a1:6 d2:6 ) | !mf ( e2:6 c2:6 ) | d2:12 | !p ( e2:6 c2:6 ) |
flute: r:96 | !mf !< a5:4 a5:2 ( c6:3 a5:1 f#5:2 ) | !f ( g5:6 b5:6 ) | !> ( g5:3 d5:1 b4:2 ) ( d5:3 c5:1 a4:2 ) | !mp g4:12' |
violins: r:96 | !p !< ( e5:6 d5:6 ) | !mf ( b4:6 c5:6 ) | !> ( b4:4 g4:2 ) f#4:6 | !p g4:12 |
harp: !p g2:2 d3 g3 b3 d4 g4 | g2:2 d3 g3 b3 d4 b3 | d3:2 a3 c4 f#4 a4 c5 | g2:2 d3 g3 b3 g4 d4 |
  c3:2 g3 c4 e4 g4 c5 | b2:2 g3 d4 e3 b3 g4 | a2:2 e3 a3 c4 e4 g4 | g2:2 d3 g3 b3 d4 g4 |
  !mp a2:2 e3 c4 d3 a3 f#4 | e3:2 b3 g4 c3 g3 e4 | d3:2 g3 b3 d3 a3 c4 | !p e3:2 b3 g4 c3 g3 e4 |
guitar: !mp r:96 | @Am7 %half @D7 %half | @Em %half @Cj %half | @G/D %half @D7 %half | @Em %half @C %turn |
glock: r:96 | !p r:12 | g6:6 b6:6 | r:24 |

section last upm=234 from=96 lead=violin slow=18-48:1.75
chords: Am7:6 D7:6 G:6 Em:6 G:6 D7:6 C:6 G:6
violin: !p !< a5:4 a5:2 ( c6:3 a5:1 f#5:2 ) | !mp ( g5:6 b5:6 ) | !> ( g5:3 d5:1 b4:2 ) ( d5:3 c5:1 a4:2 ) | !p !> g4:12 !-26 |
violins: !pp ( e5:6 d5:6 ) | ( d5:6 e5:6 ) | b4:4 g4:2 f#4:6 | ( e4:6 !> d4:6 ) !-30 |
violas: !pp ( c5:6 a4:6 ) | ( b4:6 g4:6 ) | d4:6 c4:6 | ( c4:6 !> b3:6 ) !-30 |
celli: !p ( c4:3 b3:3 a3:6 ) | ( g3:6 e3:6 ) | d3:6 d3:3 d2:3 | !> g2:12 !-26 |
bass: !p ( a1:6 d2:6 ) | ( b1:6 e2:6 ) | d2:12 | !> g1:12 !-26 |
guitar: !p @Am7 %half @D7 %half | @G/B %half @Em %half | @G/D %half @D7 b:2 3 2 | @C/G b:2 4 3 @G ~{6 5 4 3 2 1}:6 |
harp: r:42 !p ~<g3 b3 d4 g4 b4 d5>:6 |
glock: r:36 | !pp r:6 g6:6 |
