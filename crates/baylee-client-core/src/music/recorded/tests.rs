use super::super::Scene;
use super::super::desk::STINGER;
use super::super::track::{DUCK_FLOOR, SCENE_FADE};
use super::*;

/// Every file's playable length: the seconds in the brief's table (two
/// decimals), and the frames `ffmpeg -i <file> -f s16le` decodes from it
/// (libavcodec's own Opus decoder and Ogg demuxer, 18.11.2026), which is the
/// last granule position less the pre-skip.
///
/// The pieces the lobby's playlists were given since are no part of it: they
/// come and go, and [`every_piece_of_a_playlist_is_one`] says what each must be.
const LENGTHS: [(Track, f64, usize); 21] = [
    (Track::Title, 112.12, 5_381_643),
    (Track::Lobby, 174.90, 8_394_711),
    (Track::Combat, 174.61, 8_380_918),
    (Track::Tower, 154.47, 7_414_178),
    (Track::Adventure, 60.01, 2_880_000),
    (Track::Whisperwood, 60.01, 2_880_000),
    (Track::EchoVault, 60.01, 2_880_000),
    (Track::Meadow, 60.01, 2_880_000),
    (Track::Fen, 60.01, 2_880_000),
    (Track::Ridge, 60.01, 2_880_000),
    (Track::Capital, 60.01, 2_880_000),
    (Track::Harbor, 60.01, 2_880_000),
    (Track::Frost, 60.01, 2_880_000),
    (Track::Gorge, 60.01, 2_880_000),
    (Track::Bloom, 60.01, 2_880_000),
    (Track::Summit, 60.01, 2_880_000),
    (Track::Victory, 43.97, 2_110_443),
    (Track::Defeat, 61.24, 2_939_089),
    (Track::Draw, 19.92, 956_043),
    (Track::StingerCall, 6.11, 292_800),
    (Track::StingerEpic, 8.61, 412_800),
];

fn request(scene: Scene) -> ScoreRequest {
    ScoreRequest {
        scene,
        ..ScoreRequest::default()
    }
}

/// Renders `seconds` of the mixer under one request.
fn render(mixer: &mut Mixer, request: ScoreRequest, seconds: f32) -> Vec<[f32; 2]> {
    let mut out = vec![[0.0; 2]; (seconds * RATE as f32) as usize];
    mixer.render(request, &mut out);
    out
}

fn rms(frames: &[[f32; 2]]) -> f32 {
    let sum: f64 = frames
        .iter()
        .map(|f| f64::from(f[0]).powi(2) + f64::from(f[1]).powi(2))
        .sum();
    (sum / (2 * frames.len().max(1)) as f64).sqrt() as f32
}

/// Every embedded file parses, its index holds packets, and its playable
/// length is the one `ffmpeg` decodes, to the sample (within 1 ms of the
/// table's rounded seconds' own precision of 10 ms).
#[test]
fn every_embedded_file_parses() {
    for (track, seconds, frames) in LENGTHS {
        let stream = ogg::Stream::parse(track.bytes(), 2).expect("parses");
        assert!(stream.packets() > 0, "{track:?}");
        assert_eq!(stream.length, frames, "{track:?}");
        // The table's seconds are `ffprobe`'s, which count the 312-sample
        // (6.5 ms) pre-skip in; rounded to 10 ms, so within 5 ms + 1 ms.
        let length = (stream.length + stream.pre_skip) as f64 / f64::from(RATE);
        assert!(
            (length - seconds).abs() <= 0.005 + 0.001,
            "{track:?}: {length} s, the table says {seconds}"
        );
        assert!(
            (stream.gain - 1.0).abs() < 1e-6,
            "{track:?}: no header gain"
        );
    }
}

/// A piece of a playlist lasts long enough to be one, is levelled in its samples
/// and not by its header, and its file is there once.
#[test]
fn every_piece_of_a_playlist_is_one() {
    let mut files = std::collections::HashSet::new();
    for (at, track) in Track::ALL.iter().enumerate() {
        assert_eq!(*track as usize, at);
        assert!(files.insert(track.file()), "{track:?} is there twice");
    }
    for track in super::super::track::LISTS.into_iter().flatten() {
        let stream = track.stream();
        let seconds = stream.length as f64 / f64::from(RATE);
        assert!((60.0..240.0).contains(&seconds), "{track:?}: {seconds} s");
        assert!((stream.gain - 1.0).abs() < 1e-6, "{track:?}");
        let mut pcm = vec![0.0f32; ogg::MAX_FRAMES * 2];
        let packets = stream.packets();
        for part in [0..100, packets - 100..packets] {
            let mut decoder = OpusDecoder::new(RATE, 2).expect("a decoder");
            let mut peak = 0.0f32;
            for index in part {
                let packet = stream.packet(index).expect("indexed");
                let count = decoder
                    .decode_float(packet, &mut pcm, false)
                    .expect("decodes");
                assert_eq!(Some(count), ogg::duration(packet), "{track:?} {index}");
                peak = pcm[..count * 2].iter().fold(peak, |p, s| p.max(s.abs()));
            }
            assert!(peak.is_finite() && peak < 1.0, "{track:?}: {peak}");
        }
    }
}

/// Runs `check` for every item on a thread of its own: the files are minutes
/// long, and one after the other they outlast the whole rest of the suite.
fn each_at_once<T: Send>(items: impl IntoIterator<Item = T>, check: impl Fn(T) + Sync) {
    std::thread::scope(|scope| {
        for item in items {
            scope.spawn(|| check(item));
        }
    });
}

/// Packet by packet, straight through the decoder: every packet of the file.
fn decodes_whole(track: Track, frames: usize) {
    let mut pcm = vec![0.0f32; ogg::MAX_FRAMES * 2];
    let stream = track.stream();
    let mut decoder = OpusDecoder::new(RATE, 2).expect("a decoder");
    let mut decoded = 0usize;
    let mut peak = 0.0f32;
    for index in 0..stream.packets() {
        let packet = stream.packet(index).expect("indexed");
        let count = decoder
            .decode_float(packet, &mut pcm, false)
            .expect("decodes");
        assert_eq!(Some(count), ogg::duration(packet), "{track:?} {index}");
        let samples = &pcm[..count * 2];
        assert!(samples.iter().all(|s| s.is_finite()), "{track:?} {index}");
        peak = samples.iter().fold(peak, |peak, s| peak.max(s.abs()));
        decoded += count;
    }
    assert_eq!(decoded, stream.decoded, "{track:?}");
    assert!(frames <= decoded - stream.pre_skip, "{track:?}");
    assert!(
        decoded - stream.pre_skip - frames < 960,
        "{track:?}: only the last packet is trimmed"
    );
    // True peaks ≤ −2.4 dBFS were measured on the masters; decoded
    // sample peaks stay below full scale.
    assert!(peak > 0.05 && peak < 1.0, "{track:?}: peak {peak}");
}

/// The same for the playlists: half an hour of music, which takes a debug
/// build minutes. Their heads and tails, where one piece meets the next, are
/// decoded in every run ([`every_piece_of_a_playlist_is_one`]).
#[test]
#[ignore = "minutes long: run it when a piece of a playlist is new"]
fn every_piece_of_a_playlist_decodes_whole() {
    each_at_once(super::super::track::LISTS.concat(), |track| {
        decodes_whole(track, track.stream().length);
    });
}

/// Every packet of every file decodes, without a panic and to finite
/// samples, and a reel gives out exactly the playable length: pre-skip
/// dropped at the head and the last packet trimmed at the final granule.
/// (The shipped build aborts on a panic; this is the proof the shipped
/// bytes never cause one.)
#[test]
fn every_file_decodes_whole_and_finite() {
    each_at_once(LENGTHS, |(track, _, frames)| decodes_whole(track, frames));
    // A reel gives out exactly the playable length: pre-skip dropped at
    // the head, the last packet trimmed at the final granule (the short
    // files; the long ones run the same code for longer).
    for track in [Track::Draw, Track::StingerCall, Track::StingerEpic] {
        let mut reel = Reel::new();
        reel.start(track, 1, None);
        let count = std::iter::from_fn(|| reel.next()).count();
        assert_eq!(count, track.stream().length, "{track:?}");
        assert_eq!(reel.packet, track.stream().packets(), "{track:?}");
    }
}

/// The decode matches `ffmpeg`'s own (libavcodec's Opus decoder) sample for
/// sample at lag 0: a one-off check of the pre-skip and the trimming, run by
/// hand with a dump made by
/// `ffmpeg -i art/baylee/score/out/<file>.opus -f f32le -ac 2 -ar 48000 <dump>`:
/// `BAYLEE_OPUS_DUMP=<dump> BAYLEE_OPUS_TRACK=title cargo nextest run -p
/// baylee-client-core --run-ignored only decodes_as_ffmpeg_does --no-capture`.
#[test]
#[ignore = "needs an ffmpeg dump; run by hand"]
fn decodes_as_ffmpeg_does() {
    let (Ok(dump), Ok(name)) = (
        std::env::var("BAYLEE_OPUS_DUMP"),
        std::env::var("BAYLEE_OPUS_TRACK"),
    ) else {
        return;
    };
    let track = match name.as_str() {
        "title" => Track::Title,
        "stinger_call" => Track::StingerCall,
        "stinger_epic" => Track::StingerEpic,
        "draw" => Track::Draw,
        _ => panic!("unknown track {name}"),
    };
    let bytes = std::fs::read(dump).expect("the dump");
    let theirs: Vec<f32> = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect();
    let mut reel = Reel::new();
    reel.start(track, 1, None);
    let ours: Vec<f32> = std::iter::from_fn(|| reel.next()).flatten().collect();
    assert_eq!(ours.len(), theirs.len(), "same length");
    let difference = |lag: usize| {
        let pairs = ours.len() - lag * 2;
        let (sum, power) = (0..pairs).fold((0.0f64, 0.0f64), |(sum, power), i| {
            let d = f64::from(ours[i + lag * 2] - theirs[i]);
            (sum + d * d, power + f64::from(theirs[i]).powi(2))
        });
        10.0 * (sum / power).log10()
    };
    let at_zero = difference(0);
    println!(
        "{name}: difference at lag 0 {at_zero:.1} dB, at lag 1 {:.1} dB, at lag 312 {:.1} dB",
        difference(1),
        difference(312)
    );
    assert!(at_zero < -60.0, "{at_zero} dB");
    assert!(at_zero < difference(1) && at_zero < difference(312));
}

/// The title's first and last second carry music: finite and not silent.
#[test]
fn the_title_sounds_at_both_ends() {
    let mut reel = Reel::new();
    reel.start(Track::Title, 1, None);
    let all: Vec<[f32; 2]> = std::iter::from_fn(|| reel.next()).collect();
    let second = RATE as usize;
    let head = rms(&all[..second]);
    let tail = rms(&all[all.len() - second..]);
    assert!(head > 1e-3, "head {head}");
    assert!(tail > 1e-4, "tail {tail}");
}

/// A reel restarted from the head (decoder reset, packet 0, pre-skip again)
/// gives out exactly what a fresh reel does: a loop's second pass is the
/// first one's twin.
#[test]
fn a_restarted_voice_repeats_itself_exactly() {
    let mut fresh = Reel::new();
    fresh.start(Track::StingerCall, 1, None);
    let first: Vec<[f32; 2]> = std::iter::from_fn(|| fresh.next()).take(48_000).collect();
    let mut again = Reel::new();
    again.start(Track::Lobby, 1, None);
    for _ in 0..30_000 {
        again.next();
    }
    again.start(Track::StingerCall, 1, None);
    let second: Vec<[f32; 2]> = std::iter::from_fn(|| again.next()).take(48_000).collect();
    assert_eq!(first, second);
}

/// A malformed or truncated buffer is an error, never a panic: cut at every
/// length through the headers and at many through the body, and with single
/// bytes flipped.
#[test]
fn a_malformed_buffer_is_an_error() {
    let bytes = Track::StingerCall.bytes();
    assert!(ogg::Stream::parse(&[], 2).is_err());
    assert!(ogg::Stream::parse(b"OggS", 2).is_err());
    assert!(ogg::Stream::parse(&[0u8; 4096], 2).is_err());
    let whole = ogg::Stream::parse(bytes, 2).expect("parses").length;
    for cut in (0..600).chain((600..bytes.len()).step_by(97)) {
        // Cut inside a page: an error. Cut exactly between two pages: a
        // shorter stream that is still a valid one, never the whole.
        match ogg::Stream::parse(&bytes[..cut], 2) {
            Err(_) => {}
            Ok(stream) => assert!(stream.length < whole, "cut at {cut}"),
        }
    }
    let mut checksums = 0;
    for at in (0..bytes.len()).step_by(101) {
        let mut broken = bytes.to_vec();
        broken[at] ^= 0x5A;
        let error = ogg::Stream::parse(&broken, 2).expect_err("a flipped byte");
        checksums += usize::from(error == ogg::Malformed::Checksum);
    }
    assert!(checksums > 0, "the page checksum is what catches most");
    // A packet whose TOC claims more than 120 ms is refused.
    assert_eq!(ogg::duration(&[0b0000_0011, 0x3F]), None);
    assert_eq!(ogg::duration(&[0b1111_1000]), Some(960));
    assert_eq!(ogg::duration(&[]), None);
}

/// A looping bed keeps playing across its wrap: its head starts under its
/// own tail, no stretch of silence, and no sample steps further than the
/// music itself does.
#[test]
fn a_looping_bed_wraps_without_a_gap_or_a_step() {
    let beds = std::iter::once((Scene::FrontDoor, Track::Title)).chain(REGIONS);
    each_at_once(beds, |(scene, track)| assert_loop(scene, track));
}

const REGIONS: [(Scene, Track); 12] = [
    (Scene::Adventure, Track::Adventure),
    (Scene::Whisperwood, Track::Whisperwood),
    (Scene::EchoVault, Track::EchoVault),
    (Scene::Meadow, Track::Meadow),
    (Scene::Capital, Track::Capital),
    (Scene::Harbor, Track::Harbor),
    (Scene::Fen, Track::Fen),
    (Scene::Ridge, Track::Ridge),
    (Scene::Frost, Track::Frost),
    (Scene::Gorge, Track::Gorge),
    (Scene::Bloom, Track::Bloom),
    (Scene::Summit, Track::Summit),
];

#[test]
fn each_border_crossfades_into_the_next_regional_bed() {
    let mut heard = Vec::new();
    let mut mixer = Mixer::new();
    let mut previous = Track::Lobby;
    render(&mut mixer, request(Scene::Lobby), SCENE_FADE + 0.1);
    for (scene, track) in REGIONS {
        assert!(
            !heard.contains(&track.bytes()),
            "{scene:?} reuses a recording"
        );
        heard.push(track.bytes());
        let next = ScoreRequest::unpack(request(scene).pack());
        assert_eq!(next, request(scene));
        assert_eq!(Track::pieces(next.scene), [track]);
        let playing = |mixer: &Mixer, track| {
            mixer.desk.voices[..STINGER]
                .iter()
                .any(|bed| bed.track == Some(track))
        };
        render(&mut mixer, next, SCENE_FADE * 0.5);
        assert!(
            playing(&mixer, previous) && playing(&mixer, track),
            "{scene:?}"
        );
        let settled = render(&mut mixer, next, SCENE_FADE * 0.75);
        assert!(
            !playing(&mixer, previous) && playing(&mixer, track),
            "{scene:?}"
        );
        assert!(rms(&settled) > 1e-4, "{scene:?} starts silent");
        previous = track;
    }
}

fn assert_loop(scene: Scene, track: Track) {
    let length = track.stream().length as f32 / RATE as f32;
    let mut mixer = Mixer::new();
    // Begin measuring before the overlap, then through the wrap.
    let before = render(&mut mixer, request(scene), length - 12.0);
    let largest_step = |frames: &[[f32; 2]]| {
        frames
            .windows(2)
            .map(|w| (w[1][0] - w[0][0]).abs().max((w[1][1] - w[0][1]).abs()))
            .fold(0.0f32, f32::max)
    };
    let music_step = largest_step(&before[RATE as usize * 2..]);
    let wrap = render(&mut mixer, request(scene), 20.0);
    assert!(
        mixer.desk.voices[..STINGER]
            .iter()
            .filter(|bed| bed.track == Some(track))
            .count()
            >= 1,
        "the bed still plays after its own length"
    );
    let step = largest_step(&wrap);
    assert!(
        step <= music_step * 1.5 + 1e-3,
        "the wrap steps {step}, the music itself {music_step}"
    );
    // No 50-ms window across the wrap falls silent.
    for (k, window) in wrap.chunks(2400).enumerate() {
        assert!(rms(window) > 1e-4, "silent window {k} at the wrap");
    }
}

/// A scene change cross-fades with equal power: while the old bed fades
/// out and the new one in, the sum of their envelopes' squares stays 1.
#[test]
fn a_scene_change_keeps_the_power() {
    let mut mixer = Mixer::new();
    render(&mut mixer, request(Scene::Lobby), 3.0);
    let mut worst = 0.0f32;
    let mut both = false;
    for _ in 0..(1.4 * RATE as f32 / 256.0) as usize {
        render(&mut mixer, request(Scene::Table), 256.0 / RATE as f32);
        let power: f32 = mixer.desk.voices[..STINGER]
            .iter()
            .filter(|bed| !bed.free())
            .map(|bed| bed.amplitude().powi(2))
            .sum();
        both |= mixer.desk.voices[..STINGER].iter().all(|bed| !bed.free());
        worst = worst.max((power - 1.0).abs());
    }
    assert!(both, "the two beds overlapped");
    assert!(worst < 0.02, "the envelopes' power strayed by {worst}");
    assert!(
        mixer.desk.voices[..STINGER]
            .iter()
            .any(|bed| bed.track == Some(Track::Combat))
    );
    assert!(
        mixer.desk.voices[..STINGER]
            .iter()
            .all(|bed| bed.track != Some(Track::Lobby))
    );
}

/// Back to a scene whose bed is still fading out: it fades back up from
/// where it stands and where it is in the music, never restarts.
#[test]
fn a_bed_still_fading_comes_back_where_it_stood() {
    let mut mixer = Mixer::new();
    render(&mut mixer, request(Scene::Lobby), 5.0);
    render(&mut mixer, request(Scene::Table), 0.5);
    let lobby = mixer.desk.voices[..STINGER]
        .iter()
        .position(|bed| bed.track == Some(Track::Lobby))
        .expect("still fading");
    let (played, level) = (mixer.reels[lobby].played, mixer.desk.voices[lobby].level);
    assert!(level > 0.0 && level < 1.0);
    render(&mut mixer, request(Scene::Lobby), 0.1);
    assert_eq!(mixer.desk.voices[lobby].track, Some(Track::Lobby));
    assert!(
        mixer.reels[lobby].played > played,
        "not restarted from its head"
    );
    assert!(
        mixer.desk.voices[lobby].level >= level - 0.01,
        "fading back up"
    );
    render(&mut mixer, request(Scene::Lobby), 2.0);
    assert!((mixer.desk.voices[lobby].level - 1.0).abs() < 1e-6);
}

/// An ending plays once and then stays silent; the loading hush fades the
/// bed out.
#[test]
fn endings_play_once_and_the_hush_is_silent() {
    let mut mixer = Mixer::new();
    let draw = render(&mut mixer, request(Scene::Draw), 22.0);
    assert!(rms(&draw[..RATE as usize * 5]) > 1e-3);
    assert!(
        rms(&draw[RATE as usize * 21..]) == 0.0,
        "silent after its end"
    );
    let more = render(&mut mixer, request(Scene::Draw), 5.0);
    assert!(rms(&more) == 0.0, "and not again while the scene stands");
    assert!(mixer.silent());

    let mut mixer = Mixer::new();
    render(&mut mixer, request(Scene::Lobby), 3.0);
    render(&mut mixer, request(Scene::Opening), 1.3);
    assert!(mixer.silent(), "the hush fades the bed out");
}

/// A stinger plays over the table's bed, which ducks by 7 dB fast and comes
/// back over about a second; nothing plays at a stinger counter seen first,
/// or away from the table.
#[test]
fn a_stinger_ducks_the_bed() {
    let mut mixer = Mixer::new();
    render(&mut mixer, request(Scene::Table), 3.0);
    assert!(
        mixer.desk.voices[STINGER].free(),
        "the first counter seen plays nothing"
    );
    let cue = ScoreRequest {
        stingers: 1,
        stinger_epic: true,
        ..request(Scene::Table)
    };
    render(&mut mixer, cue, 0.2);
    assert_eq!(mixer.desk.voices[STINGER].track, Some(Track::StingerEpic));
    assert!(
        (mixer.desk.duck - DUCK_FLOOR).abs() < 1e-4,
        "down within 0.2 s"
    );
    let gain_db = 20.0 * DUCK_FLOOR.log10();
    assert!((gain_db + 7.0).abs() < 0.01);
    // The epic stinger is 8.61 s long; the duck comes back over 1.2 s.
    render(&mut mixer, cue, 8.8);
    assert!(
        mixer.desk.voices[STINGER].free(),
        "the stinger has played out"
    );
    assert!(mixer.desk.duck < 1.0, "still coming back");
    render(&mut mixer, cue, 1.3);
    assert!((mixer.desk.duck - 1.0).abs() < 1e-4, "back after it");

    // Away from the table a new counter plays nothing.
    let lobby = ScoreRequest {
        stingers: 2,
        ..request(Scene::Lobby)
    };
    render(&mut mixer, lobby, 0.5);
    assert!(mixer.desk.voices[STINGER].free());
}

/// A stinger over the ducked bed cannot reach full scale.
#[test]
fn a_stinger_over_the_bed_stays_below_full_scale() {
    for kind in [false, true] {
        let mut mixer = Mixer::new();
        render(&mut mixer, request(Scene::Table), 2.0);
        let cue = ScoreRequest {
            stingers: 3,
            stinger_epic: kind,
            ..request(Scene::Table)
        };
        let out = render(&mut mixer, cue, 9.0);
        let peak = out
            .iter()
            .map(|f| f[0].abs().max(f[1].abs()))
            .fold(0.0f32, f32::max);
        let bent = out
            .iter()
            .filter(|f| f[0].abs().max(f[1].abs()) > 0.85)
            .count();
        println!("stinger epic={kind}: peak {peak:.3}, {bent} frames in the knee");
        assert!(peak < 1.0, "peak {peak}");
        assert!(bent < out.len() / 1000, "{bent} frames bent");
    }
}

/// The lobby goes on in the middle of a piece: the reel then gives out what it
/// gives out there when it is read from its head.
#[test]
fn a_reel_starts_in_the_middle_as_if_it_had_played() {
    let track = Track::Draw;
    let length = track.stream().length;
    let mut whole = Reel::new();
    whole.start(track, 1, None);
    let all: Vec<_> = std::iter::from_fn(|| whole.next()).collect();
    assert_eq!(all.len(), length);
    for left in [15.0f32, 7.3, 0.05] {
        let mut reel = Reel::new();
        reel.start(track, 1, Some(left));
        let Progress::Left(says) = reel.progress() else {
            panic!("it plays");
        };
        assert!((says - left).abs() < 1e-3);
        let rest: Vec<_> = std::iter::from_fn(|| reel.next()).collect();
        let at = length - rest.len();
        assert!((rest.len() as f32 / RATE as f32 - left).abs() < 1e-3);
        let off = rest
            .iter()
            .zip(&all[at..])
            .map(|(a, b)| (a[0] - b[0]).abs().max((a[1] - b[1]).abs()))
            .fold(0.0f32, f32::max);
        assert!(off < 0.02, "{left} s before its end: {off}");
    }
    let mut early = Reel::new();
    early.start(track, 1, Some(1e6));
    assert_eq!(early.played, 0, "more than there is: its head");
}
