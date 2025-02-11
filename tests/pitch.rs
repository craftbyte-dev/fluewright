use fluewright::pitch::{Note, ParseNoteError, A440_KEY, MIDDLE_C};

fn note(s: &str) -> Note {
    s.parse().unwrap_or_else(|e| panic!("{s}: {e}"))
}

#[test]
fn helmholtz_names_read_as_builders_write_them() {
    let cases = [
        ("C", 36),
        ("CC", 24),
        ("CCC", 12),
        ("GG", 31),
        ("c", 48),
        ("c'", 60),
        ("c''", 72),
        ("c'''", 84),
        ("g'''", 91),
        ("a'", 69),
        ("c1", 60),
        ("f#2", 78),
        ("bb", 58),
        ("Bb", 46),
        ("F#", 42),
    ];
    for (name, midi) in cases {
        assert_eq!(note(name).midi(), midi, "{name}");
    }
}

#[test]
fn an_upper_case_letter_with_a_digit_is_scientific() {
    assert_eq!(note("C4"), MIDDLE_C);
    assert_eq!(note("A4"), A440_KEY);
    assert_eq!(note("C2"), note("C"));
    assert_eq!(note("G#7").midi(), 104);
    assert_eq!(note("C-1").midi(), 0);
}

#[test]
fn display_gives_helmholtz_names() {
    for (midi, name) in [
        (36, "C"),
        (37, "C#"),
        (24, "CC"),
        (25, "CC#"),
        (12, "CCC"),
        (47, "B"),
        (48, "c"),
        (60, "c'"),
        (66, "f#'"),
        (91, "g'''"),
        (96, "c''''"),
    ] {
        assert_eq!(Note::from_midi(midi).unwrap().to_string(), name);
    }
}

#[test]
fn every_key_round_trips_through_its_name() {
    for n in 12..=120 {
        let k = Note::from_midi(n).unwrap();
        assert_eq!(note(&k.to_string()), k, "{k}");
        assert_eq!(note(&k.scientific()), k, "{}", k.scientific());
    }
}

#[test]
fn pitch_class_octave_and_intervals() {
    let fs = note("f#'");
    assert_eq!(fs.pitch_class(), 6);
    assert_eq!(fs.octave(), 4);
    assert_eq!(fs.scientific(), "F#4");
    assert_eq!(note("g'''").interval_from(note("C")), 55);
    assert_eq!(note("C").transpose(12), Some(note("c")));
    assert_eq!(note("C").transpose(-40), None);
}

#[test]
fn equal_temperament_frequencies() {
    let close = |a: f64, b: f64| (a - b).abs() < 1e-6;
    assert!(close(A440_KEY.equal_frequency(440.0), 440.0));
    assert!(close(note("a").equal_frequency(440.0), 220.0));
    assert!(close(MIDDLE_C.equal_frequency(440.0), 261.625_565_300_6));
    assert!(close(note("C").equal_frequency(440.0), 65.406_391_325_1));
    assert!(close(note("a'").equal_frequency(415.0), 415.0));
}

#[test]
fn ranges_include_both_ends() {
    let keys: Vec<Note> = Note::range(note("C"), note("g'''")).collect();
    assert_eq!(keys.len(), 56);
    assert_eq!(keys[0], note("C"));
    assert_eq!(keys[55], note("g'''"));
}

#[test]
fn bad_names_say_what_is_wrong() {
    assert_eq!("".parse::<Note>(), Err(ParseNoteError::Empty));
    assert_eq!("  ".parse::<Note>(), Err(ParseNoteError::Empty));
    assert!(matches!(
        "H".parse::<Note>(),
        Err(ParseNoteError::BadLetter(_))
    ));
    assert!(matches!(
        "c'x".parse::<Note>(),
        Err(ParseNoteError::BadOctave(_))
    ));
    assert!(matches!(
        "CC4".parse::<Note>(),
        Err(ParseNoteError::BadOctave(_))
    ));
    assert!(matches!(
        "c-2".parse::<Note>(),
        Err(ParseNoteError::BadOctave(_))
    ));
    assert_eq!("C12".parse::<Note>(), Err(ParseNoteError::OutOfRange(156)));
    assert_eq!(
        "H".parse::<Note>().unwrap_err().to_string(),
        "\"H\" does not start with a note letter"
    );
    assert_eq!(
        Note::from_midi(-1).unwrap_err().to_string(),
        "key -1 is outside 0 to 132"
    );
}
