use fluewright::export::{csv_field, Schedule};
use fluewright::spec::Organ;

const ORGAN: &str = r#"
[organ]
name = "Chapel, with gallery"

[[division]]
name = "Choir, east"
compass = "C-c'"

[[division.stop]]
name = "Dulciana \"soft\""
footage = "8'"
scale = "-4 HT"
"#;

#[test]
fn csv_fields_are_quoted_only_when_they_must_be() {
    assert_eq!(csv_field("c'"), "c'");
    assert_eq!(csv_field("2 2/3'"), "2 2/3'");
    assert_eq!(csv_field("a,b"), "\"a,b\"");
    assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
    assert_eq!(csv_field("two\nlines"), "\"two\nlines\"");
}

#[test]
fn a_schedule_carries_its_stop_and_tuning() {
    let organ = Organ::from_toml(ORGAN).unwrap();
    let d = &organ.divisions[0];
    let s = Schedule::rank(&organ, d, &d.stops[0]).unwrap();
    assert_eq!(s.organ, "Chapel, with gallery");
    assert_eq!(s.division, "Choir, east");
    assert_eq!(s.stop, "Dulciana \"soft\"");
    assert_eq!(s.scale, "normal -4 HT");
    assert_eq!(s.compass, "C-c'");
    assert_eq!(s.wind_mm, 75.0);
    assert_eq!(s.tuning.temperament, "equal");
    assert_eq!(s.tuning.mutations, "pure");
    assert_eq!(s.pipes.len(), 25);
    let c = &s.pipes[0];
    assert_eq!((c.key.as_str(), c.midi), ("C", 36));
    assert_eq!(c.hz, 65.406);
    assert_eq!(c.half_tones, -4.0);
    let csv = s.to_csv();
    assert!(csv.starts_with(
        "key,midi,hz,length_mm,diameter_mm,mouth_mm,cut_up_mm,flue_mm,ising,flow_lpm,half_tones\nC,36,65.406,"
    ));
    assert_eq!(csv.lines().count(), 26);
    let json: serde_json::Value = serde_json::from_str(&s.to_json()).unwrap();
    assert_eq!(json["stop"], "Dulciana \"soft\"");
    assert_eq!(json["pipes"][24]["key"], "c'");
}

#[test]
fn numbers_are_rounded_to_what_they_are_good_for() {
    let organ = Organ::from_toml(ORGAN).unwrap();
    let d = &organ.divisions[0];
    let s = Schedule::rank(&organ, d, &d.stops[0]).unwrap();
    for r in &s.pipes {
        assert_eq!((r.length_mm * 10.0).round(), r.length_mm * 10.0);
        assert_eq!((r.hz * 1000.0).round() / 1000.0, r.hz);
        assert!(!r.half_tones.is_sign_negative() || r.half_tones != 0.0);
    }
}
