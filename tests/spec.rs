use std::path::Path;

use fluewright::pipe::Construction;
use fluewright::rank::{Compass, Mutations};
use fluewright::scale::Scale;
use fluewright::spec::{Organ, SpecError};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

const SMALL: &str = r#"
[organ]
name = "St Aidan, Lowfield"
builder = "Harrow and Pike"
pitch = 415
temperature = 16
temperament = "Werckmeister III"

[[division]]
name = "Great"
wind = "80mm"

[[division.stop]]
name = "Open Diapason"
footage = "8'"
scale = "normal +1"

[[division.stop]]
name = "Stopped Diapason"
footage = "8'"
construction = "stopped"
scale = "C 98mm, c 62mm, c' 39mm, c'' 25mm, c''' 16mm"
mouth = "1/5"
cut_up = "2/5"
flue = "1/120"
correction = 0.9

[[division.stop]]
name = "Twelfth"
footage = "2 2/3'"
scale = "-2 HT"

[[division.stop]]
name = "Cornet"
footage = "8'"
compass = "c'-g'''"

[[division]]
name = "Pedal"
wind = "3in"

[[division.stop]]
name = "Bourdon"
footage = "16'"
construction = "gedackt"
scale = "190mm halving on 19"
"#;

fn err(text: &str) -> SpecError {
    Organ::from_toml(text).unwrap_err()
}

fn with_stop(stop: &str) -> String {
    format!("[organ]\nname = \"x\"\n\n[[division]]\nname = \"Great\"\n\n[[division.stop]]\nname = \"Test\"\n{stop}\n")
}

#[test]
fn a_small_organ_reads() {
    let organ = Organ::from_toml(SMALL).unwrap();
    assert_eq!(organ.name, "St Aidan, Lowfield");
    assert_eq!(organ.builder.as_deref(), Some("Harrow and Pike"));
    assert!(close(organ.tuning.a4, 415.0, 1e-12));
    assert!(close(organ.tuning.celsius, 16.0, 1e-12));
    assert_eq!(organ.tuning.temperament.name(), "werckmeister iii");
    assert_eq!(organ.tuning.mutations, Mutations::Pure);
    assert_eq!(organ.divisions.len(), 2);
    assert_eq!(organ.stops().count(), 5);

    let great = organ.division("great").unwrap();
    assert_eq!(great.compass, Compass::manual());
    assert!(close(great.wind.mm_water(), 80.0, 1e-9));
    let sd = great.stop("STOPPED DIAPASON").unwrap();
    assert_eq!(sd.rank.construction, Construction::Stopped);
    assert!(matches!(sd.rank.scale, Scale::Table(_)));
    assert!(close(sd.rank.mouth.width, 0.2, 1e-12));
    assert!(close(sd.rank.mouth.cut_up.bass, 0.4, 1e-12));
    assert!(sd.rank.mouth.cut_up.is_flat());
    assert!(close(sd.rank.mouth.flue.treble, 1.0 / 120.0, 1e-12));
    assert_eq!(sd.rank.correction, Some(0.9));
    assert_eq!(great.stop("Cornet").unwrap().compass.len(), 32);
    assert_eq!(
        great.stop("Twelfth").unwrap().rank.scale,
        Scale::Normal { half_tones: -2.0 }
    );

    let pedal = organ.division("Pedal").unwrap();
    assert_eq!(pedal.compass, Compass::pedal());
    assert!(close(pedal.wind.inches_water(), 3.0, 1e-9));
    let bourdon = pedal.stop("bourdon").unwrap();
    assert_eq!(bourdon.rank.footage.to_string(), "16'");
    assert_eq!(bourdon.rank.construction, Construction::Stopped);
    assert!(organ.division("Swell").is_none());
    assert!(great.stop("Mixture").is_none());
}

#[test]
fn defaults_fill_what_is_left_out() {
    let organ = Organ::from_toml(&with_stop("footage = \"4'\"")).unwrap();
    assert!(close(organ.tuning.a4, 440.0, 1e-12));
    assert!(close(organ.tuning.celsius, 18.0, 1e-12));
    assert_eq!(organ.tuning.temperament.name(), "equal");
    let great = &organ.divisions[0];
    assert!(close(great.wind.mm_water(), 75.0, 1e-9));
    let s = &great.stops[0];
    assert_eq!(s.rank.construction, Construction::Open);
    assert_eq!(s.rank.scale, Scale::normal());
    assert_eq!(s.rank.correction, None);
    assert!(organ.builder.is_none());
}

#[test]
fn a_written_temperament_and_tempered_mutations() {
    let text = r#"
[organ]
name = "x"
mutations = "tempered"
temperament = { name = "mine", fifths = ["1/4 PC", "1/4 PC", "1/4 PC", "pure", "pure", "1/4 PC", "pure", "pure", "pure", "pure", "pure", "pure"] }

[[division]]
name = "Great"
"#;
    let organ = Organ::from_toml(text).unwrap();
    assert_eq!(organ.tuning.temperament.name(), "mine");
    assert_eq!(organ.tuning.mutations, Mutations::Tempered);
}

#[test]
fn syntax_errors_give_line_and_column() {
    let e = err("[organ]\nname = \"x\"\npitch = = 440\n");
    assert_eq!(e.place, "line 3, column 9");
    assert!(e.to_string().starts_with("line 3, column 9: "), "{e}");
    let e = err("[organ]\nname = \"x\"\ncolour = \"red\"\n");
    assert_eq!(e.place, "line 3, column 1");
    assert!(
        e.message.contains("unknown field `colour`"),
        "{}",
        e.message
    );
    let e = err("[[division]]\nname = \"Great\"\n");
    assert!(e.message.contains("missing field `organ`"), "{}", e.message);
}

#[test]
fn field_errors_name_the_stop_and_the_field() {
    for (stop, want) in [
        (
            "footage = \"2.667'\"",
            "Great, Test: footage: cannot read \"2.667'\" as a footage; write it like 8', 2 2/3' or 1-3/5'",
        ),
        (
            "footage = \"8'\"\nconstruction = \"conical\"",
            "Great, Test: construction: \"conical\" is neither open nor stopped",
        ),
        (
            "footage = \"8'\"\nscale = \"148mm halving 40\"",
            "Great, Test: scale: a scale must halve somewhere from the 9th to the 30th pipe, not the 40th",
        ),
        (
            "footage = \"8'\"\nmouth = \"5/4\"",
            "Great, Test: mouth: cannot read \"5/4\" as a part; write a fraction such as 1/4 or 2/9",
        ),
        (
            "footage = \"8'\"\ncut_up = \"x\"",
            "Great, Test: cut_up: cannot read \"x\" as a part; write a fraction such as 1/4 or 2/9",
        ),
        (
            "footage = \"8'\"\nflue = \"1/10\"",
            "Great, Test: flue: a flue wider than a twentieth of the mouth is a slot, not a flue",
        ),
        (
            "footage = \"8'\"\nflue = \"1/120 to 1/15\"",
            "Great, Test: flue: a flue wider than a twentieth of the mouth is a slot, not a flue",
        ),
        (
            "footage = \"8'\"\nflue = \"thin\"",
            "Great, Test: flue: cannot read \"thin\" as a part; write a fraction such as 1/4 or 2/9",
        ),
        (
            "footage = \"8'\"\ncorrection = 9.0",
            "Great, Test: correction: 9 diameters is outside 0 to 4",
        ),
        (
            "footage = \"8'\"\ncompass = \"C-c''''\"",
            "Great, Test: compass: C-c'''' runs outside the division's C-g'''",
        ),
        (
            "footage = \"8'\"\ncompass = \"c'\"",
            "Great, Test: compass: cannot read \"c'\" as a compass; write it like C-g'''",
        ),
    ] {
        assert_eq!(err(&with_stop(stop)).to_string(), want);
    }
}

#[test]
fn organ_level_errors() {
    let base = "[[division]]\nname = \"Great\"\n";
    for (organ, want) in [
        (
            "pitch = 500",
            "organ: pitch: a' = 500 is outside 380 to 480 hertz",
        ),
        (
            "temperature = 55",
            "organ: temperature: 55 degrees is outside -10 to 40",
        ),
        (
            "temperament = \"bossart\"",
            "organ: temperament: no temperament is called \"bossart\"",
        ),
        (
            "temperament = { name = \"t\", fifths = [\"pure\"] }",
            "organ: temperament: a temperament has 12 fifths, not 1",
        ),
        (
            "mutations = \"sweet\"",
            "organ: mutations: \"sweet\" is neither pure nor tempered",
        ),
    ] {
        let text = format!("[organ]\nname = \"x\"\n{organ}\n\n{base}");
        assert_eq!(err(&text).to_string(), want, "{organ}");
    }
    assert_eq!(
        err("[organ]\nname = \"x\"\n").to_string(),
        "organ: division: the organ has no divisions"
    );
    let twice = format!("[organ]\nname = \"x\"\n\n{base}\n{base}");
    assert_eq!(
        err(&twice).to_string(),
        "Great: name: there are two divisions of this name"
    );
    let dup = with_stop("footage = \"8'\"\n\n[[division.stop]]\nname = \"TEST\"\nfootage = \"4'\"");
    assert_eq!(
        err(&dup).to_string(),
        "Great, TEST: name: the division has two stops of this name"
    );
    let wind = "[organ]\nname = \"x\"\n\n[[division]]\nname = \"Great\"\nwind = \"high\"\n";
    assert!(err(wind)
        .to_string()
        .starts_with("Great: wind: cannot read \"high\""));
    let compass = "[organ]\nname = \"x\"\n\n[[division]]\nname = \"Great\"\ncompass = \"g'''-C\"\n";
    assert_eq!(
        err(compass).to_string(),
        "Great: compass: the compass g'''-C runs downwards"
    );
}

#[test]
fn files_are_read_and_named_in_errors() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/testdata");
    let organ = Organ::load(&dir.join("lowfield.toml")).unwrap();
    assert_eq!(organ.name, "St Aidan, Lowfield");
    let missing = Organ::load(&dir.join("nowhere.toml")).unwrap_err();
    assert!(missing.file.as_deref().unwrap().ends_with("nowhere.toml"));
    assert!(missing.place.is_empty());
    let broken = Organ::load(&dir.join("broken.toml")).unwrap_err();
    assert!(
        broken
            .to_string()
            .contains("broken.toml: line 7, column 1: "),
        "{broken}"
    );
}

const MIXTURE: &str = r#"
[organ]
name = "x"

[[division]]
name = "Great"

[[division.stop]]
name = "Principal"
footage = "8'"

[[division.mixture]]
name = "Mixture IV"
scale = "-1 HT"
cut_up = "2/7"
breaks = [
  { from = "C", ranks = ["1 1/3'", "1'", "2/3'", "1/2'"] },
  { from = "c", ranks = ["2'", "1 1/3'", "1'", "2/3'"] },
  { from = "c'", ranks = ["2 2/3'", "2'", "1 1/3'", "1'"] },
  { from = "c''", ranks = ["4'", "2 2/3'", "2'", "1 1/3'"] },
]
"#;

#[test]
fn mixtures_read_with_their_breaks() {
    let organ = Organ::from_toml(MIXTURE).unwrap();
    let great = &organ.divisions[0];
    assert_eq!(great.mixtures.len(), 1);
    let m = &great.mixtures[0];
    assert_eq!(m.name, "Mixture IV");
    assert_eq!(m.ranks_label(), "IV");
    assert_eq!(m.sections.len(), 4);
    assert_eq!(m.scale, Scale::Normal { half_tones: -1.0 });
    assert!(close(m.mouth.cut_up.at(30), 2.0 / 7.0, 1e-12));
    assert!(close(m.mouth.width, 0.25, 1e-12));
    assert_eq!(m.correction, None);
}

#[test]
fn mixture_errors_name_the_mixture() {
    for (from, to, want) in [
        (
            "{ from = \"C\", ranks = [\"1 1/3'\", \"1'\", \"2/3'\", \"1/2'\"] }",
            "{ from = \"C\", ranks = [\"1'\", \"1 1/3'\"] }",
            "Great, Mixture IV: breaks: the section from C must list each footage once, longest first",
        ),
        (
            "{ from = \"c\",",
            "{ from = \"h\",",
            "Great, Mixture IV: breaks: \"h\" does not start with a note letter",
        ),
        (
            "\"1/2'\"",
            "\"1/2.5'\"",
            "Great, Mixture IV: breaks: cannot read \"1/2.5'\" as a footage; write it like 8', 2 2/3' or 1-3/5'",
        ),
        (
            "scale = \"-1 HT\"",
            "scale = \"C 40mm, c 30mm\"",
            "Great, Mixture IV: breaks: a mixture scale must be the normal scale or so many half tones from it",
        ),
        (
            "scale = \"-1 HT\"",
            "scale = \"narrow\"",
            "Great, Mixture IV: scale: cannot read \"narrow\" as a scale; write normal, normal +2, -1.5 HT or 148mm halving on 17",
        ),
        (
            "cut_up = \"2/7\"",
            "correction = -1.0",
            "Great, Mixture IV: correction: -1 diameters is outside 0 to 4",
        ),
        (
            "name = \"Mixture IV\"",
            "name = \"principal\"",
            "Great, principal: name: the division has two stops of this name",
        ),
    ] {
        let text = MIXTURE.replacen(from, to, 1);
        assert_ne!(text, MIXTURE, "{from}");
        assert_eq!(err(&text).to_string(), want);
    }
}

#[test]
fn graded_cut_ups_and_flues_read() {
    let text = "[organ]\nname = \"x\"\n\n[[division]]\nname = \"Great\"\n\n[[division.stop]]\nname = \"P\"\nfootage = \"8'\"\ncut_up = \"1/3 to 1/5\"\nflue = \"1/120 to 1/90\"\n";
    let organ = Organ::from_toml(text).unwrap();
    let m = organ.divisions[0].stops[0].rank.mouth;
    assert!(close(m.cut_up.bass, 1.0 / 3.0, 1e-12));
    assert!(close(m.cut_up.treble, 0.2, 1e-12));
    assert!(close(m.flue.treble, 1.0 / 90.0, 1e-12));
}

#[test]
fn stops_and_mixtures_are_found_by_one_name_lookup() {
    use fluewright::spec::Voice;
    let organ = Organ::from_toml(MIXTURE).unwrap();
    let great = &organ.divisions[0];
    assert!(matches!(great.voice("principal"), Some(Voice::Rank(_))));
    assert!(matches!(great.voice("MIXTURE IV"), Some(Voice::Mixture(_))));
    assert_eq!(great.voice("mixture iv").unwrap().name(), "Mixture IV");
    assert!(great.voice("Trumpet").is_none());
    let names: Vec<&str> = great.voices().map(|v| v.name()).collect();
    assert_eq!(names, ["Principal", "Mixture IV"]);
}
