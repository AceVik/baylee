# Greensleeves for flute, violin, two guitars, harp and strings, over the old ground the tune is
# built on; the voices above it are ours. A unit is a sixteenth, a bar six eighths, with an upbeat.
title: Greensleeves
tune: greensleeves.tune
bar: 12
beat: 6

shape Am   x 0 2 2 1 0
shape Am/G 3 x 2 2 1 0
shape C    x 3 2 0 1 0
shape G    3 2 0 0 0 3
shape G/B  x 2 0 0 3 3
shape F    x x 3 2 1 0
shape E    0 2 2 1 0 0
shape E7   0 2 0 1 0 0
shape E/G# 4 x 2 1 0 0
shape Dm   x x 0 2 3 1
pat lute = b:2 4 3 1 2 3
pat luth = b:2 4 3
pat high = b:2 3 2
pat gl1  = r:2 | @Am %luth @C %luth | @G/B %high @G b:2 4 3 | @F %high @Am %luth | @E/G# b:2 3 2 @E b:2 4 @Am 3 | @Am %lute | @G/B %high @G b:2 4 3 | @F %high @E7 b:2 3 2 | @Am %lute |
pat gl2  = @C %lute | @G/B %high @G b:2 4 3 | @F %high @Am %luth | @E/G# b:2 3 2 @E %luth | @C %lute | @G/B %high @G b:2 4 3 | @F %high @E7 b:2 3 2 |

part flute   flute     gain=1.5    pan=-0.05 depth=0.18 voice=1 lag=5
part violin  violin    gain=0.5    pan=-0.28 depth=0.12 voice=1 lag=5
part violins violins   gain=-4.5   pan=-0.45 depth=0.45 voice=1
part lute    guitar    gain=0    pan=-0.12 depth=0.05 voice=1
part seconds violins   gain=-9   pan=-0.20 depth=0.60 voice=2
part violas  violas    gain=-9   pan=0.26  depth=0.60 voice=3
part celli   celli     gain=-7   pan=0.42  depth=0.45 voice=4
part pluck   bass.pizz gain=-7   pan=0.12  depth=0.40 voice=4
part bass    bass      gain=-9   pan=0.14  depth=0.55 voice=4
part guitar  guitar    gain=-6   pan=0.24  depth=0.08
part harp    harp      gain=-7   pan=-0.50 depth=0.40
part tamb    tamb      gain=-11  pan=0.45  depth=0.75
part glock   glock     gain=-3  pan=0.45  depth=0.75

section intro upm=325
chords: Am:12 G:6 E7:4
guitar: !mf @Am %lute | @G/B %high @E7 b:2 3 |
pluck: !mp a1:12 | b1:6 e2:4 |

section one upm=325 pickup=2 lead=flute slow=182-192:1.15
chords: Am:2 Am:6 C:6 G:12 F:6 Am:6 E:10 Am:14 G:12 F:6 E7:6 Am:12 C:12 G:12 F:6 Am:6 E7:12 C:12 G:12 F:6 E7:6 Am:10
flute: !mp a4:2 | ( c5:4 d5:2 ) !< ( e5:3 f#5:1 e5:2 ) | !mf ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mp ( c5:4 a4:2 ) a4:3 g#4:1 a4:2 | ( b4:4 g#4:2 ) e4:4' a4:2 |
  ( c5:4 d5:2 ) !< ( e5:3 f#5:1 e5:2 ) | !mf ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mp ( c5:3 b4:1 a4:2 ) ( g#4:3 f#4:1 g#4:2 ) | a4:6 a4:6' |
  !< g5:6 !f ( g5:3 f#5:1 e5:2 ) | !mf ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mp ( c5:4 a4:2 ) a4:3 g#4:1 a4:2 | ( b4:4 g#4:2 ) e4:6' |
  !< g5:6 !f ( g5:3 f#5:1 e5:2 ) | !mf ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mp ( c5:3 b4:1 a4:2 ) ( g#4:3 f#4:1 g#4:2 ) | a4:6 a4:4' |
guitar: !mf %gl1 %gl2 @Am b:2 4 3 1 2 |
celli: r:98 | !p c3:12 | ( b2:6 d3:6 ) | ( f2:6 a2:6 ) | ( g#2:6 b2:6 ) | c3:12 | ( b2:6 d3:6 ) | ( f2:6 e2:6 ) | a2:10 |
violas: r:98 | !p ( e4:6 c4:6 ) | ( d4:6 b3:6 ) | ( a3:6 c4:6 ) | ( b3:6 g#3:6 ) | ( e4:6 c4:6 ) | ( d4:6 b3:6 ) | ( a3:6 b3:6 ) | a3:10 |

section two upm=335 pickup=2 lead=violin slow=178-192:1.2
chords: Am:2 Am:6 C:6 G:12 F:6 Am:6 E:10 Am:14 G:12 F:6 E7:6 Am:12 C:12 G:12 F:6 Am:6 E7:12 C:12 G:12 F:6 E7:6 Am:10
violin: !mf a4:2 | c5:4 d5:2 !< ( e5:3 f#5:1 e5:2 ) | !f ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mf ( c5:4 a4:2 ) a4:3 g#4:1 a4:2 | ( b4:4 g#4:2 ) e4:4' a4:2 |
  c5:4 d5:2 !< ( e5:3 f#5:1 e5:2 ) | !f ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mf ( c5:3 b4:1 a4:2 ) ( g#4:3 f#4:1 g#4:2 ) | a4:6 a4:6' |
  !< g/a5 g5:6 !ff ( g5:3 f#5:1 e5:2 ) | !f ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mf ( c5:4 a4:2 ) g/b4 a4:3 g#4:1 a4:2 | ( b4:4 g#4:2 ) e4:6' |
  !< g/a5 g5:6 !ff ( g5:3 f#5:1 e5:2 ) | !f ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mf ( c5:3 b4:1 a4:2 ) ( g#4:3 f#4:1 g#4:2 ) | a4:6 a4:4' |
seconds: !p r:2 | ( a4:6 g4:6 ) | g4:6 d4:6 | ( f4:6 e4:6 ) | ( e4:6 b3:4 c4:2 ) | c4:12 | d4:12 | ( c4:6 d4:6 ) | ( c4:6 e4:6 ) |
  !mp g4:12 | ( g4:6 d4:6 ) | ( f4:6 e4:6 ) | d4:12 | g4:12 | g4:6 d4:6 | ( f4:6 d4:6 ) | !p c4:10 |
violas: !p r:2 | ( e4:6 c4:6 ) | ( d4:6 b3:6 ) | ( a3:6 c4:6 ) | ( b3:6 g#3:4 a3:2 ) | a3:12 | b3:12 | ( a3:6 b3:6 ) | a3:12 |
  !mp ( e4:6 c4:6 ) | ( d4:6 b3:6 ) | ( a3:6 c4:6 ) | ( b3:6 g#3:6 ) | ( e4:6 c4:6 ) | ( d4:6 b3:6 ) | ( a3:6 b3:6 ) | !p a3:10 |
celli: !mp r:2 | ( a2:6 c3:6 ) | ( b2:6 d3:6 ) | ( f2:6 a2:6 ) | ( g#2:6 b2:4 a2:2 ) | ( a2:6 c3:6 ) | ( b2:6 d3:6 ) | ( f2:6 e2:6 ) | a2:6 ( a2:3 b2:3 ) |
  !mf c3:12 | ( b2:6 d3:6 ) | ( f2:6 a2:6 ) | ( g#2:6 b2:6 ) | c3:12 | ( b2:6 d3:6 ) | ( f2:6 e2:6 ) | !mp a2:10 |
pluck: !mf r:2 | a1:4 a1:2 c2:4 g1:2 | b1:4 d2:2 g1:4 b1:2 | f1:4 c2:2 a1:4 e2:2 | g#1:4 b1:2 e1:4 e1:2 | a1:4 e2:2 a1:4 c2:2 | b1:4 d2:2 g1:4 b1:2 | f1:4 c2:2 e1:4 e1:2 | a1:4 e2:2 a1:4 e2:2 |
  c2:4 g1:2 c2:4 e2:2 | b1:4 d2:2 g1:4 b1:2 | f1:4 c2:2 a1:4 e2:2 | g#1:4 b1:2 e1:4 b1:2 | c2:4 g1:2 c2:4 e2:2 | b1:4 d2:2 g1:4 b1:2 | f1:4 c2:2 e1:4 e1:2 | a1:4 e2:2 a1:4 |
guitar: !mf %gl1 %gl2 @Am b:2 4 3 1 2 |
tamb: !p r:98 | x7[ r:4 x:2 r:4 x:2 ] r:10 |

section three upm=318 pickup=2 lead=lute+violins+violin+flute slow=170-192:1.35
chords: Am:2 Am:6 C:6 G:12 F:6 Am:6 E:10 Am:14 G:12 F:6 E7:6 Am:12 C:12 G:12 F:6 Am:6 E7:12 C:12 G:12 F:6 E7:6 Am:10
# The two lutes alone, guitar and harp, then all.
lute: !mf a4:2 | c5:4 d5:2 !< e5:3 f#5:1 e5:2 | !f d5:4 b4:2 !> g4:3 a4:1 b4:2 | !mf c5:4 a4:2 a4:3 g#4:1 a4:2 | b4:4 g#4:2 e4:4 a4:2 |
  c5:4 d5:2 !< e5:3 f#5:1 e5:2 | !f d5:4 b4:2 !> g4:3 a4:1 b4:2 | !mf c5:3 b4:1 a4:2 g#4:3 f#4:1 g#4:2 | a4:6 a4:6 | r:94 |
harp: !p r:2 | a2:2 e3 a3 c3 g3 c4 | b2:2 g3 d4 g2 d3 g3 | f2:2 c3 a3 a2 e3 c4 | g#2:2 e3 b3 e2 b2 a3 | a2:2 e3 a3 c4 a3 e3 | b2:2 g3 d4 g2 d3 g3 | f2:2 c3 a3 e2 d3 g#3 | a2:2 e3 a3 c4 e4 a4 |
  !mf ~<c3 g3 c4 e4 g4>:6 r:6 | ~<b2 g3 d4>:6 ~<g2 d3 b3>:6 | ~<f3 c4 f4>:6 ~<a2 e3 c4>:6 | ~<g#2 e3 b3>:6 ~<e2 b2 g#3>:6 | ~<c3 g3 c4 e4 g4>:6 r:6 | ~<b2 g3 d4>:6 ~<g2 d3 b3>:6 | !mp ~<f3 a3 c4>:6 ~<e3 g#3 d4>:6 | ~<a2 e3 a3 c4>:10 |
violins: r:98 | !mf !< g5:6 !f ( g5:3 f#5:1 e5:2 ) | ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mf ( c5:4 a4:2 ) a4:3 g#4:1 a4:2 | ( b4:4 g#4:2 ) e4:6' |
  !< g5:6 !ff ( g5:3 f#5:1 e5:2 ) | !f ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mp ( c5:3 b4:1 a4:2 ) ( g#4:3 f#4:1 g#4:2 ) | !p a4:6 a4:4 |
violin: r:98 | !mf !< g5:6 !f ( g5:3 f#5:1 e5:2 ) | ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mf ( c5:4 a4:2 ) a4:3 g#4:1 a4:2 | ( b4:4 g#4:2 ) e4:6' |
  !< g5:6 !ff ( g5:3 f#5:1 e5:2 ) | !f ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mp ( c5:3 b4:1 a4:2 ) ( g#4:3 f#4:1 g#4:2 ) | !p a4:6 a4:4 |
flute: r:98 | !mf !< g5:6 !f ( g5:3 f#5:1 e5:2 ) | ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | !mf ( c5:4 a4:2 ) a4:3 g#4:1 a4:2 | ( b4:4 g#4:2 ) e4:6' |
  !< g5:6 !f ( g5:3 f#5:1 e5:2 ) | ( d5:4 b4:2 ) !> ( g4:3 a4:1 b4:2 ) | r:22 |
seconds: r:98 | !mf g4:12 | ( g4:6 d4:6 ) | ( f4:6 e4:6 ) | d4:12 | !f g4:12 | g4:6 d4:6 | !mp ( f4:6 d4:6 ) | !p c4:10 |
violas: !p r:98 | !mf ( e4:6 c4:6 ) | ( d4:6 b3:6 ) | ( a3:6 c4:6 ) | ( b3:6 g#3:6 ) | !f ( e4:6 c4:6 ) | ( d4:6 b3:6 ) | !mp ( a3:6 b3:6 ) | !p a3:10 |
celli: r:98 | !mf c3:12 | ( b2:6 d3:6 ) | ( f2:6 a2:6 ) | ( g#2:6 b2:6 ) | !f c3:12 | ( b2:6 d3:6 ) | !mp ( f2:6 e2:6 ) | !p a2:10 |
bass: r:98 | !mf c2:12 | b1:12 | ( f1:6 a1:6 ) | e1:12 | !f c2:12 | b1:12 | !mp ( f1:6 e1:6 ) | !p a1:10 |
guitar: !mf r:98 | %gl2 @Am b:2 4 3 1 2 |

section farewell upm=290 pickup=2 slow=2-26:1.7
chords: Am:2 F:6 E7:6 Dm:6 Am:12
flute: !p r:2 | ( c5:3 b4:1 a4:2 ) ( g#4:3 f#4:1 g#4:2 ) | !> a4:18 !-24 |
seconds: !p r:14 | !> ( f4:6 e4:12 ) !-26 |
violas: !p r:14 | !> ( d4:6 c4:12 ) !-26 |
celli: !p r:14 | !> a2:18 !-26 |
harp: r:2 | r:12 | r:6 !p ~<a3 c4 e4 a4 c5 e5>:12 |
guitar: !mp @Am r:2 | @F %high @E7 b:2 3 2 | @Dm %high @Am ~{5 4 3 2 1}:12 |
glock: r:20 !pp a6:12 |
