# Deck the Halls for flute, violin, oboe, clarinet, strings, guitar, harp and bells, as a dance.
# Arrangement and harmony ours. A unit is an eighth, a bar four quarters.
title: Deck the Halls
tune: deck-the-halls.tune
bar: 8
beat: 2

shape D    x x 0 2 3 2
shape D/A  x 0 0 2 3 2
shape D/F# 2 x 0 2 3 2
shape D7   x x 0 2 1 2
shape Bm   x 2 4 4 3 2
shape Bm7  x 2 0 2 0 2
shape Em/G 3 2 2 0 3 0
shape A7s  x 0 2 0 3 0
shape A7   x 0 2 0 2 0
shape A    x 0 2 2 2 0
shape A/C# x 4 2 2 2 x
shape E7   0 2 0 1 0 0
shape G    3 2 0 0 0 3
shape G/B  x 2 0 0 3 3
# Bass and chord by turns; the same bars strummed for the last verse.
pat k   = b:2 {3 2 1}
pat ka  = a:2 {3 2 1}
pat s   = b:2 v:1 ^
pat sa  = a:2 v:1 ^
pat q   = {b 3 2}:2
pat a1  = @D %k %ka | @Bm %k @D %k | @Em/G %k @D/A %k | @A7s %q @A7 %q @D %k |
pat a2  = @D %k @D/F# %k | @Bm7 %k %ka | @Em/G %k @D/F# %k | @A7s %q @A7 %q @D %k |
pat a3  = @A7 %k %ka | @D %k {3 2 1}:2 @A7 %q | @D %k @Bm %k | @A/C# %q @E7 %q @A %k |
pat a4  = @D %k %ka | @Bm %k @D7 %k | @G/B %q @G %q @D/A %k | @D/A %q @A7 %q @D %k |
pat t1  = @D %s %sa | @Bm %s @D %s | @Em/G %s @D/A %s | @A7s v:2 @A7 v:2 @D %s |
pat t2  = @D %s @D/F# %s | @Bm7 %s %sa | @Em/G %s @D/F# %s | @A7s v:2 @A7 v:2 @D %s |
pat t3  = @A7 %s %sa | @D %s v:2 @A7 v:2 | @D %s @Bm %s | @A/C# %q @E7 v:2 @A %s |
pat t4  = @D %s %sa | @Bm %s @D7 %s | @G/B v:2 @G v:2 @D/A %s | @D/A v:2 @A7 v:2 @D %s |

part flute    flute        gain=1    pan=0.05  depth=0.18 voice=1 lag=4
part violin   violin       gain=0.5    pan=-0.28 depth=0.12 voice=1 lag=4
part violins  violins      gain=-3   pan=-0.45 depth=0.45 voice=1
part oboe     oboe         gain=1    pan=-0.10 depth=0.22 voice=1
part reed     clarinet     gain=1    pan=-0.04 depth=0.20 voice=1 lag=-36
part clarinet clarinet     gain=-6   pan=0.18  depth=0.30 voice=2
part seconds  violins      gain=-8   pan=-0.20 depth=0.55 voice=2
part violas   violas       gain=-9   pan=0.26  depth=0.55 voice=3
part celli    celli        gain=-7   pan=0.42  depth=0.45 voice=4
part pluck    bass.pizz    gain=-6   pan=0.12  depth=0.40 voice=4
part guitar   guitar       gain=-8   pan=0.22  depth=0.05
part harp     harp         gain=-7   pan=-0.45 depth=0.35
part glock    glock        gain=-6   pan=0.30  depth=0.45
part vlp      violins.pizz gain=-9   pan=-0.40 depth=0.50
part sleigh   sleigh       gain=-9   pan=-0.50 depth=0.80
part tamb     tamb         gain=-8  pan=0.45  depth=0.75
part triangle triangle     gain=-3   pan=0.55  depth=0.80

section intro upm=272
chords: D:8 A7sus4:2 A7:2 D:4
guitar: !f @D %k %ka | @A7s %q @A7 %q @D %k |
pluck: !mf d2:4 a1:4 | a1:4 d2:4 |

section one upm=272 lead=flute
chords: D:8 Bm:4 D:4 Em7:4 D:4 A7sus4:2 A7:2 D:4 D:8 Bm7:8 Em7:4 D:4 A7sus4:2 A7:2 D:4
  A7:8 D:6 A7:2 D:4 Bm:4 A:2 E7:2 A:4 D:8 Bm:4 D7:4 G:4 D:4 D:2 A7:2 D:4
flute: !mf ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | ( e5:1 f#5 g5 e5 ) f#5:3 e5:1 | d5:2 c#5 d5:4' | !f ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | ( e5:1 f#5 g5 e5 ) f#5:3 e5:1 | d5:2 c#5 d5:4' |
  !mf ( e5:3 f#5:1 ) g5:2 e5 | ( f#5:3 g5:1 ) a5:2 e5 | !< ( f#5:1 g#5 a5:2 ) ( b5:1 c#6 d6:2 ) | !f c#6:2 b5 a5:4' | ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | b5:1. b5. b5. b5. a5:3 g5:1 | f#5:2 e5 d5:4' |
clarinet: r:64 | !mp c#5:4 ( e5:2 c#5 ) | d5:4 ( f#5:2 c#5 ) | ( a4:2 d5 ) f#5:4 | ( a5:2 g#5 ) e5:4 | r:32 |
guitar: !f %a1 %a2 %a3 %a4
pluck: !mf d2:4 a1 | b1 d2 | g1 a1 | a1 d2 | d2 f#2 | b1 a1 | g1 f#1 | a1 d2 | a1 e2 | d2:6 c#2:2 | d2:4 b1 | c#2:2 e2 a1:4 | d2 a1 | b1 c2 | b1:2 g1 a1:4 | a1 d2 |
tamb: !p r:64 | x16[ r:2 x:2 ] |

section two upm=276 lead=violin+violins slow=120-128:1.06
chords: D:8 Bm:4 D:4 Em7:4 D:4 A7sus4:2 A7:2 D:4 D:8 Bm7:8 Em7:4 D:4 A7sus4:2 A7:2 D:4
  A7:8 D:6 A7:2 D:4 Bm:4 A:2 E7:2 A:4 D:8 Bm:4 D7:4 G:4 D:4 D:2 A7:2 D:4
violin: !mf ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | ( e5:1 f#5 g5 e5 ) f#5:3 e5:1 | d5:2 c#5 d5:4' | !f ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | ( e5:1 f#5 g5 e5 ) f#5:3 e5:1 | d5:2 c#5 d5:4' |
  !mf ( e5:3 f#5:1 ) g5:2 e5 | ( f#5:3 g5:1 ) a5:2 e5 | !< ( f#5:1 g#5 a5:2 ) ( b5:1 c#6 d6:2 ) | !f c#6:2 b5 a5:4' | ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | b5:1. b5. b5. b5. a5:3 g5:1 | f#5:2 e5 d5:4' |
violins: r:32 | !mf ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | ( e5:1 f#5 g5 e5 ) f#5:3 e5:1 | d5:2 c#5 d5:4' |
  r:32 | !mf ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | b5:1. b5. b5. b5. a5:3 g5:1 | f#5:2 e5 d5:4' |
seconds: !mp ( f#5:3 e5:1 ) d5:2 c#5 | b4 c#5 d5 a4 | b4:4 d5:3 b4:1 | a4:2 g4 f#4:4' | ( f#5:3 e5:1 ) d5:2 c#5 | b4 c#5 d5 a4 | b4:4 d5:3 b4:1 | a4:2 g4 f#4:4' |
  ( c#5:3 d5:1 ) e5:2 c#5 | ( d5:3 e5:1 ) f#5:2 c#5 | ( a4:2 d5 ) f#5:4 | ( a5:2 g#5 ) e5:4' | ( f#5:3 e5:1 ) d5:2 c#5 | b4 c#5 d5 a4 | d5:4 f#5:3 e5:1 | d5:2 c#5 a4:4' |
violas: !mp x4[ a4:2. ] | x4[ f#4:2. ] | g4:2. g4. f#4. f#4. | e4:2. e4. d4. f#4. | x4[ a4:2. ] | x4[ f#4:2. ] | g4:2. g4. a4. a4. | e4:2. e4. d4. f#4. |
  x4[ g4:2. ] | f#4:2. f#4. a4. g4. | f#4:2. f#4. b4. b4. | ( a4:2 b4 ) c#5:4 | x4[ a4:2. ] | f#4:2. f#4. a4. a4. | g4:2. g4. f#4. f#4. | f#4:2 g4 f#4:4 |
celli: !mp d3:4 a2 | b2 d3 | g2 a2 | a2 d2 | d3 f#3 | b2 a2 | g2 f#2 | a2 d3 | a2 e3 | d3:4 d3:2 c#3 | d3:4 b2 | c#3:2 e3 a2:4 | d3 a2 | b2 c3 | b2:2 g2 a2:4 | a2 d3 |
pluck: !mf d2:2 r a1 r | b1 r d2 r | g1 r a1 r | a1 r d2 r | d2 r f#2 r | b1 r a1 r | g1 r f#1 r | a1 r d2 r | a1 r e2 r | d2 r d2 c#2 | d2 r b1 r | c#2 e2 a1 r | d2 r a1 r | b1 r c2 r | b1 g1 a1 r | a1 r d2 r |
guitar: !mf %a1 %a2 %a3 %a4
tamb: !p x31[ r:2 x:2 ] r:4 |

section box upm=252 lead=reed+oboe+flute slow=112-128:1.15
chords: D:8 Bm:4 D:4 Em7:4 D:4 A7sus4:2 A7:2 D:4 D:8 Bm7:8 Em7:4 D:4 A7sus4:2 A7:2 D:4
  A7:8 D:6 A7:2 D:4 Bm:4 A:2 E7:2 A:4 D:8 Bm:4 D7:4 G:4 D:4 D:2 A7:2 D:4
# Three winds in turn over the harp, the bells only on the main beats.
reed: !mp ( a5:3 g5:1 f#5:2 e5 ) | ( d5 e5 f#5 ) d5 | ( e5:1 f#5 g5 e5 f#5:3 e5:1 ) | ( d5:2 c#5 ) d5:4' | ( a5:3 g5:1 f#5:2 e5 ) | ( d5 e5 f#5 ) d5 | ( e5:1 f#5 g5 e5 f#5:3 e5:1 ) | ( d5:2 c#5 ) d5:4' | r:64 |
glock: !mp a6:4 f#6 | d6 f#6 | g6 f#6 | r:4 d6 | a6 f#6 | d6 f#6 | g6 f#6 | r:4 d6 | r:64 |
harp: !mp d3:1 a3 d4 f#4 a3 d4 f#4 a4 | b2 f#3 b3 d4 d3 a3 d4 f#4 | g2 e3 b3 d4 a2 f#3 a3 d4 | a2 d4 c#4 g4 d3 a3 d4 f#4 | d3 a3 d4 f#4 f#3 a3 d4 f#4 | b2 f#3 b3 d4 a2 f#3 a3 d4 | g2 e3 b3 d4 f#2 d3 a3 d4 | a2 d4 c#4 g4 d3 a3 d4 f#4 |
  a2 e3 g3 c#4 e3 g3 c#4 e4 | d3 a3 d4 f#4 a3 d4 c#3 g3 | d3 a3 d4 f#4 b2 f#3 b3 d4 | c#3 a3 e3 g#3 a2 e3 a3 c#4 | d3 a3 d4 f#4 a3 d4 f#4 a4 | b2 f#3 b3 d4 c3 a3 d4 f#4 | b2 g3 g2 d3 a2 f#3 a3 d4 | a2 f#3 a2 g3 d3 a3 d4 f#4 |
vlp: !p r:32 | <f#4 d5>:4 <d4 a4> | <d4 b4> <d4 a4> | <e4 b4> <f#4 d5> | <e4 g4> <d4 f#4> | r:64 |
oboe: r:64 | !mf ( e5:3 f#5:1 g5:2 e5 ) | ( f#5:3 g5:1 a5:2 ) e5 | !< ( f#5:1 g#5 a5:2 ) ( b5:1 c#6 d6:2 ) | !mf ( c#6:2 b5 ) !> a5:4' | !p r:32 |
clarinet: r:64 | !p c#5:4 ( e5:2 c#5 ) | d5:4 ( f#5:2 c#5 ) | ( a4:2 d5 ) f#5:4 | ( a5:2 g#5 ) e5:4 | ( f#5:3 e5:1 d5:2 c#5 ) | b4:4 ( d5:2 a4 ) | d5:4 ( f#5:3 e5:1 ) | ( d5:2 c#5 ) a4:4 |
flute: r:96 | !mf ( a5:3 g5:1 f#5:2 e5 ) | ( d5 e5 f#5 ) d5 | b5:1 b5 b5 b5 ( a5:3 g5:1 ) | ( f#5:2 e5 ) d5:4' |
pluck: !p r:64 | a1:8 | d2:6 c#2:2 | d2:4 b1 | c#2:2 e2 a1:4 | d2:8 | b1:4 c2 | b1:2 g1 a1:4 | a1 d2 |
guitar: !mp r:64 | r:32 | %a4

section feast upm=284 lead=violins+violin+flute
chords: D:8 Bm:4 D:4 Em7:4 D:4 A7sus4:2 A7:2 D:4 D:8 Bm7:8 Em7:4 D:4 A7sus4:2 A7:2 D:4
  A7:8 D:6 A7:2 D:4 Bm:4 A:2 E7:2 A:4 D:8 Bm:4 D7:4 G:4 D:4 D:2 A7:2 D:4
violins: !mf ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | ( e5:1 f#5 g5 e5 ) f#5:3 e5:1 | d5:2 c#5 d5:4' | ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | ( e5:1 f#5 g5 e5 ) f#5:3 e5:1 | d5:2 c#5 d5:4' |
  !mf ( e5:3 f#5:1 ) g5:2 e5 | ( f#5:3 g5:1 ) a5:2 e5 | !< ( f#5:1 g#5 a5:2 ) ( b5:1 c#6 d6:2 ) | !ff c#6:2 b5 a5:4' | ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | b5:1. b5. b5. b5. a5:3 g5:1 | f#5:2 e5 d5:4' |
violin: !f ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | ( e5:1 f#5 g5 e5 ) f#5:3 e5:1 | d5:2 c#5 d5:4' | ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | ( e5:1 f#5 g5 e5 ) f#5:3 e5:1 | d5:2 c#5 d5:4' |
  !mf ( e5:3 f#5:1 ) g5:2 e5 | ( f#5:3 g5:1 ) a5:2 e5 | !< ( f#5:1 g#5 a5:2 ) ( b5:1 c#6 d6:2 ) | !ff c#6:2 b5 a5:4' | ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | b5:1. b5. b5. b5. a5:3 g5:1 | f#5:2 e5 d5:4' |
flute: r:32 | !f ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | ( e5:1 f#5 g5 e5 ) f#5:3 e5:1 | d5:2 c#5 d5:4' |
  !mf ( e5:3 f#5:1 ) g5:2 e5 | ( f#5:3 g5:1 ) a5:2 e5 | !< ( f#5:1 g#5 a5:2 ) ( b5:1 c#6 d6:2 ) | !ff c#6:2 b5 a5:4' | ( a5:3 g5:1 ) f#5:2 e5 | d5 e5 f#5 d5 | b5:1. b5. b5. b5. a5:3 g5:1 | f#5:2 e5 d5:4' |
clarinet: !f ( f#5:3 e5:1 ) d5:2 c#5 | b4 c#5 d5 a4 | b4:4 d5:3 b4:1 | a4:2 g4 f#4:4' | ( f#5:3 e5:1 ) d5:2 c#5 | b4 c#5 d5 a4 | b4:4 d5:3 b4:1 | a4:2 g4 f#4:4' |
  ( c#5:3 d5:1 ) e5:2 c#5 | ( d5:3 e5:1 ) f#5:2 c#5 | ( a4:2 d5 ) f#5:4 | ( a5:2 g#5 ) e5:4' | ( f#5:3 e5:1 ) d5:2 c#5 | b4 c#5 d5 a4 | d5:4 f#5:3 e5:1 | d5:2 c#5 a4:4' |
seconds: !f ( f#5:3 e5:1 ) d5:2 c#5 | b4 c#5 d5 a4 | b4:4 d5:3 b4:1 | a4:2 g4 f#4:4' | ( f#5:3 e5:1 ) d5:2 c#5 | b4 c#5 d5 a4 | b4:4 d5:3 b4:1 | a4:2 g4 f#4:4' |
  ( c#5:3 d5:1 ) e5:2 c#5 | ( d5:3 e5:1 ) f#5:2 c#5 | ( a4:2 d5 ) f#5:4 | ( a5:2 g#5 ) e5:4' | ( f#5:3 e5:1 ) d5:2 c#5 | b4 c#5 d5 a4 | d5:4 f#5:3 e5:1 | d5:2 c#5 a4:4' |
violas: !f x4[ a4:2. ] | x4[ f#4:2. ] | g4:2. g4. f#4. f#4. | e4:2. e4. d4. f#4. | x4[ a4:2. ] | x4[ f#4:2. ] | g4:2. g4. a4. a4. | e4:2. e4. d4. f#4. |
  x4[ g4:2. ] | f#4:2. f#4. a4. g4. | f#4:2. f#4. b4. b4. | ( a4:2 b4 ) c#5:4 | x4[ a4:2. ] | f#4:2. f#4. a4. a4. | g4:2. g4. f#4. f#4. | f#4:2 g4 f#4:4 |
celli: !f d3:2. d3. a2. a2. | b2. b2. d3. d3. | g2. g2. a2. a2. | a2. a2. d2:4 | d3:2. d3. f#3. f#3. | b2. b2. a2. a2. | g2. g2. f#2. f#2. | a2. a2. d3:4 | a2:2. a2. e3. e3. | d3. d3. d3. c#3. | d3. d3. b2. b2. | c#3 e3 a2:4 | d3:2. d3. a2. a2. | b2. b2. c3. c3. | b2 g2 a2:4 | a2 d3 |
pluck: !f d2:2 d2 a1 a1 | b1 b1 d2 d2 | g1 g1 a1 a1 | a1 a1 d2:4 | d2:2 d2 f#2 f#2 | b1 b1 a1 a1 | g1 g1 f#1 f#1 | a1 a1 d2:4 | a1:2 a1 e2 e2 | d2 d2 d2 c#2 | d2 d2 b1 b1 | c#2 e2 a1:4 | d2:2 d2 a1 a1 | b1 b1 c2 c2 | b1 g1 a1:4 | a1 d2 |
guitar: !f %t1 %t2 %t3 %t4
sleigh: !mf x64[ x:2 ] |
tamb: !mp x32[ r:2 x:2 ] |
glock: !mf r:88 | r:4 a6:4 | r:32 |
triangle: !mf X:32 | X:32 | X:32 | X:32 |

section farewell upm=272 slow=0-24:1.35
chords: G:4 D:4 D:2 A7:2 D:12
violin: !f b5:1. b5. b5. b5. ( a5:3 g5:1 ) | f#5:2 e5 !f !> d5:4 | -:8 !-12 |
violins: !f b5:1. b5. b5. b5. ( a5:3 g5:1 ) | f#5:2 e5 !f !> d5:4 | -:8 !-12 |
flute: !f b5:1. b5. b5. b5. ( a5:3 g5:1 ) | f#5:2 e5 !> f#5:4 | -:8 !-12 |
clarinet: !f d5:4 ( f#5:3 e5:1 ) | d5:2 c#5 !> a4:4 | -:8 !-12 |
seconds: !f d5:4 ( f#5:3 e5:1 ) | d5:2 c#5 !> a4:4 | -:8 !-12 |
violas: !f g4:2. g4. f#4. f#4. | f#4:2 g4 !> f#4:4 | -:8 !-12 |
celli: !f b2:2 g2 a2:4 | a2 !> d3:4 | -:8 !-12 |
pluck: !f b1:2 g1 a1:4 | a1 d2 | a1:4 d2 |
guitar: !f @G/B v:2 @G v:2 @D/A %s | @D/A v:2 @A7 v:2 @D b:2 v:1 ^ | v:8 |
harp: !f r:12 ~<d3 a3 d4 f#4 a4 d5 f#5>:12 |
glock: !mf r:12 d6:4 | a6:8 |
sleigh: !mf x8[ x:2 ] | X:8 |
triangle: !mf r:12 X:12 |
