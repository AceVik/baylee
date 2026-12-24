# God Rest Ye Merry, Gentlemen for oboe, violin, flute, clarinet, strings, guitar and tambourine:
# a brisk winter dance in E minor that ends in the major. Arrangement and harmony ours.
title: God Rest Ye Merry, Gentlemen
tune: god-rest-ye.tune
bar: 8
beat: 2

shape Em    0 2 2 0 0 0
shape Em/G  3 2 2 0 0 0
shape Em/B  x 2 2 0 0 0
shape D     x x 0 2 3 2
shape D/F#  2 x 0 2 3 2
shape D/A   x 0 0 2 3 2
shape C     x 3 2 0 1 0
shape G     3 2 0 0 0 3
shape G/B   x 2 0 0 3 3
shape G/D   x x 0 0 0 3
shape Am    x 0 2 2 1 0
shape Am/C  x 3 2 2 1 0
shape B7    x 2 1 2 0 2
shape F#h   2 x 2 2 1 x
shape E     0 2 2 1 0 0
pat c2  = b:1 {3 2}
pat c4  = b:1 {3 2} a {3 2}
pat g1  = @Em %c4 %c4
pat g2  = @Em %c2 @D %c2 @C %c2 @G/B %c2
pat g2b = @Em %c2 @D/F# %c2 @Em/G %c2 @G/B %c2
pat g3  = @C %c2 @D/A %c2 @Em/G %c2 @F#h %c2
pat g4  = @B7 %c4 %c2 @Em %c2
pat g8  = @B7 %c4 @Em %c4
pat g9  = @Am %c4 @Em %c2 @Am %c2
pat g10 = @G/B %c2 @C %c2 @G/D %c2 @D/F# %c2
pat g11 = @Em/G %c2 @C %c2 @D %c2 @G/B %c2
pat g12 = @Am/C %c2 @D %c2 @Em %c2 @D/F# %c2
pat g13 = @G %c4 @Am %c2 @Em/G %c2
pat g14 = @Em %c2 @Am/C %c2 @Em/B %c2 @B7 %c2
pat g15 = @C %c4 @Em/G %c2 @Em %c2
pat g16 = @Am/C %c2 @D %c2 @G/B %c2 @D/A %c2
pat g17 = @G %c2 @Am %c2 @G/B %c2 @C %c2

part oboe     oboe         gain=0    pan=-0.10 depth=0.15 voice=1 lag=4
part violin   violin       gain=1.5    pan=-0.28 depth=0.12 voice=1 lag=4
part violins  violins      gain=-3   pan=-0.45 depth=0.45 voice=1
part flute    flute        gain=-3   pan=0.12  depth=0.25 voice=1.2
part octave   flute        gain=-5   pan=0.12  depth=0.30 lag=4
part clarinet clarinet     gain=-5   pan=0.02  depth=0.30 voice=2
part violas   violas       gain=-6   pan=0.25  depth=0.55 voice=2
part celli    celli        gain=-5   pan=0.42  depth=0.45 voice=4
part vlp      violins.pizz gain=-9   pan=-0.45 depth=0.50
part vap      violas.pizz  gain=-10   pan=0.22  depth=0.50
part vcp      celli.pizz   gain=-7   pan=0.42  depth=0.40 voice=4
part pluck    bass.pizz    gain=-7   pan=0.12  depth=0.40 voice=4
part guitar   guitar       gain=-7.5   pan=0.20  depth=0.05
part harp     harp         gain=-9   pan=-0.50 depth=0.45
part tamb     tamb         gain=-15  pan=-0.35 depth=0.70

section intro upm=244
chords: Em:8 B7:4 Em:2
guitar: !mf %g1 | @B7 %c4 @Em b:1 {3 2} |
pluck: !mp e2:4 b1:2 e2:2 | b1:4 e2:2 |

section one upm=244 pickup=2 lead=oboe slow=142-152:1.08
chords: Em:2 Em:8 Em:2 D:2 C:2 G:2 C:2 D:2 Em:2 F#m7b5:2 B7:6 Em:2 Em:8 Em:2 D:2 C:2 G:2 C:2 D:2 Em:2 F#m7b5:2 B7:4 Em:4 Am:4 Em:2 Am:2 G:2 C:2 G:2 D:2 Em:2 C:2 D:2 G:2 Am:2 D:2 Em:2 D:2
  G:4 Am:2 Em:2 Em:2 Am:2 Em:2 B7:2 C:4 Em:4 Am:2 D:2 G:2 D:2 G:2 Am:2 G:2 C:2 Em:2 Am:2 Em:2 B7:2 Em:6
oboe: !mf e4:2 | e4 b4 ( b4 a4 ) | ( g4 f#4 ) e4 d4 | !< e4 f#4 g4 a4 | !f b4:6' !mf e4:2 | e4 b4 ( b4 a4 ) | ( g4 f#4 ) e4 d4 | !< e4 f#4 g4 a4 | !f b4:6' b4:2 |
  c5 a4 b4 c5 | d5 e5 !> ( b4 a4 ) | !mf g4 e4 f#4 g4 | !< a4:4 ( g4:2 a4 ) | !f b4:4 ( c5:2 b4 ) | b4 a4 g4 f#4 | !> e4:4 ( g4:1 f#4 e4:2 ) | !mf !< a4:4 ( g4:2 a4 ) |
  !f b4 c5 d5 e5 | !> b4 a4 g4 f#4 | !mf e4:6' |
clarinet: r:2 | r:96 | !mp g4:4 e4:2 e4:2 | e4 e4 e4 d#4 | e4:4 b3:4 | ( e4:2 f#4:2 ) d4 f#4 | g4 e4 g4 g4 | e4 e4 e4 d#4 | e4:6 |
pluck: !mp r:2 | e2:4 g2:2 b2 | e2 d2 c2 b1 | c2 a1 g1 f#1 | b1:4 a1:2 g1 | e1:4 g1:2 b1 | e2 d2 c2 b1 | c2 a1 g1 f#1 | b1:4 e2:2 g1 |
  a1 c2 e2 a1 | b1 c2 d2 f#1 | g1 c2 d2 b1 | c2 d2 e2 f#2 | g2:4 a2:2 g2 | e2 c2 b1 b1 | c2:4 g1:2 b1 | c2 d2 b1 a1 | g1 a1 b1 c2 | e2 c2 b1 b1 | e1:6 |
guitar: !mf r:2 | %g1 | %g2 | %g3 | %g4 | %g1 | %g2 | %g3 | %g8 | %g9 | %g10 | %g11 | %g12 | %g13 | %g14 | %g15 | %g16 | %g17 | %g14 | @Em %c4 b:1 {3 2} |

section two upm=250 pickup=2 lead=violin slow=142-152:1.08
chords: Em:2 Em:8 Em:2 D:2 C:2 G:2 C:2 D:2 Em:2 F#m7b5:2 B7:6 Em:2 Em:8 Em:2 D:2 C:2 G:2 C:2 D:2 Em:2 F#m7b5:2 B7:4 Em:4 Am:4 Em:2 Am:2 G:2 C:2 G:2 D:2 Em:2 C:2 D:2 G:2 Am:2 D:2 Em:2 D:2
  G:4 Am:2 Em:2 Em:2 Am:2 Em:2 B7:2 C:4 Em:4 Am:2 D:2 G:2 D:2 G:2 Am:2 G:2 C:2 Em:2 Am:2 Em:2 B7:2 Em:6
violin: !mp e4:2 | e4 b4 ( b4 a4 ) | ( g4 f#4 ) e4 d4 | !< e4 f#4 g4 a4 | !mf b4:6' !mp e4:2 | e4 b4 ( b4 a4 ) | ( g4 f#4 ) e4 d4 | !< e4 f#4 g4 a4 | !mf b4:6' b4:2 |
  g/d5 c5 a4 b4 c5 | !< d5 e5 ( b4 a4 ) | g4 e4 f#4 g4 | a4:4 ( g4:2 a4 ) | !f b4:4 ( c5:2 b4 ) | b4 a4 g4 f#4 | !> e4:4 ( g4:1 f#4 e4:2 ) | !mf !< a4:4 ( g4:2 a4 ) |
  !f b4 c5 d5 e5 | !> g/c5 b4 a4 g4 f#4 | !mf e4:6' |
vcp: !mf r:2 | e3:4 g2:2 b2 | e3 d3 c3 b2 | c3 a2 g2 f#2 | b2:4 a2:2 g2 | e2:4 g2:2 b2 | e3 d3 c3 b2 | c3 a2 g2 f#2 | b2:4 e3:2 g2 |
  a2 c3 e3 a2 | b2 c3 d3 f#2 | g2 c3 d3 b2 | c3 d3 e3 f#3 | g3:4 a3:2 g3 | e3 c3 b2 b2 | c3:4 g2:2 b2 | c3 d3 b2 a2 | g2 a2 b2 c3 | e3 c3 b2 b2 | e2:6 |
vap: !mf r:2 | x4[ r:1 <g3 b3> ] | r <g3 b3> r <f#3 a3> r <e3 g3> r <d3 g3> | r <e3 g3> r <f#3 d4> r <g3 b3> r <a3 c4> | x3[ r:1 <a3 d#4> ] r <g3 b3> |
  x4[ r:1 <g3 b3> ] | r <g3 b3> r <f#3 a3> r <e3 g3> r <d3 g3> | r <e3 g3> r <f#3 d4> r <g3 b3> r <a3 c4> | r <a3 d#4> r <a3 d#4> r <g3 b3> r <g3 b3> |
  r <e4 a3> r <e4 a3> r <e4 g3> r <e4 a3> | r <d4 g3> r <e4 g3> r <d4 g3> r <d4 a3> | r <b3 e3> r <c4 g3> r <a3 f#3> r <d4 g3> | r <e4 a3> r <f#4 a3> r <e4 b3> r <d4 a3> |
  r <g3 d4> r <g3 d4> r <c4 e4> r <b3 e4> | r <g3 b3> r <a3 e4> r <g3 e4> r <a3 d#4> | r <g3 e4> r <g3 e4> r <g3 b3> r <g3 b3> | r <c4 e4> r <a3 f#4> r <g3 d4> r <a3 f#4> |
  r <g3 d4> r <c4 e4> r <d4 g4> r <e4 g4> | r <g3 b3> r <a3 e4> r <g3 e4> r <a3 d#4> | r <g3 b3> r <g3 b3> <g3 e4>:2 |
flute: r:2 | r:96 | !mp ( b5:4 a5:2 e5:2 ) | ( g5 e5 ) ( e5 d#5 ) | e5:4 b5:4 | ( a5:2 f#5 ) ( g5 f#5 ) | ( b5 a5 ) ( d6 c6 ) | ( g5 e5 ) ( e5 d#5 ) | e5:6 |
guitar: !mp r:66 | %g9 | %g10 | %g11 | %g12 | !mf %g13 | %g14 | %g15 | %g16 | %g17 | %g14 | @Em %c4 b:1 {3 2} |
tamb: !p r:66 | r:2 x:2 r:2 x:2 | r:2 x r x | r:2 x r x | r:2 x r x | r:2 x r x | r:2 x r x | r:2 x r x | r:2 x r x | r:2 x r x | r:2 x r x | r:2 x r |

section three upm=250 pickup=2 lead=violins+violin slow=144-152:1.12
chords: Em:2 Em:8 Em:2 D:2 Em:2 G:2 C:2 D:2 Em:2 F#m7b5:2 B7:6 Em:2 Em:8 Em:2 D:2 Em:2 G:2 C:2 D:2 Em:2 F#m7b5:2 B7:4 Em:4 Am:4 Em:2 Am:2 G:2 C:2 G:2 D:2 Em:2 C:2 D:2 G:2 Am:2 D:2 Em:2 D:2
  G:4 Am:2 Em:2 Em:2 Am:2 Em:2 B7:2 C:4 Em:4 Am:2 D:2 G:2 D:2 G:2 Am:2 G:2 C:2 Em:2 Am:2 Em:2 B7:2 C:6
violins: !mf e4:2 | e4 b4 ( b4 a4 ) | ( g4 f#4 ) e4 d4 | !< e4 f#4 g4 a4 | !f b4:6' !mf e4:2 | e4 b4 ( b4 a4 ) | ( g4 f#4 ) e4 d4 | !< e4 f#4 g4 a4 | !f b4:6' b4:2 |
  c5 a4 b4 c5 | !< d5 e5 ( b4 a4 ) | g4 e4 f#4 g4 | a4:4 ( g4:2 a4 ) | !ff b4:4 ( c5:2 b4 ) | b4 a4 g4 f#4 | e4:4 ( g4:1 f#4 e4:2 ) | !f !< a4:4 ( g4:2 a4 ) |
  !ff b4 c5 d5 e5 | b4 a4 g4 f#4 | !f !> e4:6' |
violin: !mf e4:2 | e4 b4 ( b4 a4 ) | ( g4 f#4 ) e4 d4 | !< e4 f#4 g4 a4 | !f b4:6' !mf e4:2 | e4 b4 ( b4 a4 ) | ( g4 f#4 ) e4 d4 | !< e4 f#4 g4 a4 | !f b4:6' b4:2 |
  c5 a4 b4 c5 | !< d5 e5 ( b4 a4 ) | g4 e4 f#4 g4 | a4:4 ( g4:2 a4 ) | !ff b4:4 ( c5:2 b4 ) | b4 a4 g4 f#4 | e4:4 ( g4:1 f#4 e4:2 ) | !f !< a4:4 ( g4:2 a4 ) |
  !ff b4 c5 d5 e5 | b4 a4 g4 f#4 | !f !> e4:6' |
# The flute doubles the tune an octave up where it is quiet and leaves it in the refrain.
octave: !mp e5:2 | e5 b5 ( b5 a5 ) | ( g5 f#5 ) e5 d5 | !< e5 f#5 g5 a5 | !mf b5:6' !mp e5:2 | e5 b5 ( b5 a5 ) | ( g5 f#5 ) e5 d5 | !< e5 f#5 g5 a5 | !mf b5:6' b5:2 |
  c6 a5 b5 c6 | !< d6 e6 ( b5 a5 ) | g5 e5 f#5 g5 | a5:4 ( g5:2 a5 ) | r:54 |
flute: r:98 | !f ( b5:4 a5:2 e5:2 ) | ( g5 e5 ) ( e5 d#5 ) | e5:4 b5:4 | ( a5:2 f#5 ) ( g5 f#5 ) | ( b5 a5 ) ( d6 c6 ) | ( g5 e5 ) ( e5 d#5 ) | !> e5:6 |
violas: !mf r:2 | ( b3:2 e4:6 ) | b3:2 a3 b3 g3 | ( g3 a3 b3 c4 ) | ( d#4:4 b3:2 ) b3 | ( b3:2 e4:6 ) | b3:2 a3 b3 g3 | ( g3 a3 b3 c4 ) | !f ( d#4:4 e4:4 ) |
  e4:2 e4 g4 e4 | g4 g4 g4 f#4 | ( e4 c4 ) a3 d4 | ( e4 f#4 ) e4 d4 | g4:4 e4:2 e4 | e4 e4 b3 b3 | e4:4 b3:4 | ( e4:2 f#4:2 ) d4 f#4 | g4 e4 g4 g4 | e4 e4 b3 b3 | !> e4:6 |
celli: !mf r:2 | e3:4 g2:2 b2 | ( e3 f#3 ) g3 b2 | ( c3 a2 ) g2 f#2 | b2:4 ( a2:2 g2 ) | e2:4 g2:2 b2 | ( e3 f#3 ) g3 b2 | ( c3 a2 ) g2 f#2 | !f b2:4 ( e3:2 g2 ) |
  a2 c3 e3 a2 | b2 c3 d3 f#2 | g2 c3 d3 b2 | ( c3 d3 ) e3 f#3 | g3:4 ( a3:2 g3 ) | e3 c3 b2 b2 | c3:4 g2:2 b2 | c3 d3 b2 a2 | g2 a2 b2 c3 | e3 c3 b2 b2 | !> c3:6 |
pluck: !mf r:2 | e2:4 g1:2 b1 | e2 f#2 g2 b1 | c2 a1 g1 f#1 | b1:4 a1:2 g1 | e1:4 g1:2 b1 | e2 f#2 g2 b1 | c2 a1 g1 f#1 | b1:4 e2:2 g1 |
  a1 c2 e2 a1 | b1 c2 d2 f#1 | g1 c2 d2 b1 | c2 d2 e2 f#2 | g2:4 a2:2 g2 | e2 c2 b1 b1 | c2:4 g1:2 b1 | c2 d2 b1 a1 | g1 a1 b1 c2 | e2 c2 b1 b1 | c2:6 |
guitar: !mf r:2 | %g1 | %g2b | %g3 | %g4 | %g1 | %g2b | %g3 | %g8 | %g9 | %g10 | %g11 | %g12 | !f %g13 | %g14 | %g15 | %g16 | %g17 | %g14 | @C v:2 v:4 |
tamb: !mp r:2 | x18[ r:2 x r x ] | r:6 |

section farewell upm=196 pickup=2 slow=2-26:1.6
chords: C:2 G:2 Am:2 G:2 C:2 Em:2 Am:2 Em:2 B7:2 E:8
violin: !mp r:2 | !< ( b4:2 c5 d5 e5 ) | !mf !> ( b4 a4 ) ( g4 f#4 ) | !p !> e4:8 !-24 |
violins: !mf !> -:2 !p | r:24 |
clarinet: r:2 | !p ( g4:2 e4 g4 g4 ) | ( e4 e4 ) ( e4 d#4 ) | !> e4:8 !-24 |
violas: !mf !> -:2 | !p ( d4:2 c4 b3 e4 ) | g3 a3 ( b3 a3 ) | !> g#3:8 !-24 |
celli: !mf !> -:2 | !p ( g2:2 a2 b2 c3 ) | ( e3 c3 ) b2 b2 | !> e2:8 !-24 |
pluck: !mp r:2 | g1:2 a1 b1 c2 | e2 c2 b1 b1 | e1:8 |
guitar: !mp @C r:2 | %g17 | %g14 | @E ~{6 5 4 3 2 1}:8 |
harp: r:18 | !mp ~<e3 g#3 b3 e4 g#4 b4>:8 |
flute: !mf !> -:2 !p | r:24 |
