use fluewright::footage::Footage;
use fluewright::pipe::Construction;
use fluewright::pitch::Note;
use fluewright::rank::{Compass, Mutations, ParseCompassError, Rank, RankError, Tuning};
use fluewright::scale::Scale;
use fluewright::temperament::Temperament;
use fluewright::wind::Pressure;

const WIND: Pressure = Pressure::from_mm_water(75.0);

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn note(s: &str) -> Note {
    s.parse().unwrap()
}

fn ft(s: &str) -> Footage {
    s.parse().unwrap()
}

#[test]
fn compasses_read_and_count() {
    let manual = Compass::manual();
    assert_eq!(manual.len(), 56);
    assert_eq!(manual.to_string(), "C-g'''");
    assert_eq!(Compass::pedal().len(), 30);
    assert_eq!("C-g'''".parse::<Compass>(), Ok(manual));
    assert_eq!("C\u{2013}a'''".parse::<Compass>().unwrap().len(), 58);
    assert_eq!("C to f'".parse::<Compass>(), Ok(Compass::pedal()));
    assert!(manual.contains(note("c'")));
    assert!(!manual.contains(note("a'''")));
    assert!(!manual.is_empty());
    assert_eq!(manual.keys().count(), 56);
    assert_eq!(format!("{:>8}", Compass::pedal()), "    C-f'");
}

#[test]
fn bad_compasses_are_refused() {
    assert_eq!(
        "C g'''".parse::<Compass>(),
        Err(ParseCompassError::Malformed("C g'''".into()))
    );
    assert!(matches!(
        "C-h'''".parse::<Compass>(),
        Err(ParseCompassError::Note(_))
    ));
    let err = "g'''-C".parse::<Compass>().unwrap_err();
    assert_eq!(err.to_string(), "the compass g'''-C runs downwards");
}

#[test]
fn unison_ranks_follow_the_temperament() {
    let tuning = Tuning {
        temperament: Temperament::meantone(4),
        ..Tuning::default()
    };
    let principal = Rank::new("Principal", ft("8'"));
    let octave = Rank::new("Octave", ft("4'"));
    let p = principal.pipe(note("e'"), &tuning, WIND).unwrap();
    let o = octave.pipe(note("e"), &tuning, WIND).unwrap();
    assert!(close(p.hz, o.hz, 1e-9));
    let c = principal.pipe(note("c'"), &tuning, WIND).unwrap();
    assert!(close(p.hz / c.hz, 1.25, 1e-9));
}

#[test]
fn mutations_are_pure_unless_asked_otherwise() {
    let quint = Rank::new("Quint", ft("2 2/3'"));
    let pure = Tuning::default();
    let tempered = Tuning {
        mutations: Mutations::Tempered,
        ..Tuning::default()
    };
    let c = note("C");
    let eight = pure.temperament.frequency(c, 440.0);
    let p = quint.pipe(c, &pure, WIND).unwrap();
    assert!(close(p.hz, eight * 3.0, 1e-9));
    let t = quint.pipe(c, &tempered, WIND).unwrap();
    assert!(close(
        t.hz,
        pure.temperament.frequency(note("g"), 440.0),
        1e-9
    ));
    // An equal tempered twelfth is two cents flat of pure.
    assert!(close(1200.0 * (p.hz / t.hz).log2(), 1.955, 1e-3));
}

#[test]
fn a_principal_schedule_runs_the_compass() {
    let rank = Rank::new("Principal", ft("8'"));
    let tuning = Tuning::default();
    let pipes = rank.schedule(&Compass::manual(), &tuning, WIND).unwrap();
    assert_eq!(pipes.len(), 56);
    let bottom = &pipes[0];
    assert_eq!(bottom.key, note("C"));
    assert!(close(bottom.diameter, 155.5, 1e-9));
    assert!(close(bottom.half_tones, 0.0, 1e-9));
    assert!(close(bottom.mouth_width, 122.13, 0.01));
    assert!(
        bottom.length > 2300.0 && bottom.length < 2400.0,
        "{}",
        bottom.length
    );
    for pair in pipes.windows(2) {
        assert!(pair[1].length < pair[0].length);
        assert!(pair[1].diameter < pair[0].diameter);
        assert!(pair[1].hz > pair[0].hz);
    }
    let top = pipes.last().unwrap();
    assert_eq!(top.key, note("g'''"));
    assert!(close(top.hz, 1567.98, 0.01));
}

#[test]
fn stopped_ranks_are_half_the_length() {
    let tuning = Tuning::default();
    let mut gedackt = Rank::new("Gedackt", ft("8'"));
    gedackt.construction = Construction::Stopped;
    gedackt.scale = "90mm halving on 20".parse::<Scale>().unwrap();
    gedackt.correction = Some(0.0);
    let mut open = gedackt.clone();
    open.construction = Construction::Open;
    let g = gedackt.pipe(note("C"), &tuning, WIND).unwrap();
    let o = open.pipe(note("C"), &tuning, WIND).unwrap();
    assert!(close(o.length, 2.0 * g.length, 1e-9));
    assert!(g.half_tones < -10.0, "{}", g.half_tones);
}

#[test]
fn a_custom_end_correction_is_used() {
    let tuning = Tuning::default();
    let plain = Rank::new("Principal", ft("8'"));
    let mut long = plain.clone();
    long.correction = Some(1.0);
    let a = plain.pipe(note("C"), &tuning, WIND).unwrap();
    let b = long.pipe(note("C"), &tuning, WIND).unwrap();
    assert!(close(b.length - a.length, 155.5 * 2.0 / 3.0, 1e-9));
}

#[test]
fn ranks_that_cannot_be_made_say_where() {
    let tuning = Tuning::default();
    let tiny = Rank::new("Sifflet", ft("1/8'"));
    let high = "C-c''''".parse::<Compass>().unwrap();
    let err = tiny.schedule(&high, &tuning, WIND).unwrap_err();
    assert!(matches!(err, RankError::TooHigh { .. }), "{err:?}");
    assert_eq!(
        err.to_string(),
        "the pipe for c#' would sound above the top of the range"
    );

    let mut fat = Rank::new("Flute", ft("1'"));
    fat.scale = "300mm halving on 30".parse().unwrap();
    let err = fat.schedule(&Compass::manual(), &tuning, WIND).unwrap_err();
    match &err {
        RankError::TooWide { key, diameter } => {
            assert_eq!(*key, note("C"));
            assert!(close(*diameter, 300.0, 1e-9));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        err.to_string(),
        "the pipe for C is too wide at 300.0mm to speak at its pitch"
    );
}

#[test]
fn a_treble_rank_keeps_the_diameters_of_a_full_one() {
    let tuning = Tuning::default();
    let rank = Rank::new("Cornet", ft("8'"));
    let full = rank.schedule(&Compass::manual(), &tuning, WIND).unwrap();
    let treble = rank
        .schedule(&"c'-g'''".parse().unwrap(), &tuning, WIND)
        .unwrap();
    assert_eq!(treble.len(), 32);
    assert_eq!(treble[0], full[24]);
    assert_eq!(treble.last(), full.last());
}

#[test]
fn pipes_carry_their_flue_ising_and_wind() {
    let tuning = Tuning::default();
    let rank = Rank::new("Principal", ft("8'"));
    let pipes = rank.schedule(&Compass::manual(), &tuning, WIND).unwrap();
    let c = &pipes[0];
    assert!(close(c.flue, c.mouth_width / 100.0, 1e-12));
    let want = fluewright::voicing::ising(c.hz, WIND, c.flue, c.cut_up, 18.0);
    assert!(close(c.ising, want, 1e-12));
    let flow = fluewright::wind::flow(WIND, c.flue, c.mouth_width, 18.0);
    assert!(close(c.flow, flow, 1e-12));
    // A plain quarter cut-up with a hundredth flue overblows in the bass
    // and is normal in the treble: the bass wants a higher cut-up.
    use fluewright::voicing::Speech;
    assert_eq!(c.speech(), Speech::Overblowing);
    assert_eq!(pipes.last().unwrap().speech(), Speech::Normal);
    for pair in pipes.windows(2) {
        assert!(pair[1].ising < pair[0].ising);
        assert!(pair[1].flow < pair[0].flow);
    }
    // More wind, faster jet, higher number.
    let strong = rank
        .pipe(note("c'"), &tuning, Pressure::from_mm_water(120.0))
        .unwrap();
    assert!(strong.ising > pipes[24].ising);
}
