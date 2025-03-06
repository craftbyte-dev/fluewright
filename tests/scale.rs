use fluewright::footage::Footage;
use fluewright::scale::{
    half_tones_against_normal, normal_diameter, position, ParseScaleError, Scale, NORMAL_C,
};
use fluewright::units::{mm, parse_mm, ParseLengthError};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn ft(s: &str) -> Footage {
    s.parse().unwrap()
}

fn scale(s: &str) -> Scale {
    s.parse().unwrap_or_else(|e| panic!("{s}: {e}"))
}

#[test]
fn lengths_in_shop_units() {
    for (text, want) in [
        ("155.5mm", 155.5),
        ("155.5", 155.5),
        ("15.55cm", 155.5),
        ("6in", 152.4),
        ("6\"", 152.4),
        ("6 1/8in", 155.575),
        ("7/8in", 22.225),
        (" 12 MM ", 12.0),
    ] {
        assert!(close(parse_mm(text).unwrap(), want, 1e-9), "{text}");
    }
    for bad in [
        "", "mm", "-3mm", "0", "6 1/8mm", "6 9/8in", "6 1/0in", "1e9mm", "wide",
    ] {
        assert_eq!(
            parse_mm(bad),
            Err(ParseLengthError(bad.trim().to_string())),
            "{bad}"
        );
    }
    assert_eq!(mm(155.549), "155.5");
    assert_eq!(mm(3.25), "3.2");
}

#[test]
fn the_normal_scale_halves_on_the_seventeenth_pipe() {
    assert!(close(normal_diameter(0.0), NORMAL_C, 1e-12));
    assert!(close(normal_diameter(16.0), NORMAL_C / 2.0, 1e-12));
    assert!(close(normal_diameter(32.0), NORMAL_C / 4.0, 1e-12));
    // An octave narrows by the fourth root of eight.
    assert!(close(
        normal_diameter(12.0),
        NORMAL_C / 8f64.powf(0.25),
        1e-12
    ));
}

#[test]
fn positions_put_each_rank_on_the_eight_foot_line() {
    assert!(close(position(ft("8'"), 0), 0.0, 1e-12));
    assert!(close(position(ft("4'"), 0), 12.0, 1e-12));
    assert!(close(position(ft("16'"), 5), -7.0, 1e-12));
    assert!(close(position(ft("2 2/3'"), 0), 19.02, 1e-2));
}

#[test]
fn normal_diameters_for_a_principal_chorus() {
    let normal = Scale::normal();
    // The 4 foot C is the 8 foot c, not a different scale.
    assert!(close(
        normal.diameter(ft("4'"), 0),
        normal.diameter(ft("8'"), 12),
        1e-12
    ));
    assert!(close(normal.diameter(ft("8'"), 0), 155.5, 1e-9));
    assert!(close(normal.diameter(ft("8'"), 24), 54.98, 0.01));
    assert!(close(normal.diameter(ft("2'"), 0), 54.98, 0.01));
}

#[test]
fn half_tones_widen_and_narrow() {
    let wide = scale("normal +2");
    let narrow = scale("-3 HT");
    let normal = Scale::normal();
    let c8 = ft("8'");
    assert!(close(wide.diameter(c8, 10), normal.diameter(c8, 8), 1e-9));
    assert!(close(
        narrow.diameter(c8, 10),
        normal.diameter(c8, 13),
        1e-9
    ));
    assert!(wide.diameter(c8, 0) > normal.diameter(c8, 0));
}

#[test]
fn any_diameter_can_be_read_back_as_half_tones() {
    let s = scale("+2.5ht");
    for key in [0, 7, 30, 55] {
        let p = position(ft("4'"), key);
        let d = s.diameter(ft("4'"), key);
        assert!(close(half_tones_against_normal(p, d), 2.5, 1e-9));
    }
    assert!(close(half_tones_against_normal(0.0, NORMAL_C), 0.0, 1e-12));
}

#[test]
fn halving_scales_anchor_on_the_rank_bottom() {
    let s = scale("148mm halving on 18");
    assert!(close(s.diameter(ft("8'"), 0), 148.0, 1e-9));
    assert!(close(s.diameter(ft("8'"), 17), 74.0, 1e-9));
    assert!(close(s.diameter(ft("4'"), 17), 74.0, 1e-9));
    let inches = scale("5 7/8in halving 16");
    assert!(close(inches.diameter(ft("8'"), 15), 149.225 / 2.0, 1e-9));
}

#[test]
fn scales_display_as_they_are_written() {
    assert_eq!(Scale::normal().to_string(), "normal");
    assert_eq!(scale("normal").to_string(), "normal");
    assert_eq!(scale("Normal -1.5").to_string(), "normal -1.5 HT");
    assert_eq!(scale("+2 HT").to_string(), "normal +2 HT");
    assert_eq!(scale("148mm halving 17").to_string(), "148mm halving on 17");
}

#[test]
fn bad_scales_are_refused() {
    for bad in [
        "",
        "wide",
        "normal wide",
        "+30 HT",
        "HT",
        "148mm halving on x",
    ] {
        assert!(
            matches!(bad.parse::<Scale>(), Err(ParseScaleError::Malformed(_))),
            "{bad}"
        );
    }
    assert_eq!(
        "148mm halving 40".parse::<Scale>(),
        Err(ParseScaleError::Halving(40.0))
    );
    assert!(matches!(
        "big halving 17".parse::<Scale>(),
        Err(ParseScaleError::Length(_))
    ));
    assert_eq!(
        ParseScaleError::Halving(8.0).to_string(),
        "a scale must halve somewhere from the 9th to the 30th pipe, not the 8th"
    );
}
