use fluewright::pitch::Note;
use fluewright::temperament::{
    Comma, Temperament, TemperamentError, CIRCLE, PURE_FIFTH, PYTHAGOREAN_COMMA, SCHISMA,
    SYNTONIC_COMMA,
};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn note(s: &str) -> Note {
    s.parse().unwrap()
}

/// The deviations from equal temperament with C unchanged, to a tenth of
/// a cent, as published tables give them.
fn assert_deviations(t: &Temperament, table: [f64; 12]) {
    for (pc, want) in table.into_iter().enumerate() {
        let got = t.deviation(pc);
        assert!(close(got, want, 0.05), "{} pc {pc}: {got:.3}", t.name());
    }
}

#[test]
fn the_commas() {
    assert!(close(PURE_FIFTH, 1200.0 * 1.5f64.log2(), 1e-9));
    let pc = 1200.0 * (3f64.powi(12) / 2f64.powi(19)).log2();
    assert!(close(PYTHAGOREAN_COMMA, pc, 1e-9));
    assert!(close(
        SYNTONIC_COMMA,
        1200.0 * (81.0f64 / 80.0).log2(),
        1e-9
    ));
    assert!(close(SCHISMA, 1.954, 1e-3));
    assert!(close(Comma::Syntonic.part(1, 4), 5.377, 1e-3));
    assert!(close(Comma::Pythagorean.part(-1, 12), -1.955, 1e-3));
}

#[test]
fn the_circle_visits_every_pitch_class_once() {
    let mut seen = CIRCLE;
    seen.sort();
    assert_eq!(seen, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    for i in 0..12 {
        assert_eq!((CIRCLE[i] + 7) % 12, CIRCLE[(i + 1) % 12]);
    }
}

#[test]
fn equal_temperament_has_no_deviations() {
    let t = Temperament::equal();
    assert_deviations(&t, [0.0; 12]);
    for i in 0..12 {
        assert!(close(t.fifth(i), 700.0, 1e-9));
    }
    assert!(close(t.interval(0, 4), 400.0, 1e-9));
}

#[test]
fn pythagorean_tuning_puts_the_wolf_on_g_sharp() {
    let t = Temperament::pythagorean();
    assert!(close(t.fifth(0), PURE_FIFTH, 1e-9));
    assert!(close(t.narrowing(8), PYTHAGOREAN_COMMA, 1e-9));
    assert!(close(t.fifth(8), 678.495, 1e-3));
    // C to E is a ditone, two cents short of a comma wide of pure.
    assert!(close(t.interval(0, 4), 407.820, 1e-3));
    assert_deviations(
        &t,
        [
            0.0, 13.7, 3.9, -5.9, 7.8, -2.0, 11.7, 2.0, 15.6, 5.9, -3.9, 9.8,
        ],
    );
}

#[test]
fn quarter_comma_meantone_has_pure_thirds_and_a_wide_wolf() {
    let t = Temperament::meantone(4);
    assert_eq!(t.name(), "quarter-comma meantone");
    let pure_third = 1200.0 * 1.25f64.log2();
    for pc in [0, 7, 2, 9, 5, 10, 3] {
        assert!(close(t.interval(pc, 4), pure_third, 1e-6), "third on {pc}");
    }
    assert!(t.narrowing(8) < 0.0);
    assert!(close(t.fifth(8), 737.637, 1e-3));
    assert_deviations(
        &t,
        [
            0.0, -24.0, -6.8, 10.3, -13.7, 3.4, -20.5, -3.4, -27.4, -10.3, 6.8, -17.1,
        ],
    );
}

#[test]
fn sixth_comma_and_other_meantones_are_named() {
    assert_eq!(Temperament::meantone(6).name(), "sixth-comma meantone");
    let fifth = Temperament::meantone(5);
    assert_eq!(fifth.name(), "1/5-comma meantone");
    assert!(close(
        fifth.fifth(0),
        PURE_FIFTH - SYNTONIC_COMMA / 5.0,
        1e-9
    ));
}

#[test]
fn deviations_can_be_read_against_a() {
    let t = Temperament::meantone(4);
    assert!(close(t.deviation_from_a(9), 0.0, 1e-12));
    assert!(close(t.deviation_from_a(0), 10.264, 1e-3));
}

#[test]
fn frequencies_follow_the_temperament() {
    let eq = Temperament::equal();
    assert!(close(eq.frequency(note("a'"), 440.0), 440.0, 1e-9));
    assert!(close(eq.frequency(note("c'"), 440.0), 261.626, 1e-3));
    let mt = Temperament::meantone(4);
    assert!(close(mt.frequency(note("a'"), 415.0), 415.0, 1e-9));
    assert!(close(mt.frequency(note("a"), 415.0), 207.5, 1e-9));
    let c = mt.frequency(note("c'"), 440.0);
    let e = mt.frequency(note("e'"), 440.0);
    assert!(close(e / c, 1.25, 1e-9));
}

#[test]
fn a_circle_that_does_not_close_is_refused() {
    let err = Temperament::from_fifths("short", [Some(1.0); 12]).unwrap_err();
    match err {
        TemperamentError::DoesNotClose { left_over } => {
            assert!(close(left_over, PYTHAGOREAN_COMMA - 12.0, 1e-9))
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        err.to_string(),
        "the circle of fifths does not close: +11.460 cents left over"
    );
    let mut two = [Some(0.0); 12];
    two[3] = None;
    two[8] = None;
    assert_eq!(
        Temperament::from_fifths("two", two),
        Err(TemperamentError::TwoRests)
    );
}
