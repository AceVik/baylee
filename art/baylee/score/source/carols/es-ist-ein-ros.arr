# Es ist ein Ros entsprungen for strings, guitar, oboe, flute and harp. Arrangement and harmony
# ours, not the setting of 1609 nor any later one. The tune has no steady bar: four units are a
# half note, and the lines are written one below the other.
title: Es ist ein Ros entsprungen
tune: es-ist-ein-ros.tune
bar: 4
beat: 2

shape G    3 2 0 0 0 3
shape G/B  x 2 0 0 3 3
shape Em7  0 2 2 0 3 0
shape Em   0 2 2 0 0 0
shape C    x 3 2 0 1 0
shape C/E  0 3 2 0 1 0
shape Am   x 0 2 2 1 0
shape D    x x 0 2 3 2
shape D/F# 2 x 0 2 3 2
shape D7   x x 0 2 1 2
shape Bm   x 2 4 4 3 2
shape A7   x 0 2 0 2 0
# The lute's part: chords drawn slowly in the first verse, running in the second.
pat r6   = b:1 3 2 1 2 3
pat r4   = b:1 3 2 3
pat r2   = b:1 3
pat draw = @G ~{b 3 2 1}:4 {3 2}:2 @Em7 {b 2}:2 @C/E {b 3 2}:2 @G/B {b 3 2}:4 {3 2}:2 @Em ~{b 3 2 1}:4 @Am ~{b 3 2 1}:4 @G/B {b 3 2}:2 @D ~{b 3 2 1}:4 @Em {b 3 2}:2 @C {b 3 2}:2 @D7 {b 3 2}:2 @G ~{b 4 3 2}:4
pat mid  = r:2 @G {b 3 2}:2 @D/F# {b 3 2}:2 @Bm {b 3 2}:2 @Em {b 3 2}:2 @A7 {b 3 2}:2 @D ~{b 3 2 1}:6
pat drawl = @G {b 3 2 1}:2 {3 2}:2 @Em7 {b 2}:2 @C/E {b 3 2}:2 @G/B {b 3 2}:4 {3 2}:2 @Em ~{b 3 2 1}:4 @Am ~{b 3 2 1}:4 @G/B {b 3 2}:2 @D ~{b 3 2 1}:4 @Em {b 3 2}:2 @C {b 3 2}:2 @D7 {b 3 2}:2
pat run  = @G %r6 @Em7 %r2 @C/E %r2 @G/B %r6 @Em %r4 @Am %r4 @G/B %r2 @D b:1 3 2 1 @Em %r2 @C %r2 @D7 b:1 2 @G %r4
pat runm = @G r:2 b:1 3 @D/F# %r2 @Bm %r2 @Em %r2 @A7 %r2 @D b:1 3 2 1 2 3
pat runl = @G %r4 @Em7 %r2 @C/E %r2 @G/B %r6 @Em %r4 @Am %r4 @G/B %r2 @D b:1 3 2 1 @Em %r2 @C %r2 @D7 b:1 2

part violin  violin   gain=1   pan=-0.25 depth=0.15 voice=1 lag=4
part violins violins  gain=0.5   pan=-0.42 depth=0.45 voice=1
part oboe    oboe     gain=1.5    pan=-0.08 depth=0.20 voice=1 lag=4
part flute   flute    gain=-6   pan=0.10  depth=0.35 voice=1.5
part seconds violins  gain=-8.5   pan=-0.18 depth=0.55 voice=2
part violas  violas   gain=-7.5   pan=0.22  depth=0.55 voice=3
part celli   celli    gain=-6.5   pan=0.42  depth=0.45 voice=4
part cello   celli    gain=-5   pan=0.35  depth=0.20 voice=4
part bass    bass     gain=-8   pan=0.14  depth=0.55 voice=4
part guitar  guitar   gain=-7.5   pan=0.20  depth=0.05
part harp    harp     gain=-9   pan=-0.52 depth=0.45

section consort upm=228 lead=violins slow=128-140:1.25
chords: G:6 Em7:2 C:2 G:6 Em:4 Am:4 G:2 D:4 Em:2 C:2 D7:2 G:4 G:6 Em7:2 C:2 G:6 Em:4 Am:4 G:2 D:4 Em:2 C:2 D7:2 G:4
  G:4 D:2 Bm:2 Em:2 A7:2 D:6 G:4 Em7:2 C:2 G:6 Em:4 Am:4 G:2 D:4 Em:2 C:2 D7:2 G:2 C:2 G:4
violins: !mp d5:4 d5:2 d5:2 ( e5:2 d5:2 ) d5:4 !< b4:4 !mf c5:4 ( b4:2 a4:4 ) !> g4:4 f#4:2 !mp g4:4' |
  !< d5:4 d5:2 d5:2 ( e5:2 d5:2 ) !mf d5:4 b4:4 c5:4 ( b4:2 a4:4 ) !> g4:4 f#4:2 !mp g4:4' |
  r:2 !p ( b4:2 a4:2 ) ( f#4:2 g4:2 ) e4:2 d4:4' r:2
  !mp !< d5:2 d5:2 d5:2 ( e5:2 d5:2 ) d5:4 !mf b4:4 c5:4 ( b4:2 a4:4 ) !> g4:4 f#4:2 !p g4:8' |
seconds: !mp x2[ b4:4 b4:2 ( b4:2 c5:2 b4:2 ) g4:4 g4:4 ( a4:4 g4:2 ) f#4:4 e4:4 d4:2 d4:4' ]
  r:2 !p ( g4:2 d4:4 ) e4:2 c#4:2 d4:4' r:2
  !mp b4:2 b4:2 ( b4:2 c5:2 b4:2 ) g4:4 g4:4 ( a4:4 g4:2 ) f#4:4 e4:4 d4:2 !p ( d4:2 e4:2 d4:4 ) |
violas: !mp x2[ d4:4 d4:2 ( e4:2 g4:4 ) ( d4:2 b3:6 ) ( e4:4 d4:2 ) d4:4 ( b3:2 c4:2 ) c4:2 b3:4' ]
  r:2 !p d4:2 a3:2 b3:2 b3:2 ( g3:2 f#3:4 ) r:2
  !mp d4:2 d4:2 ( e4:2 g4:4 ) ( d4:2 b3:6 ) ( e4:4 d4:2 ) d4:4 ( b3:2 c4:2 ) c4:2 !p ( b3:2 c4:2 b3:4 ) |
celli: !mp x2[ g3:4 g3:2 ( e3:4 b2:4 d3:2 ) e3:4 ( a2:4 b2:2 ) d3:4 ( e3:2 c3:2 ) d3:2 g2:4' ]
  r:2 !p ( g3:2 f#3:2 ) b2:2 e3:2 a2:2 d3:4' r:2
  !mp g3:2 g3:2 ( e3:4 b2:4 d3:2 ) e3:4 ( a2:4 b2:2 ) d3:4 ( e3:2 c3:2 ) d3:2 !p g2:8 |
guitar: !mp r:40 %draw %mid %drawl @G ~{b 3 2}:2 @C {b 3 2}:2 @G ~{b 4 3 2}:4 |

section rose upm=236 lead=oboe slow=130-140:1.12
chords: G:6 Em7:2 C:2 G:6 Em:4 Am:4 G:2 D:4 Em:2 C:2 D7:2 G:4 G:6 Em7:2 C:2 G:6 Em:4 Am:4 G:2 D:4 Em:2 C:2 D7:2 G:4
  G:4 D:2 Bm:2 Em:2 A7:2 D:6 G:4 Em7:2 C:2 G:6 Em:4 Am:4 G:2 D:4 Em:2 C:2 D7:2 G:8
oboe: !mp d5:4 d5:2 d5:2 ( e5:2 d5:2 ) d5:4 !< b4:4 !mf c5:4 ( b4:2 a4:4 ) !> g4:4 f#4:2 !mp g4:4' |
  !< d5:4 d5:2 d5:2 ( e5:2 d5:2 ) !mf d5:4 b4:4 c5:4 ( b4:2 a4:4 ) !> g4:4 f#4:2 !mp g4:4' |
  r:2 !mp ( b4:2 a4:2 ) ( f#4:2 g4:2 ) e4:2 d4:4' r:2
  !mf d5:2 d5:2 d5:2 ( e5:2 d5:2 ) d5:4 b4:4 c5:4 ( b4:2 a4:4 ) !> g4:4 f#4:2 !mp g4:8' |
cello: !p ( g3:2 a3:1 b3:1 ) ( g3:2 e3:1 d3:1 ) ( c3:2 b2:2 ) ( b2:1 c3:1 d3:2 ) !< ( e3:2 f#3:1 g3:1 ) !mp ( a3:2 g3:1 f#3:1 ) g3:2 !> ( f#3:2 d3:2 ) ( e3:2 c3:2 ) d3:2 !p g2:4' |
  ( g3:2 a3:1 b3:1 ) ( g3:2 e3:1 d3:1 ) ( c3:2 b2:2 ) ( b2:1 c3:1 d3:2 ) !< ( e3:2 f#3:1 g3:1 ) !mp ( a3:2 g3:1 f#3:1 ) g3:2 !> ( f#3:2 d3:2 ) ( e3:2 c3:2 ) d3:2 !p g2:4' |
  r:2 !p ( g3:2 f#3:2 ) b2:2 e3:2 a2:2 d3:4' r:2
  !mp ( g3:2 a3:1 b3:1 ) e3:2 ( c3:2 b2:2 ) ( b2:1 c3:1 d3:2 ) ( e3:2 f#3:1 g3:1 ) ( a3:2 g3:1 f#3:1 ) g3:2 !> ( f#3:2 d3:2 ) ( e3:2 c3:2 ) d3:2 !p g2:8 |
flute: r:40 | r:4 !p ( g5:6 b5:2 ) g5:4 !< ( g5:4 !mp e5:4 ) g5:2 !> ( a5:4 e5:4 ) ( a5:2 !p b5:4 ) |
  r:18 !mp ( b5:4 g5:4 b5:2 ) g5:4 ( g5:4 e5:4 ) g5:2 !> ( a5:4 e5:4 ) ( a5:2 !p g5:8 ) |
guitar: !mf %run %run %runm %runl @G %r4 b:1 3 2 {1 2} |

section all upm=236 lead=violins+violin slow=116-140:1.75
chords: G:6 Em7:2 C:2 G:6 Em:4 Am:4 G:2 D:4 Em:2 C:2 D7:2 G:4 G:6 Em7:2 C:2 G:6 Em:4 Am:4 G:2 D:4 Em:2 C:2 D7:2 G:4
  G:4 D:2 Bm:2 Em:2 A7:2 D:6 G:4 Em7:2 C:2 G:6 Em:4 Am:4 G:2 D:4 Em:2 C:2 D7:2 G:2 C:2 G:4
violins: !mf d5:4 d5:2 d5:2 ( e5:2 d5:2 ) d5:4 !< b4:4 !f c5:4 ( b4:2 a4:4 ) !> g4:4 f#4:2 !mf g4:4' |
  !< d5:4 d5:2 d5:2 ( e5:2 d5:2 ) !f d5:4 b4:4 c5:4 ( b4:2 a4:4 ) !> g4:4 f#4:2 !mf g4:4' |
  r:18 !mf !< d5:2 d5:2 d5:2 ( e5:2 d5:2 ) !f d5:4 b4:4 c5:4 ( b4:2 a4:4 ) !> g4:4 f#4:2 !p !> g4:8 !-26 |
violin: r:80 | r:2 !mp ( b4:2 a4:2 ) ( f#4:2 g4:2 ) e4:2 d4:4' r:2
  !mf !< d5:2 d5:2 d5:2 ( e5:2 d5:2 ) !f d5:4 b4:4 c5:4 ( b4:2 a4:4 ) !> g4:4 f#4:2 !p !> g4:8 !-26 |
flute: r:40 | !mf ( b5:4 g5:6 d6:2 ) b5:4 !< ( g5:4 !f e5:4 ) g5:2 !> ( a5:4 e5:4 ) ( a5:2 !mp b5:4 ) |
  r:18 !mf ( b5:4 g5:4 d6:2 ) b5:4 !f ( g5:4 e5:4 ) g5:2 !> ( a5:4 e5:4 ) ( a5:2 !p !> g5:8 ) !-26 |
seconds: !mf x2[ b4:4 b4:2 ( b4:2 c5:2 b4:2 ) g4:4 g4:4 ( a4:4 g4:2 ) f#4:4 e4:4 d4:2 d4:4' ]
  r:18 !mf b4:2 b4:2 ( b4:2 c5:2 b4:2 ) g4:4 g4:4 ( a4:4 g4:2 ) f#4:4 !> e4:4 d4:2 !p ( d4:2 e4:2 !> d4:4 ) !-26 |
violas: !mf x2[ d4:4 d4:2 ( e4:2 g4:4 ) ( d4:2 b3:6 ) ( e4:4 d4:2 ) d4:4 ( b3:2 c4:2 ) c4:2 b3:4' ]
  r:18 !mf d4:2 d4:2 ( e4:2 g4:4 ) ( d4:2 b3:6 ) ( e4:4 d4:2 ) d4:4 !> ( b3:2 c4:2 ) c4:2 !p ( b3:2 c4:2 !> b3:4 ) !-26 |
celli: !mf x2[ g3:4 g3:2 ( e3:4 b2:4 d3:2 ) e3:4 ( a2:4 b2:2 ) d3:4 ( e3:2 c3:2 ) d3:2 g2:4' ]
  r:2 !p ( g3:2 f#3:2 ) b2:2 e3:2 a2:2 d3:4' r:2
  !mf g3:2 g3:2 ( e3:4 b2:4 d3:2 ) e3:4 ( a2:4 b2:2 ) d3:4 !> ( e3:2 c3:2 ) d3:2 !p !> g2:8 !-26 |
bass: !mf x2[ g2:4 g2:2 ( e2:4 b1:4 d2:2 ) e2:4 ( a1:4 b1:2 ) d2:4 ( e2:2 c2:2 ) d2:2 g1:4' ]
  r:18 !mf g2:2 g2:2 ( e2:4 b1:4 d2:2 ) e2:4 ( a1:4 b1:2 ) d2:4 !> ( e2:2 c2:2 ) d2:2 !p !> g1:8 !-26 |
harp: !mf r:40 | ~<g2 d3 g3 b3 d4 g4>:6 <e3 g3 d4>:2 <e3 g3 c4>:2 ~<b2 g3 b3 d4>:6 ~<e3 g3 b3 e4>:4 ~<a2 e3 a3 c4>:4 <b2 g3 d4>:2 ~<d3 a3 d4 f#4>:4 <e3 b3>:2 <c3 g3 c4>:2 <d3 f#3 c4>:2 ~<g2 d3 g3 b3>:4 |
  r:2 !mp g3:1 b3 f#3 a3 d3 f#3 e3 g3 e3 g3 d3 f#3 a3 d4 a3 f#3
  !mf ~<g2 d3 g3 b3 d4 g4>:4 <e3 g3 d4>:2 <e3 g3 c4>:2 ~<b2 g3 b3 d4>:6 ~<e3 g3 b3 e4>:4 ~<a2 e3 a3 c4>:4 <b2 g3 d4>:2 !> ~<d3 a3 d4 f#4>:4 <e3 b3>:2 <c3 g3 c4>:2 <d3 f#3 c4>:2 !p r:4 ~<g3 b3 d4 g4>:4 |
guitar: !mf %run %run !mp %runm !mf %runl !p @G b:1 3 @C b 3 @G ~{6 5 4 3 2 1}:4 |
