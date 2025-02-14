use fluewright::footage::{Footage, Kind, ParseFootageError, Ratio};

fn ft(s: &str) -> Footage {
    s.parse().unwrap_or_else(|e| panic!("{s}: {e}"))
}

#[test]
fn ratios_reduce_and_multiply() {
    let r = Ratio::new(6, 4).unwrap();
    assert_eq!((r.num(), r.den()), (3, 2));
    assert_eq!(r.to_string(), "3/2");
    assert_eq!(Ratio::new(8, 2).unwrap().to_string(), "4");
    assert_eq!(Ratio::new(0, 3), None);
    assert_eq!(Ratio::new(3, 0), None);
    let product = r.checked_mul(Ratio::new(4, 9).unwrap()).unwrap();
    assert_eq!(product, Ratio::new(2, 3).unwrap());
    assert_eq!(r.recip(), Ratio::new(2, 3).unwrap());
    let big = Ratio::new(u32::MAX, 1).unwrap();
    assert_eq!(big.checked_mul(Ratio::new(2, 1).unwrap()), None);
}

#[test]
fn engraved_footages_read() {
    for (text, num, den) in [
        ("8'", 8, 1),
        ("16'", 16, 1),
        ("8", 8, 1),
        ("8 ft", 8, 1),
        ("4\u{2032}", 4, 1),
        ("2 2/3'", 8, 3),
        ("2-2/3'", 8, 3),
        ("1 3/5'", 8, 5),
        ("1 1/7'", 8, 7),
        ("5 1/3'", 16, 3),
        ("10 2/3'", 32, 3),
        ("2/3'", 2, 3),
        ("1/2'", 1, 2),
        ("  1 1/3 ' ", 4, 3),
    ] {
        let f = ft(text);
        assert_eq!((f.feet().num(), f.feet().den()), (num, den), "{text}");
    }
}

#[test]
fn display_is_how_a_stop_knob_reads() {
    for text in ["8'", "16'", "2 2/3'", "1 3/5'", "2/3'", "10 2/3'", "64'"] {
        assert_eq!(ft(text).to_string(), text);
    }
    assert_eq!(ft("2-2/3").to_string(), "2 2/3'");
    assert_eq!(format!("{:>7}", ft("4'")), "     4'");
}

#[test]
fn harmonics_against_the_eight_foot() {
    assert_eq!(ft("8'").harmonic().to_string(), "1");
    assert_eq!(ft("4'").harmonic().to_string(), "2");
    assert_eq!(ft("16'").harmonic().to_string(), "1/2");
    assert_eq!(ft("2 2/3'").harmonic().to_string(), "3");
    assert_eq!(ft("1 3/5'").harmonic().to_string(), "5");
    assert_eq!(ft("5 1/3'").harmonic().to_string(), "3/2");
    assert_eq!(ft("1 1/7'").harmonic().to_string(), "7");
    assert_eq!(ft("8/9'").harmonic().to_string(), "9");
}

#[test]
fn semitones_and_the_key_a_pipe_stands_in_for() {
    let close = |a: f64, b: f64| (a - b).abs() < 1e-3;
    assert!(close(ft("4'").semitones(), 12.0));
    assert!(close(ft("2 2/3'").semitones(), 19.020));
    assert!(close(ft("1 3/5'").semitones(), 27.863));
    assert!(close(ft("32'").semitones(), -24.0));
    assert_eq!(ft("2 2/3'").key_offset(), 19);
    assert_eq!(ft("1 3/5'").key_offset(), 28);
    assert_eq!(ft("1 1/7'").key_offset(), 34);
    assert_eq!(ft("5 1/3'").key_offset(), 7);
    assert_eq!(ft("1'").key_offset(), 36);
}

#[test]
fn kinds_of_rank() {
    for (text, kind) in [
        ("16'", Kind::Unison),
        ("1/2'", Kind::Unison),
        ("2 2/3'", Kind::Quint),
        ("10 2/3'", Kind::Quint),
        ("1 1/3'", Kind::Quint),
        ("1 3/5'", Kind::Tierce),
        ("3 1/5'", Kind::Tierce),
        ("1 1/7'", Kind::Septime),
        ("8/9'", Kind::None),
        ("8/11'", Kind::Other),
    ] {
        assert_eq!(ft(text).kind(), kind, "{text}");
    }
}

#[test]
fn bad_footages_are_refused() {
    assert_eq!("".parse::<Footage>(), Err(ParseFootageError::Empty));
    assert_eq!("0'".parse::<Footage>(), Err(ParseFootageError::Zero));
    assert_eq!("0/4'".parse::<Footage>(), Err(ParseFootageError::Zero));
    assert_eq!(
        "128'".parse::<Footage>(),
        Err(ParseFootageError::TooLong("128".into()))
    );
    for text in [
        "2.667'",
        "eight",
        "2 3/2'",
        "2 2/0'",
        "2 2'",
        "-4'",
        "1/'",
        "99999999999'",
    ] {
        assert!(
            matches!(
                text.parse::<Footage>(),
                Err(ParseFootageError::Malformed(_))
            ),
            "{text}"
        );
    }
    assert_eq!(
        "2.667'".parse::<Footage>().unwrap_err().to_string(),
        "cannot read \"2.667'\" as a footage; write it like 8', 2 2/3' or 1-3/5'"
    );
}
