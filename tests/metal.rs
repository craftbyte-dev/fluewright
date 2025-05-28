use std::f64::consts::PI;

use fluewright::metal::{
    default_sheet, foot_length, Alloy, Making, ParseAlloyError, LEAD, THINNEST, TIN,
    TUNING_ALLOWANCE,
};
use fluewright::pitch::Note;
use fluewright::rank::PipeSpec;
use fluewright::spec::Organ;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn pipe(diameter: f64, length: f64) -> PipeSpec {
    PipeSpec {
        key: "C".parse::<Note>().unwrap(),
        hz: 65.4,
        diameter,
        length,
        mouth_width: 0.0,
        cut_up: 0.0,
        flue: 0.0,
        ising: 2.0,
        flow: 0.0,
        half_tones: 0.0,
    }
}

#[test]
fn alloys_and_their_densities() {
    assert!(close(Alloy::TinLead(1.0).density(), TIN, 1e-12));
    assert!(close(Alloy::TinLead(0.0).density(), LEAD, 1e-12));
    assert!(close(Alloy::SPOTTED.density(), 8.8748, 1e-4));
    assert!(Alloy::PLAIN.density() > Alloy::SPOTTED.density());
    assert!(close(Alloy::Zinc.density(), 7.13, 1e-12));
    assert_eq!(Alloy::default(), Alloy::SPOTTED);
}

#[test]
fn alloys_read_by_name_or_tin_content() {
    for (text, want) in [
        ("spotted", Alloy::SPOTTED),
        ("Spotted Metal", Alloy::SPOTTED),
        ("plain", Alloy::PLAIN),
        ("common metal", Alloy::PLAIN),
        ("tin", Alloy::TinLead(0.9)),
        ("lead", Alloy::TinLead(0.0)),
        ("75% tin", Alloy::TinLead(0.75)),
        ("75 % tin", Alloy::TinLead(0.75)),
        ("zinc", Alloy::Zinc),
        ("Copper", Alloy::Copper),
    ] {
        assert_eq!(text.parse::<Alloy>(), Ok(want), "{text}");
    }
    for bad in ["", "pewter", "120% tin", "x% tin", "75%"] {
        assert_eq!(
            bad.parse::<Alloy>(),
            Err(ParseAlloyError(bad.to_string())),
            "{bad}"
        );
    }
    assert_eq!(Alloy::SPOTTED.to_string(), "50% tin");
    assert_eq!(Alloy::Zinc.to_string(), "zinc");
    assert_eq!(format!("{:<8}|", Alloy::Copper), "copper  |");
}

#[test]
fn sheet_thickness_follows_the_shop_rule_or_the_bass_pipe() {
    assert!(close(default_sheet(155.5), 1.80, 0.01));
    assert!(close(default_sheet(0.0), THINNEST, 1e-12));
    let given = Making {
        sheet: Some(2.0),
        ..Making::default()
    };
    assert!(close(given.thickness(150.0, 150.0), 2.0, 1e-12));
    assert!(close(given.thickness(37.5, 150.0), 1.0, 1e-12));
    assert!(close(given.thickness(1.0, 150.0), THINNEST, 1e-12));
}

#[test]
fn feet_are_standard_in_the_treble_and_longer_in_the_bass() {
    assert_eq!(foot_length(20.0), 150.0);
    assert_eq!(foot_length(30.0), 150.0);
    assert!(close(foot_length(80.0), 210.0, 1e-12));
    assert_eq!(foot_length(400.0), 300.0);
}

#[test]
fn one_pipe_is_a_cylinder_and_a_cone() {
    let m = Making::default();
    let p = pipe(100.0, 1000.0);
    let s = m.sheet(&p, 100.0);
    let body = PI * 100.0 * 1000.0 * (1.0 + TUNING_ALLOWANCE);
    let foot = foot_length(100.0);
    let slant = (foot * foot + 37.5f64 * 37.5).sqrt();
    let cone = PI * (100.0 + 25.0) / 2.0 * slant;
    assert!(close(s.area, body + cone, 1e-6));
    assert!(close(s.thickness, default_sheet(100.0), 1e-12));
    assert!(close(
        s.weight,
        s.area * s.thickness / 1000.0 * Alloy::SPOTTED.density(),
        1e-9
    ));
}

#[test]
fn a_rank_totals_in_square_metres_and_kilograms() {
    let m = Making {
        alloy: Alloy::Zinc,
        sheet: Some(1.5),
    };
    let pipes = [pipe(150.0, 2400.0), pipe(75.0, 1100.0)];
    let (area, weight) = m.total(&pipes);
    let a = m.sheet(&pipes[0], 150.0);
    let b = m.sheet(&pipes[1], 150.0);
    assert!(close(area, (a.area + b.area) / 1e6, 1e-12));
    assert!(close(weight, (a.weight + b.weight) / 1000.0, 1e-12));
    assert_eq!(m.total(&[]), (0.0, 0.0));
}

#[test]
fn the_specification_sets_alloy_and_sheet() {
    let base = "[organ]\nname = \"x\"\n\n[[division]]\nname = \"Great\"\n\n[[division.stop]]\nname = \"Principal\"\nfootage = \"8'\"\n";
    let organ = Organ::from_toml(&format!("{base}alloy = \"75% tin\"\nsheet = \"2mm\"\n")).unwrap();
    let s = &organ.divisions[0].stops[0];
    assert_eq!(s.making.alloy, Alloy::TinLead(0.75));
    assert_eq!(s.making.sheet, Some(2.0));
    for (extra, want) in [
        (
            "alloy = \"pewter\"",
            "Great, Principal: alloy: cannot read \"pewter\" as pipe metal; write spotted, plain, tin, 75% tin, zinc or copper",
        ),
        ("sheet = \"9mm\"", "Great, Principal: sheet: 9mm is outside 0.4mm to 6mm"),
        (
            "sheet = \"thick\"",
            "Great, Principal: sheet: cannot read \"thick\" as a length; write 155.5mm, 15.5cm, 6 1/8in or 6.125\"",
        ),
    ] {
        let err = Organ::from_toml(&format!("{base}{extra}\n")).unwrap_err();
        assert_eq!(err.to_string(), want);
    }
    let borrowed = format!("{base}\n[[division.stop]]\nname = \"Octave\"\nfootage = \"4'\"\nborrow = \"Principal\"\nalloy = \"zinc\"\n");
    assert_eq!(
        Organ::from_toml(&borrowed).unwrap_err().to_string(),
        "Great, Octave: alloy: a borrowed stop has the pipes of Principal; it cannot set its own"
    );
}
