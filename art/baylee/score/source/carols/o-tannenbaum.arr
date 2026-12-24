# O Tannenbaum for guitar, clarinet, flute, oboe, violin, strings, harp and a few bells.
# Arrangement and harmony ours. A unit is a sixteenth, a bar three quarters; the tune begins on
# the upbeat.
title: O Tannenbaum
tune: o-tannenbaum.tune
bar: 12
beat: 4

shape D     x x 0 2 3 2
shape D/F#  2 x 0 2 3 2
shape D/A   x 0 0 2 3 2
shape Bm    x 2 4 4 3 2
shape Bm7   x 2 0 2 0 2
shape B7    x 2 1 2 0 2
shape Em7   0 2 2 0 3 0
shape Em/G  3 2 2 0 0 0
shape A7    x 0 2 0 2 0
shape A/C#  x 4 2 2 2 x
shape G     3 2 0 0 0 3
pat oom  = b:4 {3 2 1} {3 2 1}
pat oa   = a:4 {3 2 1} {3 2 1}
pat arp  = b:2 3 2 1 2 3
pat ii   = b:4 {3 2 1} @A7 {b 3 2 1}
pat vi   = @A7 {b 3 2 1}:4 @D b:4 {3 2 1}
pat via  = @A7 b:2 3 @D b:2 3 2 1
pat iia  = @Em7 b:2 3 2 1 @A7 b:2 2
pat wing = b:4 v:2 ^ v ^
pat iiw  = @Em7 b:4 v:2 ^ @A7 v:2 ^
pat viw  = @A7 v:4 @D b:4 v:2 ^

part clarinet clarinet  gain=0    pan=-0.15 depth=0.15 voice=1 lag=4
part flute    flute     gain=-1   pan=0.10  depth=0.25 voice=1 lag=4
part oboe     oboe      gain=1    pan=-0.05 depth=0.25 voice=1 lag=4
part violin   violin    gain=0    pan=-0.30 depth=0.15 voice=1 lag=4
part violins  violins   gain=-5   pan=-0.48 depth=0.50 voice=1
part seconds  violins   gain=-9   pan=-0.22 depth=0.60 voice=2
part violas   violas    gain=-10  pan=0.28  depth=0.60 voice=3
part celli    celli     gain=-8   pan=0.44  depth=0.45 voice=4
part pluck    bass.pizz gain=-6   pan=0.12  depth=0.40 voice=4
part guitar   guitar    gain=-7   pan=0.22  depth=0.05
part harp     harp      gain=-9   pan=-0.50 depth=0.45
part glock    glock     gain=-6   pan=0.45  depth=0.75
part triangle triangle  gain=-2   pan=0.50  depth=0.80
part sleigh   sleigh    gain=-9   pan=-0.55 depth=0.80

section intro upm=372
chords: D:12 G:12 Em7:8 A7:4 D:8
guitar: !mf @D %oom | @G %oom | %iia | @D b:2 3 {1 2}:4 |
pluck: !mp d2:12 | g1:12 | e2:8 a1:4 | d2:8 |
flute: !mp r:12 | r:4 ( b5:4 a5:2 g5:2 ) | ( f#5:2 g5:2 a5:2 b5:2 ) a5:2 g5:2 | f#5:8 |

section one upm=372 pickup=4 lead=clarinet+flute slow=180-192:1.08
chords: D:4 D:12 Bm:12 Em7:8 A7:4 A7:4 D:8 D:12 Bm7:12 Em7:8 A7:4 A7:4 D:8 D:4 G:8 Em7:12 A7:12 D:8 A7:4 D:12 Bm:12 Em7:8 A7:4 A7:4 D:4
clarinet: !mf a3:4 | d4:3 d4:1 ( d4:6 e4:2 ) | f#4:3 f#4:1 f#4:6 f#4:2 | ( e4:2 f#4:2 g4:4 ) c#4:4 | ( e4:4 d4:4' ) a3:4 |
  !< d4:3 d4:1 ( d4:6 e4:2 ) | !f f#4:3 f#4:1 f#4:6 f#4:2 | ( e4:2 f#4:2 !> g4:4 ) c#4:4 | !mf ( e4:4 d4:6 ) r:2 |
  !p ( a4:4 g4:8 ) | ( g4:6 b4:6 ) | ( c#5:6 a4:6 ) | a4:4 r:4 !mf a3:4 |
  !< d4:3 d4:1 ( d4:6 e4:2 ) | !f f#4:3 f#4:1 f#4:6 f#4:2 | ( e4:2 f#4:2 !> g4:4 ) c#4:4 | !mp ( e4:4 d4:4 ) |
flute: r:98 !mf a5:2 | ( a5:2 f#5:2 ) !< b5:6 a5:2 | !f ( a5:2 g5:2 ) g5:6 !> g5:2 | !mf ( g5:2 e5:2 ) !< a5:6 g5:2 | !f ( g5:2 f#5:2 ) !> f#5:4' !mp r:4 |
  r:44 |
celli: r:52 | !p f#3:12 | d3:12 | ( e3:8 g3:4 ) | ( g3:4 f#3:8 ) |
  !mp ( d3:4 b2:8 ) | e3:12 | ( e3:6 g3:6 ) | f#3:8 r:4 |
  !p ( a3:8 g3:4 ) | ( f#3:8 d3:4 ) | ( e3:8 g3:4 ) | ( g3:4 f#3:4 ) |
pluck: !mp r:4 | d2:12 | b1:12 | e2:8 a1:4 | a1:4 d2:8 | d2:8 c#2:4 | b1:12 | e2:8 a1:4 | a1:4 d2:8 |
  f#2:4 g2:8 | e2:12 | a1:8 c#2:4 | d2:8 c#2:4 | d2:12 | b1:8 d2:4 | e2:8 a1:4 | a1:4 d2:4 |
guitar: !mf @D r:4 | %oom | @Bm %oom | @Em7 %ii | %vi | @D %oom | @Bm7 %oom | @Em7 %ii | %vi |
  @D b:2 3 @G b:2 3 2 1 | @Em7 %arp | @A7 %arp | @D b:2 3 2 1 @A7 {b 3 2}:4 | @D %oom | @Bm %oom | @Em7 %ii | @A7 {b 3 2 1}:4 @D {b 3 2 1}:4 |

section two upm=384 pickup=4 lead=violins+violin+flute slow=176-192:1.18
chords: D:4 D:12 Bm7:12 Em7:8 A7:4 A7:4 D:8 Bm:8 A7:4 D:12 Em7:8 A7:4 A7:4 D:8 D:4 G:8 Em7:12 A7:12 D:8 A7:4 D:12 B7:12 Em7:8 A7:4 A7:4 D:4
violins: !mf a4:4 | d5:3 d5:1 ( d5:6 e5:2 ) | !< f#5:3 f#5:1 f#5:6 f#5:2 | !f ( e5:2 f#5:2 g5:4 ) !> c#5:4 | !mf ( e5:4 d5:4' ) a4:4 |
  d5:3 d5:1 ( d5:6 e5:2 ) | !< f#5:3 f#5:1 f#5:6 f#5:2 | !f ( e5:2 f#5:2 g5:4 ) !> c#5:4 | !mf ( e5:4 d5:6' ) r:2 |
  !p d5:12 | ( d5:6 b4:6 ) | c#5:12 | d5:8' !f a4:4 |
  d5:3 d5:1 ( d5:6 e5:2 ) | f#5:3 f#5:1 f#5:6 f#5:2 | ( e5:2 f#5:2 g5:4 ) !> c#5:4 | !mf ( e5:4 d5:4' ) |
violin: !mf a4:4 | d5:3 d5:1 ( d5:6 e5:2 ) | !< f#5:3 f#5:1 f#5:6 f#5:2 | !f ( e5:2 f#5:2 g5:4 ) !> c#5:4 | !mf ( e5:4 d5:4' ) a4:4 |
  d5:3 d5:1 ( d5:6 e5:2 ) | !< f#5:3 f#5:1 f#5:6 f#5:2 | !f ( e5:2 f#5:2 g5:4 ) !> c#5:4 | !mf ( e5:4 d5:6' ) r:2 |
  r:44 !f a4:4 |
  d5:3 d5:1 ( d5:6 e5:2 ) | f#5:3 f#5:1 f#5:6 f#5:2 | ( e5:2 f#5:2 g5:4 ) !> c#5:4 | !mf ( e5:4 d5:4' ) |
flute: r:98 !f a5:2 | ( a5:2 f#5:2 ) !< b5:6 a5:2 | !ff ( a5:2 g5:2 ) !> g5:6 g5:2 | !f ( g5:2 e5:2 ) !< a5:6 g5:2 | !ff ( g5:2 f#5:2 ) !> f#5:4' !mf r:4 |
  ( a5:6 b5:2 a5:4 ) | ( b5:8 a5:4 ) | ( g5:4 b5:4 a5:4 ) | !> a5:8 |
seconds: !mp r:4 | f#4:3 f#4:1 ( f#4:6 g4:2 ) | ( a4:8 b4:4 ) | ( g4:2 a4:2 b4:4 ) g4:4 | ( g4:4 f#4:8 ) |
  f#4:3 f#4:1 ( f#4:6 g4:2 ) | a4:12 | ( g4:2 a4:2 b4:4 ) g4:4 | ( g4:4 f#4:8 ) |
  r:48 |
  !mf f#4:3 f#4:1 ( f#4:6 g4:2 ) | ( a4:8 b4:4 ) | ( g4:2 a4:2 b4:4 ) g4:4 | ( g4:4 f#4:4 ) |
violas: !mp r:4 | a3:12 | d4:12 | b3:8 e4:4 | ( c#4:4 a3:8 ) | ( b3:8 a3:4 ) | d4:12 | b3:8 e4:4 | ( c#4:4 a3:8 ) |
  !p ( a4:4 g4:8 ) | g4:12 | ( e4:8 g4:4 ) | a4:8 r:4 |
  !mf d4:12 | d#4:12 | e4:8 e4:4 | ( c#4:4 a3:4 ) |
celli: !mp r:4 | ( d3:8 c#3:4 ) | ( b2:8 a2:4 ) | ( g2:8 a2:4 ) | a2:4 d3:8 | ( b2:8 c#3:4 ) | ( d3:4 e3:4 f#3:4 ) | ( g3:8 a3:4 ) | a2:4 d3:8 |
  !p ( f#3:4 g3:8 ) | e3:12 | a2:12 | d3:8 r:4 |
  !mf ( d3:8 c#3:4 ) | b2:12 | e3:8 a2:4 | a2:4 d3:4 |
pluck: !mf r:4 | d2:4 d2 c#2 | b1:4 f#2 a1 | g1:4 b1 a1 | a1:4 d2:8 | b1:4 f#2 c#2 | d2:4 e2 f#2 | g2:4 e2 a1 | a1:4 d2:8 |
  f#2:4 g2:8 | e2:12 | a1:8 e2:4 | d2:8 c#2:4 | d2:4 d2 c#2 | b1:4 f#2 b1 | e2:8 a1:4 | a1:4 d2:4 |
guitar: !mf @D r:4 | %wing | @Bm7 %wing | %iiw | %viw | @Bm b:4 v:2 ^ @A7 v:2 ^ | @D/F# %wing | %iiw | %viw |
  @D b:2 3 @G b:2 3 2 1 | @Em7 %arp | @A7 %arp | @D b:2 3 2 1 @A7 {b 3 2}:4 | @D %wing | @B7 %wing | %iiw | @A7 v:4 @D v:4 |
sleigh: !mp r:52 | r:48 | r:48 | x11[ x:4 ] |
triangle: !mp r:4 | x:48 | x:48 | r:48 | x:44 |

section winter upm=340 pickup=4 lead=oboe slow=78-96:1.12
chords: D:4 Bm:12 Gmaj7:12 Em7:8 F#7:4 F#7:4 Bm7:8 G:12 D:12 Em7:8 A7:4 A7:4 D:4
oboe: !mp a4:4 | d5:3 d5:1 ( d5:6 e5:2 ) | !< f#5:3 f#5:1 f#5:6 f#5:2 | !mf ( e5:2 f#5:2 g5:4 ) !> c#5:4 | !mp ( e5:4 d5:4' ) a4:4 |
  d5:3 d5:1 ( d5:6 e5:2 ) | !< f#5:3 f#5:1 f#5:6 f#5:2 | !mf ( e5:2 f#5:2 g5:4 ) !> c#5:4 | !mp ( e5:4 d5:4' ) |
clarinet: r:52 | !p b4:3 b4:1 ( b4:6 c#5:2 ) | d5:12 | ( b4:8 g4:4 ) | ( g4:4 f#4:4 ) |
violas: !p r:4 | d4:12 | d4:12 | ( d4:8 c#4:4 ) | ( a#3:4 b3:8 ) | b3:12 | a3:12 | ( b3:8 c#4:4 ) | ( c#4:4 a3:4 ) |
celli: !p r:4 | b2:12 | g2:12 | ( e2:8 f#2:4 ) | f#2:4 b2:8 | g2:12 | f#2:12 | ( g2:8 a2:4 ) | a2:4 d3:4 |
harp: !mp r:4 | b2:2 f#3 b3 d4 f#4 d4 | g2:2 d3 g3 b3 d4 b3 | e3:2 b3 d4 g4 f#3 c#4 | f#3:2 a#3 b2 f#3 b3 d4 |
  g2:2 d3 g3 b3 d4 b3 | f#2:2 d3 a3 d4 f#4 d4 | g2:2 e3 b3 d4 a2 e3 | a2:2 c#3 d3:2 a3 |
guitar: !mp r:52 | @G %arp | @D/F# %arp | @Em/G b:2 3 2 1 @A7 b:2 2 | @A7 b:2 3 @D b:2 3 |

section feast upm=384 pickup=4 from=96 lead=violins+violin+flute
chords: D:4 D:4 G:8 Em7:12 A7:12 D:8 A7:4 D:12 B7:12 Em7:8 A7:4 A7:4 Bm:4
flute: r:2 !mf a5:2 | ( a5:2 f#5:2 ) !< b5:6 a5:2 | !f ( a5:2 g5:2 ) g5:6 g5:2 | ( g5:2 e5:2 ) !< a5:6 g5:2 | !ff ( g5:2 f#5:2 ) f#5:4' r:4 |
  !f ( a5:6 b5:2 a5:4 ) | ( b5:4 c#6:2 d#6:2 a5:4 ) | ( g5:4 b5:4 a5:4 ) | a5:8 |
violin: r:2 !mp a5:2 | ( a5:2 f#5:2 ) !< b5:6 a5:2 | !mf ( a5:2 g5:2 ) g5:6 g5:2 | ( g5:2 e5:2 ) !< a5:6 g5:2 | !f ( g5:2 f#5:2 ) f#5:4' !ff a4:4 |
  d5:3 d5:1 ( d5:6 e5:2 ) | f#5:3 f#5:1 f#5:6 f#5:2 | ( e5:2 f#5:2 g5:4 ) c#5:4 | !> ( e5:4 !f d5:4 ) |
violins: r:4 | !mp !< d5:12 | !mf ( d5:6 b4:6 ) | !< c#5:12 | !f d5:8' !ff a4:4 |
  d5:3 d5:1 ( d5:6 e5:2 ) | f#5:3 f#5:1 f#5:6 f#5:2 | ( e5:2 f#5:2 g5:4 ) c#5:4 | !> ( e5:4 !f d5:4 ) |
seconds: r:52 | !f f#4:3 f#4:1 ( f#4:6 g4:2 ) | ( a4:8 b4:4 ) | ( g4:2 a4:2 b4:4 ) g4:4 | ( g4:4 f#4:4 ) |
violas: r:4 | !mp !< ( a4:4 g4:8 ) | !mf g4:12 | !< ( e4:8 g4:4 ) | !f a4:8 r:4 | !f d4:12 | d#4:12 | e4:8 e4:4 | ( c#4:4 d4:4 ) |
celli: r:4 | !mp !< ( f#3:4 g3:8 ) | !mf e3:12 | !< a2:12 | !f ( d3:8 c#3:4 ) | ( d3:8 c#3:4 ) | b2:12 | e3:8 a2:4 | ( a2:4 b2:4 ) |
pluck: !mf r:4 | f#2:4 g2:8 | e2:8 b1:4 | a1:8 e2:4 | !f d2:8 c#2:4 | d2:4 d2 c#2 | b1:4 f#2 b1 | e2:8 a1:4 | a1:4 b1:4 |
guitar: !mf @D r:4 | @D b:4 @G v:2 ^ v ^ | @Em7 %wing | @A7 %wing | @D v:4 v:2 ^ @A7 v:2 ^ | @D %wing | @B7 %wing | %iiw | @A7 v:4 @Bm v:4 |
clarinet: r:52 | !mf f#4:3 f#4:1 ( f#4:6 g4:2 ) | ( a4:8 b4:4 ) | ( g4:2 a4:2 b4:4 ) g4:4 | ( g4:4 f#4:4 ) |
sleigh: !mf r:4 | r:48 | x11[ x:4 ] |
glock: !mf r:52 | d6:4 a6 f#6 | d#6:4 f#6 a6 | g6:4 b6 a6 | r:8 |
triangle: !mf r:52 | X:44 |

section farewell upm=320 pickup=4 slow=4-40:1.6
chords: Bm:4 Em7:8 A7:4 A7:4 D:8 D:12
# The tune's last line once more, the deceptive chord before it held over the bar.
violin: !f !> -:4 !p | r:36 |
seconds: !f !> -:4 !p | r:36 |
clarinet: !mf !> -:4 | !mp ( b4:8 g4:4 ) | !p ( g4:4 !> f#4:8 ) | f#4:12 !-24 |
flute: !mp r:4 | ( e5:2 f#5:2 g5:4 ) !> c#5:4 | !p ( e5:4 !> d5:8 ) | -:12 !-26 |
violas: !mf !> -:4 | !p ( d4:8 c#4:4 ) | ( c#4:4 b3:4 !> a3:4 ) | -:12 !-26 |
celli: !mf !> -:4 | !p ( g2:8 a2:4 ) | a2:4 !> d3:8 | -:12 !-26 |
pluck: !mp r:4 | g1:8 a1:4 | a1:4 d2:8 | r:12 |
guitar: !mf @Bm {3 2 1}:4 | @Em/G b:2 3 2 1 @A7 b:2 2 | @A7 b:2 3 @D b:2 3 2 1 | !mp ~{4 3 2 1}:12 |
harp: r:28 | !p ~<d3 a3 d4 f#4 a4 d5>:12 |
glock: r:28 | !p r:4 a6:8 |
sleigh: r:28 | !p x:12 |
