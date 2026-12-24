# Auld Lang Syne for cello, violin, flute, clarinet, strings, guitar and harp: a slow song for
# midnight. Arrangement and harmony ours. A unit is an eighth, a bar four quarters, with an upbeat.
title: Auld Lang Syne
tune: auld-lang-syne.tune
bar: 8
beat: 2

shape G    3 2 0 0 0 3
shape G/B  x 2 0 0 3 3
shape G/D  x x 0 0 0 3
shape G7   3 2 0 0 0 1
shape G7/B x 2 0 0 0 1
shape D7   x x 0 2 1 2
shape Em   0 2 2 0 0 0
shape C    x 3 2 0 1 0
shape Am7  x 0 2 0 1 0
shape Am/C x 3 2 2 1 0
shape A7/C# x 4 2 0 2 0
shape B7   x 2 1 2 0 2
pat eight = b:1 3 2 3 1 3 2 3
pat four  = b:1 3 2 1
pat two   = b:1 {3 2}
pat h1 = @G %eight | @D7 %four b:1 {3 2} @G/B %two | @Em %four @G7 b:1 3 2 1 | @C %eight | @G/B %four @Em %four | @Am7 %four @D7 %two @G %two | @C %four @Am7 %two @D7 %two | @G b:1 3 2 3 1 3 @C %two |
pat h2 = @G/B %four @Em %four | @Am7 %four @D7 %two @Am/C %two | @G/B %four @G7 %four | @C b:1 3 2 3 1 3 @A7/C# %two | @G/D %four @Em %four | @Am7 %four @D7 %two @B7 %two | @Em %two @C %two @Am7 %two @D7 %two |

part cello    celli     gain=1    pan=0.12  depth=0.15 voice=1 lag=5
part violin   violin    gain=1    pan=-0.26 depth=0.12 voice=1 lag=5
part flute    flute     gain=-2   pan=0.06  depth=0.25 voice=1
part violins  violins   gain=-1   pan=-0.45 depth=0.45 voice=1
part clarinet clarinet  gain=-5   pan=0.16  depth=0.30 voice=2
part seconds  violins   gain=-8   pan=-0.18 depth=0.55 voice=2
part violas   violas    gain=-8.5   pan=0.26  depth=0.55 voice=3
part celli    celli     gain=-7.5   pan=0.42  depth=0.45 voice=4
part bass     bass      gain=-9   pan=0.14  depth=0.55 voice=4
part pluck    bass.pizz gain=-7   pan=0.12  depth=0.40 voice=4
part guitar   guitar    gain=-6.5   pan=0.22  depth=0.05
part harp     harp      gain=-9.5   pan=-0.50 depth=0.40
part glock    glock     gain=-8   pan=0.45  depth=0.75

section intro upm=152
chords: G:8 C:4 D7:2
guitar: !mf @G %eight | @C %four @D7 b:1 3 |
pluck: !mp g1:8 | c2:4 d2:2 |

section one upm=152 pickup=2 lead=cello+violin slow=122-128:1.12
chords: D7:2 G:8 D7:6 G:2 Em:4 G7:4 C:8 G:4 Em:4 Am7:4 D7:2 G:2 C:4 Am7:2 D7:2 G:6 C:2
  G:4 Em:4 Am7:4 D7:2 Am7:2 G:4 G7:4 C:6 A7:2 G:4 Em:4 Am7:4 D7:2 B7:2 Em:2 C:2 Am7:2 D7:2 G:6
cello: !mp d3:2 | g3:3 g3:1 ( g3:2 b3:2 ) | ( a3:3 g3:1 a3:2 ) b3:2 | !< g3:3 g3:1 ( b3:2 d4:2 ) | !mf e4:6' e4:2 | ( d4:3 b3:1 ) ( b3:2 g3:2 ) | ( a3:3 g3:1 a3:2 ) b3:2 | !> ( g3:3 e3:1 ) ( e3:2 d3:2 ) | !mp g3:6' r:2 |
  r:62 |
violin: r:64 !mf e5:2 | ( d5:3 b4:1 ) ( b4:2 g4:2 ) | !< ( a4:3 g4:1 a4:2 ) e5:2 | ( d5:3 b4:1 b4:2 ) d5:2 | !f e5:6' e5:2 | !> ( d5:3 b4:1 ) ( b4:2 g4:2 ) | !mf ( a4:3 g4:1 a4:2 ) b4:2 | !> ( g4:3 e4:1 ) ( e4:2 d4:2 ) | !mp g4:6' |
clarinet: r:66 | !p g4:4 e4:4 | ( e4:4 f#4:2 g4:2 ) | ( g4:4 f4:4 ) | ( e4:6 !mp g4:2 ) | ( g4:4 e4:4 ) | ( e4:4 f#4:2 ) f#4:2 | ( b3:2 c4:2 ) c4:4 | b3:6 |
celli: r:64 !p c3:2 | ( b2:4 e3:4 ) | c3:8 | ( b2:4 d3:2 b2:2 ) | ( c3:6 c#3:2 ) | ( d3:4 e3:4 ) | ( c3:6 b2:2 ) | ( e3:2 c3:2 ) ( a2:2 d3:2 ) | g2:6 |
pluck: !mp r:2 | g1:4 b1 | d2 c2:2 b1 | e2:4 d2:2 b1 | c2:4 g1 | b1 e2 | a1 d2:2 g1 | c2:4 a1:2 d2 | g1:6 c2:2 | b1:4 e2 | a1 d2:2 c2 | b1:4 d2:2 b1 | c2:6 c#2:2 | d2:4 e2 | a1 d2:2 d#2 | e2 c2 a1 d2 | g1:6 |
guitar: !mf @D7 b:1 3 | %h1 %h2 @G b:1 3 2 3 1 3 |

section two upm=156 pickup=2 lead=violins+violin slow=44-52:1.05,112-128:1.45
chords: D7:2 G:8 D7:6 G:2 Em:4 G7:4 C:8 G:4 Em:4 Am7:4 D7:2 G:2 C:4 Am7:2 D7:2 G:6 C:2
  G:4 Em:4 Am7:4 D7:2 Am7:2 G:4 G7:4 C:6 A7:2 G:4 Em:4 Am7:4 D7:2 B7:2 Em:2 C:2 Am7:2 D7:2 G:6
violins: !mf d4:2 | g4:3 g4:1 ( g4:2 b4:2 ) | ( a4:3 g4:1 a4:2 ) b4:2 | !< g4:3 g4:1 ( b4:2 d5:2 ) | !f e5:6' e5:2 | ( d5:3 b4:1 ) ( b4:2 g4:2 ) | ( a4:3 g4:1 a4:2 ) b4:2 | !> ( g4:3 e4:1 ) ( e4:2 d4:2 ) | !mf g4:6' r:2 |
  r:30 e5:2 | !f ( d5:3 b4:1 ) ( b4:2 g4:2 ) | !f ( a4:3 g4:1 a4:2 ) b4:2 | !> ( g4:3 e4:1 ) ( e4:2 d4:2 ) | !mf g4:6 |
violin: r:64 !mp e5:2 | ( d5:3 b4:1 ) ( b4:2 g4:2 ) | !< ( a4:3 g4:1 a4:2 ) e5:2 | !mf ( d5:3 b4:1 b4:2 ) d5:2 | !f e5:6' e5:2 | !f ( d5:3 b4:1 ) ( b4:2 g4:2 ) | !f ( a4:3 g4:1 a4:2 ) b4:2 | !> ( g4:3 e4:1 ) ( e4:2 d4:2 ) | !mf g4:6 |
flute: r:2 | !mp r:8 | r:6 ( d5:2 | e5:4 g5:4 ) | !mf ( g5:4 c6:4 ) | b5:4 !> ( b5:2 g5:2 ) | !mp ( e5:4 c5:2 ) d5:2 | ( c5:4 e5:2 f#5:2 ) | g5:6 r:2 | r:32 |
  !mf ( b5:4 g5:2 e5:2 ) | ( e5:4 d5:2 f#5:2 ) | !> ( e5:4 a5:2 f#5:2 ) | !mp g5:6 |
seconds: !mp r:2 | ( d4:6 g4:2 ) | ( f#4:6 g4:2 ) | !< ( e4:4 f4:4 ) | !mf ( e4:4 g4:4 ) | ( g4:4 e4:4 ) | ( e4:4 f#4:2 g4:2 ) | !> c4:4 c4:4 | !mp b3:6 g4:2 |
  !p ( g4:4 e4:4 ) | ( e4:4 f#4:2 g4:2 ) | !< ( g4:4 f4:4 ) | !mf ( e4:6 g4:2 ) | !f ( g4:4 e4:4 ) | ( e4:4 f#4:2 ) f#4:2 | !> ( b3:2 c4:2 ) c4:4 | !mp b3:6 |
violas: !mp r:2 | ( b3:6 d4:2 ) | ( a3:6 d4:2 ) | !< ( b3:4 d4:4 ) | !mf c4:8 | ( d4:4 b3:4 ) | ( c4:4 a3:2 g3:2 ) | !> g3:4 a3:4 | !mp g3:8 |
  !p ( d4:4 b3:4 ) | c4:8 | !< ( d4:4 g3:4 ) | !mf ( g3:6 a3:2 ) | !f b3:4 b3:4 | c4:6 a3:2 | !> g3:4 a3:4 | !mp g3:6 |
celli: !mf r:2 | ( g2:4 b2:4 ) | ( d3:4 c3:2 b2:2 ) | !< ( e3:4 d3:2 b2:2 ) | !f ( c3:4 g2:4 ) | ( b2:4 e3:4 ) | ( c3:6 b2:2 ) | !> c3:4 ( a2:2 d3:2 ) | !mp g2:6 c3:2 |
  !p ( b2:4 e3:4 ) | c3:8 | !< ( b2:4 d3:2 b2:2 ) | !mf ( c3:6 c#3:2 ) | !f ( d3:4 e3:4 ) | ( c3:6 b2:2 ) | !> ( e3:2 c3:2 ) ( a2:2 d3:2 ) | !mp g2:6 |
bass: !mf r:2 | ( g1:4 b1:4 ) | ( d2:4 c2:2 b1:2 ) | ( e2:4 d2:2 b1:2 ) | ( c2:4 g1:4 ) | ( b1:4 e2:4 ) | ( a1:4 d2:2 ) g1:2 | c2:4 ( a1:2 d2:2 ) | g1:6 r:2 |
  r:32 | !f ( d2:4 e2:4 ) | ( a1:4 d2:2 d#2:2 ) | !> ( e2:2 c2:2 ) ( a1:2 d2:2 ) | !mp g1:6 |
pluck: r:64 !mp c2:2 | b1:4 e2 | a1 d2:2 c2 | b1:4 d2:2 b1 | c2:6 c#2:2 | r:30 |
harp: !mf r:2 | ~<g2 d3 g3 b3 d4>:4 ~<b2 g3 d4>:4 | ~<d3 a3 c4 f#4>:6 <b2 g3 d4>:2 | ~<e3 b3 e4>:4 ~<d3 g3 b3 f4>:4 | ~<c3 g3 c4 e4>:4 ~<g2 e3 g3 c4>:4 | ~<b2 g3 d4>:4 ~<e3 b3 e4>:4 | ~<c3 a3 e4>:4 <d3 a3 c4>:2 <g2 d3 b3>:2 | ~<c3 g3 e4>:4 <a2 e3 c4>:2 <d3 a3 c4>:2 | ~<g2 d3 g3 b3>:6 c3:1 g3 |
  !mp b2:1 g3 b3 d4 e3 g3 b3 e4 | c3 a3 c4 e4 d3 a3 c3 a3 | b2 g3 b3 d4 d3 g3 b2 g3 | c3 g3 c4 e4 g4 e4 c#3 g3 |
  !f ~<d3 g3 b3 d4 g4>:4 ~<e3 b3 e4 g4>:4 | ~<c3 a3 e4>:4 <d3 a3 c4>:2 <d#3 a3 b3>:2 | !> <e3 b3>:2 <c3 g3 e4>:2 <a2 e3 c4>:2 <d3 a3 c4>:2 | !mp ~<g2 d3 g3 b3 d4 g4>:6 |
guitar: !mf @D7 b:1 3 | %h1 %h2 @G b:1 3 2 3 1 3 |

section farewell upm=140 pickup=2 slow=2-26:1.5
chords: G:2 C:4 Am7:2 D7:2 G:16
cello: !mp r:2 | ( g3:3 e3:1 ) ( e3:2 d3:2 ) | !p !> g3:16 !-24 |
violin: !mf !> -:2 !p | r:24 |
violins: !mf !> -:2 !p | r:8 | !pp !> g4:16 !-28 |
seconds: !mp !> -:2 !p | r:8 | !pp !> d4:16 !-28 |
violas: !mp !> -:2 !p | r:8 | !pp !> b3:16 !-28 |
celli: !mp !> -:2 !p | r:8 | !pp !> g2:16 !-28 |
flute: !mp !> -:2 !p | r:24 |
guitar: !mp @G r:2 | @C %four @Am7 %two @D7 %two | @G b:1 3 2 3 1 3 2 3 | ~{6 5 4 3 2 1}:8 |
# Midnight.
glock: r:10 | !mp d6:4 g6 | d6 g6 |
