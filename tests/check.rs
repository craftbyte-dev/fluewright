use fluewright::check::{check, ranges, Warning};
use fluewright::pitch::Note;
use fluewright::spec::Organ;

fn notes(names: &[&str]) -> Vec<Note> {
    names.iter().map(|n| n.parse().unwrap()).collect()
}

fn warnings(text: &str) -> Vec<String> {
    check(&Organ::from_toml(text).unwrap())
        .iter()
        .map(Warning::to_string)
        .collect()
}

/// A rank voiced so that nothing in it is out of the normal band.
const GOOD: &str = r#"
[organ]
name = "x"

[[division]]
name = "Great"
compass = "C-c''"

[[division.stop]]
name = "Principal"
footage = "8'"
cut_up = "0.29"
flue = "1/110"
"#;

#[test]
fn key_runs_are_written_as_ranges() {
    assert_eq!(
        ranges(&notes(&["C", "C#", "D", "F", "a", "a#"])),
        "C-D, F, a-a#"
    );
    assert_eq!(ranges(&notes(&["c'"])), "c'");
    assert_eq!(ranges(&[]), "");
}

#[test]
fn a_well_voiced_rank_has_nothing_to_say() {
    assert_eq!(warnings(GOOD), Vec::<String>::new());
}

#[test]
fn overblowing_and_slow_pipes_are_named_with_a_cut_up_that_would_do() {
    let low = GOOD.replace("cut_up = \"0.29\"", "cut_up = \"0.2\"");
    let w = warnings(&low);
    assert_eq!(w.len(), 2, "{w:?}");
    assert!(w[0].starts_with("Great, Principal: C-"), "{}", w[0]);
    assert!(w[0].contains(" overblowing (Ising "), "{}", w[0]);
    assert!(w[0].ends_with("there would give 2.0"), "{}", w[0]);

    let high = GOOD.replace("cut_up = \"0.29\"", "cut_up = \"0.45\"");
    assert_eq!(
        warnings(&high)[0],
        "Great, Principal: C-c'' slow (Ising 0.82 at c''); a cut-up of 0.25 of the mouth there would give 2.0"
    );
}

#[test]
fn the_suggested_cut_up_really_gives_the_normal_number() {
    use fluewright::voicing::{ising, NORMAL_ISING};
    let low = GOOD.replace("cut_up = \"0.29\"", "cut_up = \"0.2\"");
    let organ = Organ::from_toml(&low).unwrap();
    let w = check(&organ);
    let part: f64 = w[0]
        .message
        .split("a cut-up of ")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let d = &organ.divisions[0];
    let c = &organ.pipes(d, &d.stops[0]).unwrap()[0];
    let i = ising(
        c.hz,
        d.wind,
        c.flue,
        part * c.mouth_width,
        organ.tuning.celsius,
    );
    assert!((i - NORMAL_ISING).abs() < 0.02, "{i}");
}

#[test]
fn pipes_too_small_to_make() {
    let text = GOOD.to_string()
        + "\n[[division.stop]]\nname = \"Sifflet\"\nfootage = \"1/4'\"\ncut_up = \"0.3\"\nflue = \"1/110\"\n";
    let w = warnings(&text);
    let small: Vec<&String> = w.iter().filter(|w| w.contains("too small")).collect();
    assert_eq!(small.len(), 1, "{w:?}");
    assert!(small[0].starts_with("Great, Sifflet: "), "{}", small[0]);
    assert!(small[0].ends_with("-c'' shorter than 12mm, too small to make and voice"));
}

#[test]
fn lurching_scale_tables() {
    let text = GOOD.replace(
        "flue = \"1/110\"",
        "flue = \"1/110\"\nscale = \"C 150mm, c 140mm, c' 60mm, c'' 34mm\"",
    );
    let w: Vec<String> = warnings(&text)
        .into_iter()
        .filter(|w| w.contains("halves"))
        .collect();
    assert_eq!(w.len(), 2, "{w:?}");
    assert!(w[0].contains("from C to c, outside 12 to 26"), "{}", w[0]);
    assert!(w[1].contains("from c to c', outside 12 to 26"), "{}", w[1]);
}

#[test]
fn the_wolf_of_meantone() {
    let text = GOOD.replace("name = \"x\"", "name = \"x\"\ntemperament = \"meantone\"");
    let w = warnings(&text);
    assert_eq!(
        w[0],
        "temperament: the fifth G#-D# is a wolf, 35.7 cents wide; keys that use it are unplayable"
    );
    assert!(warnings(&GOOD.replace(
        "name = \"x\"",
        "name = \"x\"\ntemperament = \"werckmeister\""
    ))
    .is_empty());
}

#[test]
fn a_mixture_row_that_climbs() {
    let text = GOOD.to_string()
        + r#"
[[division.mixture]]
name = "Scharf"
cut_up = "0.3"
flue = "1/110"
breaks = [
  { from = "C", ranks = ["1'", "2/3'"] },
  { from = "c", ranks = ["2/3'", "1/2'"] },
]
"#;
    let w: Vec<String> = warnings(&text)
        .into_iter()
        .filter(|w| w.contains("climbs"))
        .collect();
    assert_eq!(
        w,
        [
            "Great, Scharf: row 1 climbs from 1' to 2/3' at c; mixtures break back, not up",
            "Great, Scharf: row 2 climbs from 2/3' to 1/2' at c; mixtures break back, not up",
        ]
    );
}

#[test]
fn a_rank_that_cannot_be_made_is_a_warning_too() {
    let text = GOOD.to_string()
        + "\n[[division.stop]]\nname = \"Tub\"\nfootage = \"1'\"\nscale = \"300mm halving 30\"\n";
    let w = warnings(&text);
    assert!(
        w.contains(
            &"Great, Tub: the pipe for C is too wide at 300.0mm to speak at its pitch".to_string()
        ),
        "{w:?}"
    );
}

#[test]
fn following_the_suggested_grade_quiets_the_rank() {
    let base = GOOD.replace("compass = \"C-c''\"", "compass = \"C-g'''\"");
    for start in ["0.2", "0.45"] {
        let text = base.replace("cut_up = \"0.29\"", &format!("cut_up = \"{start}\""));
        let w = warnings(&text);
        let hint = w.last().unwrap();
        assert!(
            hint.starts_with("Great, Principal: try cut_up = \""),
            "{hint}"
        );
        let grade = hint.split('"').nth(1).unwrap();
        let fixed = text.replace(
            &format!("cut_up = \"{start}\""),
            &format!("cut_up = \"{grade}\""),
        );
        assert_eq!(
            warnings(&fixed),
            Vec::<String>::new(),
            "{start} then {grade}"
        );
    }
}

#[test]
fn a_grade_is_suggested_for_a_short_pedal_compass_too() {
    let text = r#"
[organ]
name = "x"

[[division]]
name = "Pedal"

[[division.stop]]
name = "Subbass"
footage = "16'"
construction = "stopped"
scale = "C 180mm, c 120mm, c' 78mm"
"#;
    let w = warnings(text);
    let hint = w.last().unwrap();
    let grade = hint.split('"').nth(1).unwrap();
    let fixed = text.replace("scale =", &format!("cut_up = \"{grade}\"\nscale ="));
    assert_eq!(warnings(&fixed), Vec::<String>::new(), "{grade}");
}
