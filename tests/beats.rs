use fluewright::beats::{bearing, interval_name, pure_ratio, thirds, Interval};
use fluewright::pitch::Note;
use fluewright::temperament::Temperament;

fn note(s: &str) -> Note {
    s.parse().unwrap()
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn beat(t: &Temperament, lower: &str, upper: &str) -> Interval {
    Interval::new(t, 440.0, note(lower), note(upper)).unwrap()
}

#[test]
fn equal_temperament_beats_are_the_textbook_ones() {
    let t = Temperament::equal();
    let third = beat(&t, "c'", "e'");
    assert!(close(third.beats, 10.38, 0.01), "{}", third.beats);
    assert!(close(third.from_pure, 13.686, 1e-3));
    let fifth = beat(&t, "c'", "g'");
    assert!(close(fifth.beats, -0.89, 0.01), "{}", fifth.beats);
    let fourth = beat(&t, "g", "c'");
    assert!(close(fourth.beats, 0.89, 0.01), "{}", fourth.beats);
    let octave = beat(&t, "a", "a'");
    assert!(close(octave.beats, 0.0, 1e-9));
    assert!(octave.is_pure());
    // Beats double with each octave.
    let low = beat(&t, "c", "e");
    assert!(close(low.beats * 2.0, third.beats, 1e-9));
}

#[test]
fn meantone_thirds_are_pure_and_the_wolf_howls() {
    let t = Temperament::meantone(4);
    for (lower, upper) in [("c'", "e'"), ("d'", "f#'"), ("bb", "d'")] {
        let i = beat(&t, lower, upper);
        assert!(i.is_pure(), "{lower}-{upper}: {}", i.beats);
    }
    // G sharp to C is really A flat to C: a diminished fourth, far wide.
    let g_sharp = beat(&t, "g#", "c'");
    assert!(g_sharp.from_pure > 40.0);
    assert!(g_sharp.beats > 10.0);
}

#[test]
fn the_bearing_walks_the_circle_inside_one_octave() {
    let t = Temperament::equal();
    let steps = bearing(&t, 440.0, note("f"));
    assert_eq!(steps.len(), 12);
    let names: Vec<String> = steps
        .iter()
        .map(|i| format!("{}-{}", i.lower, i.upper))
        .collect();
    assert_eq!(
        names,
        [
            "g-c'", "g-d'", "a-d'", "a-e'", "b-e'", "f#-b", "f#-c#'", "g#-c#'", "g#-d#'", "a#-d#'",
            "a#-f'", "c'-f'"
        ]
    );
    for step in &steps {
        assert!(step.lower >= note("f") && step.upper <= note("f'"));
        assert!(matches!(step.semitones(), 5 | 7));
    }
    // Equal fifths beat narrow, equal fourths wide.
    for step in &steps {
        assert_eq!(step.beats < 0.0, step.semitones() == 7, "{step}");
    }
}

#[test]
fn the_bearing_starts_on_c_whatever_the_bottom_note() {
    let t = Temperament::equal();
    let from_c = bearing(&t, 440.0, note("c'"));
    assert_eq!(from_c[0].lower, note("c'"));
    assert_eq!(from_c[0].upper, note("g'"));
    let from_a = bearing(&t, 440.0, note("a"));
    assert!(from_a
        .iter()
        .all(|i| i.lower >= note("a") && i.upper <= note("a'")));
}

#[test]
fn werckmeister_leaves_eight_fifths_pure() {
    let t = Temperament::named("werckmeister iii").unwrap();
    let steps = bearing(&t, 440.0, note("f"));
    let pure = steps.iter().filter(|i| i.is_pure()).count();
    assert_eq!(pure, 8);
}

#[test]
fn thirds_grow_from_the_good_keys_to_the_remote_ones() {
    let t = Temperament::named("werckmeister iii").unwrap();
    let all = thirds(&t, 440.0, note("c'"));
    assert_eq!(all.len(), 12);
    let ce = &all[0];
    let fsharp = &all[6];
    assert_eq!(ce.lower, note("c'"));
    assert!(ce.from_pure < fsharp.from_pure);
    assert!(close(ce.from_pure, 3.91, 0.01));
    assert!(close(fsharp.from_pure, 21.51, 0.01));
}

#[test]
fn intervals_without_a_pure_ratio_are_not_counted() {
    let t = Temperament::equal();
    assert!(Interval::new(&t, 440.0, note("c'"), note("f#'")).is_none());
    assert!(Interval::new(&t, 440.0, note("c'"), note("c'")).is_none());
    assert_eq!(pure_ratio(6), None);
    assert_eq!(pure_ratio(9), Some((5, 3)));
    assert_eq!(interval_name(3), "minor third");
    assert_eq!(interval_name(8), "minor sixth");
    assert_eq!(interval_name(6), "interval");
}

#[test]
fn display_reads_like_a_tuning_card() {
    let t = Temperament::equal();
    assert_eq!(
        beat(&t, "c'", "e'").to_string(),
        "c'    e'    major third   +13.69c  10.38 wide"
    );
    assert_eq!(
        beat(&t, "a", "e'").to_string(),
        "a     e'    fifth          -1.96c  0.74 narrow"
    );
    assert_eq!(
        beat(&t, "a", "a'").to_string(),
        "a     a'    octave         +0.00c  pure"
    );
    let minor = beat(&t, "a", "c'");
    assert_eq!(minor.name(), "minor third");
    assert!(minor.beats < 0.0);
    let sixth = beat(&t, "c'", "a'");
    assert!(sixth.beats > 0.0);
    assert!(beat(&t, "e'", "c''").beats < 0.0);
}
