use fluewright::temperament::{
    parse_fifth, Comma, ParseFifthError, Temperament, TemperamentError, WrittenError, NAMES,
    SCHISMA,
};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn named(name: &str) -> Temperament {
    Temperament::named(name).unwrap_or_else(|| panic!("no temperament {name:?}"))
}

fn assert_deviations(t: &Temperament, table: [f64; 12]) {
    for (pc, want) in table.into_iter().enumerate() {
        let got = t.deviation(pc);
        assert!(close(got, want, 0.05), "{} pc {pc}: {got:.3}", t.name());
    }
}

#[test]
fn every_listed_name_resolves_and_closes() {
    for name in NAMES {
        let t = named(name);
        assert_eq!(t.name(), name);
        let total: f64 = (0..12).map(|i| t.narrowing(i)).sum();
        assert!(close(total, 23.460, 1e-3), "{name}: {total}");
    }
}

#[test]
fn werckmeister_iii() {
    assert_deviations(
        &named("Werckmeister III"),
        [
            0.0, -9.8, -7.8, -5.9, -9.8, -2.0, -11.7, -3.9, -7.8, -11.7, -3.9, -7.8,
        ],
    );
}

#[test]
fn kirnberger_iii_keeps_c_to_e_pure() {
    let t = named("kirnberger3");
    assert!(close(t.interval(0, 4), 1200.0 * 1.25f64.log2(), 1e-9));
    assert!(close(t.narrowing(6), SCHISMA, 1e-12));
    assert_deviations(
        &t,
        [
            0.0, -9.8, -6.8, -5.9, -13.7, -2.0, -9.8, -3.4, -7.8, -10.3, -3.9, -11.7,
        ],
    );
}

#[test]
fn vallotti_and_young_are_a_fifth_apart() {
    let v = named("vallotti");
    let y = named("Young II");
    assert_deviations(
        &v,
        [
            0.0, -5.9, -3.9, -2.0, -7.8, 2.0, -7.8, -2.0, -3.9, -5.9, 0.0, -9.8,
        ],
    );
    // Young II is Vallotti moved up a fifth: every interval on F in
    // Vallotti is the same size on C in Young.
    for semis in 1..12 {
        assert!(close(v.interval(5, semis), y.interval(0, semis), 1e-9));
    }
}

#[test]
fn kellner_narrows_five_fifths_and_widens_none() {
    let t = named("Bach-Kellner");
    let narrowed: Vec<usize> = (0..12).filter(|&i| t.narrowing(i) > 1e-9).collect();
    assert_eq!(narrowed, [0, 1, 2, 3, 5]);
    for i in 0..12 {
        assert!(t.narrowing(i) >= 0.0);
    }
    assert!(close(t.fifth(0), 697.263, 1e-3));
}

#[test]
fn short_names_and_spelling_are_forgiven() {
    for (alias, name) in [
        ("ET", "equal"),
        ("12-TET", "equal"),
        ("wm3", "werckmeister iii"),
        ("Werckmeister", "werckmeister iii"),
        ("1/4 meantone", "quarter-comma meantone"),
        ("Meantone", "quarter-comma meantone"),
        ("1/6-comma meantone", "sixth-comma meantone"),
        ("Valotti", "vallotti"),
        ("KB3", "kirnberger iii"),
    ] {
        assert_eq!(named(alias).name(), name, "{alias}");
    }
    assert_eq!(Temperament::named("bossart"), None);
}

#[test]
fn fifths_read_as_tuners_write_them() {
    let cases = [
        ("1/4 PC", Some(Comma::Pythagorean.part(1, 4))),
        ("1/6 sc", Some(Comma::Syntonic.part(1, 6))),
        ("-1/12 PC", Some(-Comma::Pythagorean.part(1, 12))),
        ("schisma", Some(SCHISMA)),
        ("-schisma", Some(-SCHISMA)),
        ("pure", Some(0.0)),
        ("0", Some(0.0)),
        (" 3.5c ", Some(3.5)),
        ("rest", None),
        ("Wolf", None),
    ];
    for (text, want) in cases {
        let got = parse_fifth(text).unwrap();
        match (got, want) {
            (Some(g), Some(w)) => assert!(close(g, w, 1e-12), "{text}"),
            (None, None) => {}
            _ => panic!("{text}: {got:?}"),
        }
    }
    for bad in [
        "", "1/4", "1/4 XC", "a/4 PC", "1/0 PC", "5/4 PC", "200c", "NaNc",
    ] {
        assert_eq!(
            parse_fifth(bad),
            Err(ParseFifthError(bad.to_string())),
            "{bad}"
        );
    }
}

#[test]
fn written_temperaments_build_and_check_the_circle() {
    let wm = [
        "1/4 PC", "1/4 PC", "1/4 PC", "pure", "pure", "1/4 PC", "pure", "pure", "pure", "pure",
        "pure", "pure",
    ];
    let t = Temperament::from_written("my werckmeister", &wm).unwrap();
    assert_eq!(t.name(), "my werckmeister");
    for pc in 0..12 {
        assert!(close(t.offset(pc), named("wm3").offset(pc), 1e-9));
    }

    assert_eq!(
        Temperament::from_written("x", &["pure"; 11]),
        Err(WrittenError::Count(11))
    );
    let mut bad = wm;
    bad[4] = "quarter";
    let err = Temperament::from_written("x", &bad).unwrap_err();
    assert!(err.to_string().starts_with("cannot read \"quarter\""));
    let open = ["1/6 PC"; 12];
    match Temperament::from_written("x", &open) {
        Err(WrittenError::Circle(TemperamentError::DoesNotClose { left_over })) => {
            assert!(close(left_over, -23.460, 1e-3))
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        WrittenError::Count(3).to_string(),
        "a temperament has 12 fifths, not 3"
    );
}
