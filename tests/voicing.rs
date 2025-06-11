use fluewright::voicing::{
    cut_up_for, ising, parse_grade, parse_part, Grade, Mouth, ParsePartError, Speech, GRADE_TOP,
    NORMAL_ISING,
};
use fluewright::wind::{
    air_density, jet_speed, ParsePressureError, Pressure, INCH_WATER, MM_WATER,
};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn wind(s: &str) -> Pressure {
    s.parse().unwrap_or_else(|e| panic!("{s}: {e}"))
}

#[test]
fn pressures_in_every_unit_a_gauge_is_marked_in() {
    for (text, pa) in [
        ("75mm", 75.0 * MM_WATER),
        ("75 mm wg", 75.0 * MM_WATER),
        ("75mmWC", 75.0 * MM_WATER),
        ("75", 75.0 * MM_WATER),
        ("3in", 3.0 * INCH_WATER),
        ("3 in wg", 3.0 * INCH_WATER),
        ("3\"", 3.0 * INCH_WATER),
        ("735Pa", 735.0),
        ("7.35 hPa", 735.0),
        ("0.735kPa", 735.0),
        ("7.35mbar", 735.0),
    ] {
        assert!(close(wind(text).pascals(), pa, 1e-9), "{text}");
    }
    let p = wind("80mm");
    assert!(close(p.mm_water(), 80.0, 1e-12));
    assert!(close(p.inches_water(), 3.15, 0.01));
    assert_eq!(p.to_string(), "80mm");
    assert_eq!(Pressure::from_pascals(1000.0).to_string(), "102mm");
    assert!(Pressure::from_mm_water(70.0) < Pressure::from_mm_water(90.0));
}

#[test]
fn pressures_that_are_not_wind_are_refused() {
    for bad in ["", "mm", "-5mm", "0mm", "3 bar", "2500mm", "lots"] {
        assert_eq!(
            bad.parse::<Pressure>(),
            Err(ParsePressureError(bad.to_string())),
            "{bad}"
        );
    }
}

#[test]
fn air_and_jets() {
    assert!(close(air_density(20.0), 1.204, 1e-3));
    assert!(air_density(0.0) > air_density(30.0));
    // 80 mm of water drives a jet at about 36 metres a second.
    let v = jet_speed(wind("80mm"), 20.0);
    assert!(close(v, 36.1, 0.1), "{v}");
}

#[test]
fn parts_read_as_fractions_or_decimals() {
    assert!(close(parse_part("1/4").unwrap(), 0.25, 1e-12));
    assert!(close(parse_part(" 2/9 ").unwrap(), 2.0 / 9.0, 1e-12));
    assert!(close(parse_part("0.2").unwrap(), 0.2, 1e-12));
    for bad in ["", "1", "4/4", "5/4", "1/0", "0", "a/4", "-1/4", "quarter"] {
        assert_eq!(
            parse_part(bad),
            Err(ParsePartError(bad.to_string())),
            "{bad}"
        );
    }
    assert_eq!(
        ParsePartError("x".into()).to_string(),
        "cannot read \"x\" as a part; write a fraction such as 1/4 or 2/9"
    );
}

#[test]
fn mouths_are_parts_of_the_circumference() {
    let m = Mouth::default();
    let w = m.width_mm(155.5);
    assert!(close(w, 122.13, 0.01), "{w}");
    assert!(close(m.cut_up_mm(155.5, 0), w / 4.0, 1e-12));
    let string = Mouth {
        width: 1.0 / 5.0,
        cut_up: Grade::flat(1.0 / 5.0),
        ..Mouth::default()
    };
    assert!(string.width_mm(50.0) < Mouth::default().width_mm(50.0));
}

#[test]
fn ising_and_the_cut_up_that_gives_it_agree() {
    let p = wind("75mm");
    for (hz, flue) in [(65.4, 1.2), (261.6, 0.7), (1046.5, 0.4)] {
        let h = cut_up_for(hz, p, flue, NORMAL_ISING, 18.0);
        assert!(close(ising(hz, p, flue, h, 18.0), NORMAL_ISING, 1e-9));
        // A lower cut-up raises the number.
        assert!(ising(hz, p, flue, h * 0.8, 18.0) > NORMAL_ISING);
    }
}

#[test]
fn ising_number_for_a_middle_c_principal() {
    // c' of a normal scale principal on 75 mm: a quarter mouth cut up a
    // quarter is 10.8 mm, with a 0.4 mm flue.
    let h = Mouth::default().cut_up_mm(55.0, 24);
    assert!(close(h, 10.8, 0.01), "{h}");
    let i = ising(261.6, wind("75mm"), 0.4, 10.8, 18.0);
    assert!(close(i, 2.373, 1e-3), "{i}");
    assert_eq!(Speech::of(i), Speech::Normal);
}

#[test]
fn speech_bands() {
    assert_eq!(Speech::of(1.2), Speech::Slow);
    assert_eq!(Speech::of(1.5), Speech::Normal);
    assert_eq!(Speech::of(3.0), Speech::Normal);
    assert_eq!(Speech::of(3.4), Speech::Overblowing);
    assert_eq!(Speech::Overblowing.to_string(), "overblowing");
    assert_eq!(format!("{:>6}", Speech::Slow), "  slow");
    assert_eq!(Speech::Normal.to_string(), "normal");
}

#[test]
fn flues_are_a_hundredth_of_the_mouth_unless_set() {
    let m = Mouth::default();
    assert!(close(m.flue_mm(155.5, 0), m.width_mm(155.5) / 100.0, 1e-12));
    let thin = Mouth {
        flue: Grade::flat(1.0 / 150.0),
        ..Mouth::default()
    };
    assert!(thin.flue_mm(50.0, 30) < m.flue_mm(50.0, 30));
}

#[test]
fn a_flue_passes_air_in_proportion_to_its_area() {
    use fluewright::wind::{flow, DISCHARGE};
    let p = wind("80mm");
    let one = flow(p, 1.0, 100.0, 20.0);
    // 100 square millimetres at 36 metres a second, less the contraction.
    assert!(close(
        one,
        DISCHARGE * 1e-4 * jet_speed(p, 20.0) * 60_000.0,
        1e-9
    ));
    assert!(close(one, 140.8, 0.1), "{one}");
    assert!(close(flow(p, 2.0, 100.0, 20.0), 2.0 * one, 1e-9));
    // Four times the pressure doubles the jet and the flow.
    let four = Pressure::from_pascals(4.0 * p.pascals());
    assert!(close(flow(four, 1.0, 100.0, 20.0), 2.0 * one, 1e-9));
}

#[test]
fn grades_run_from_the_bass_to_g_three_lines() {
    let g = parse_grade("1/3 to 1/5").unwrap();
    assert!(close(g.bass, 1.0 / 3.0, 1e-12));
    assert!(close(g.treble, 0.2, 1e-12));
    assert!(close(g.at(0), 1.0 / 3.0, 1e-12));
    assert!(close(g.at(GRADE_TOP), 0.2, 1e-12));
    assert!(close(
        g.at(GRADE_TOP / 2),
        1.0 / 3.0 + (0.2 - 1.0 / 3.0) * 27.0 / 55.0,
        1e-12
    ));
    // Held beyond both ends, for pedal extensions and treble ranks.
    assert!(close(g.at(-12), g.bass, 1e-12));
    assert!(close(g.at(67), g.treble, 1e-12));
    assert!(!g.is_flat());
    assert!(close(g.most(), 1.0 / 3.0, 1e-12));
    assert_eq!(g.to_string(), "0.333 to 0.200");
    let flat = parse_grade("1/4").unwrap();
    assert_eq!(flat, Grade::flat(0.25));
    assert!(flat.is_flat());
    assert_eq!(flat.to_string(), "0.250");
    assert_eq!(parse_grade("1/3 to 2"), Err(ParsePartError("2".into())));
    assert_eq!(parse_grade("x to 1/5"), Err(ParsePartError("x".into())));
}

#[test]
fn a_graded_cut_up_follows_the_key() {
    let m = Mouth {
        cut_up: Grade {
            bass: 0.3,
            treble: 0.2,
        },
        ..Mouth::default()
    };
    assert!(close(m.cut_up_mm(100.0, 0), 0.3 * m.width_mm(100.0), 1e-12));
    assert!(close(
        m.cut_up_mm(100.0, GRADE_TOP),
        0.2 * m.width_mm(100.0),
        1e-12
    ));
}
