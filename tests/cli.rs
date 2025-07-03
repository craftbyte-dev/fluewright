use std::path::{Path, PathBuf};
use std::process::Command;

use fluewright::cli::{run, FAILED, OK, USAGE};

fn testdata(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/testdata")
        .join(name)
}

/// Runs the command line and returns the status, standard output and
/// standard error.
fn fw(args: &[&str]) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let argv = std::iter::once("fluewright").chain(args.iter().copied());
    let status = run(argv, &mut out, &mut err);
    (
        status,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

/// Compares `got` with a golden file, or rewrites the file when
/// `FLUEWRIGHT_UPDATE` is set.
fn golden(name: &str, got: &str) {
    let path = testdata(name);
    if std::env::var_os("FLUEWRIGHT_UPDATE").is_some() {
        std::fs::write(&path, got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert_eq!(got, want, "output differs from {name}");
}

fn spec() -> String {
    testdata("lowfield.toml").display().to_string()
}

#[test]
fn stoplist_of_a_small_organ() {
    let (status, out, err) = fw(&["stoplist", &spec()]);
    assert_eq!((status, err.as_str()), (OK, ""));
    golden("stoplist-lowfield.txt", &out);
}

#[test]
fn schedule_of_a_mutation() {
    let (status, out, err) = fw(&["schedule", &spec(), "great", "TWELFTH"]);
    assert_eq!((status, err.as_str()), (OK, ""));
    golden("schedule-twelfth.txt", &out);
}

#[test]
fn schedule_of_a_short_stop_starts_at_its_compass() {
    let (status, out, _) = fw(&["schedule", &spec(), "Great", "Cornet"]);
    assert_eq!(status, OK);
    let first = out.lines().nth(4).unwrap();
    assert!(first.starts_with("c'  "), "{first}");
    assert_eq!(out.lines().count(), 4 + 32);
}

#[test]
fn schedule_of_a_mixture_shows_rows_and_footages() {
    let (status, out, err) = fw(&[
        "schedule",
        testdata("mixture.toml").to_str().unwrap(),
        "Great",
        "mixture iv",
    ]);
    assert_eq!((status, err.as_str()), (OK, ""));
    golden("schedule-mixture.txt", &out);
}

#[test]
fn temperaments_table() {
    let (status, out, _) = fw(&["temperaments"]);
    assert_eq!(status, OK);
    golden("temperaments.txt", &out);
    assert!(!out.contains("-0.0"));
}

#[test]
fn missing_divisions_and_stops_list_what_there_is() {
    let (status, out, err) = fw(&["schedule", &spec(), "Swell", "Gamba"]);
    assert_eq!((status, out.as_str()), (FAILED, ""));
    assert_eq!(
        err,
        "fluewright: the organ has no division called \"Swell\"; it has Great, Pedal\n"
    );
    let (status, _, err) = fw(&["schedule", &spec(), "Pedal", "Violone"]);
    assert_eq!(status, FAILED);
    assert_eq!(
        err,
        "fluewright: the Pedal has no stop called \"Violone\"; it has Bourdon\n"
    );
}

#[test]
fn a_bad_specification_fails_with_its_place() {
    let broken = testdata("broken.toml");
    let (status, _, err) = fw(&["stoplist", broken.to_str().unwrap()]);
    assert_eq!(status, FAILED);
    assert!(err.starts_with("fluewright: "), "{err}");
    assert!(err.contains("broken.toml: line 7, column 1: "), "{err}");
}

#[test]
fn usage_mistakes_exit_two() {
    let (status, out, err) = fw(&["stoplist"]);
    assert_eq!((status, out.as_str()), (USAGE, ""));
    assert!(err.contains("<SPEC>"), "{err}");
    let (status, _, err) = fw(&["tune-everything"]);
    assert_eq!(status, USAGE);
    assert!(err.contains("unrecognized subcommand"), "{err}");
}

#[test]
fn help_and_version_go_to_standard_output() {
    let (status, out, err) = fw(&["--help"]);
    assert_eq!((status, err.as_str()), (OK, ""));
    assert!(out.contains("stoplist"));
    assert!(out.contains("Print the pipe schedule of one stop"));
    let (status, out, _) = fw(&["--version"]);
    assert_eq!(status, OK);
    assert_eq!(out, format!("fluewright {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
fn the_binary_exits_with_the_status() {
    let bin = env!("CARGO_BIN_EXE_fluewright");
    let ok = Command::new(bin)
        .args(["stoplist", &spec()])
        .output()
        .unwrap();
    assert_eq!(ok.status.code(), Some(OK));
    assert!(String::from_utf8_lossy(&ok.stdout).starts_with("St Aidan, Lowfield\n"));
    let bad = Command::new(bin)
        .args(["stoplist", "no-such.toml"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(FAILED));
    let usage = Command::new(bin).output().unwrap();
    assert_eq!(usage.status.code(), Some(USAGE));
}

#[test]
fn tuning_card_for_a_named_temperament() {
    let (status, out, err) = fw(&["tune", "--temperament", "werckmeister iii"]);
    assert_eq!((status, err.as_str()), (OK, ""));
    golden("tune-werckmeister.txt", &out);
}

#[test]
fn tuning_card_from_a_specification_with_a_pitch_override() {
    let (status, out, _) = fw(&["tune", "--spec", &spec(), "-p", "430", "--from", "c'"]);
    assert_eq!(status, OK);
    let first = out.lines().next().unwrap();
    assert_eq!(first, "werckmeister iii, a' = 430 Hz, bearing from c'");
    let a = out.lines().find(|l| l.starts_with("a' ")).unwrap();
    assert!(a.contains(" 430.000 "), "{a}");
    assert!(a.ends_with("  +0.0c"), "{a}");
    let (_, plain, _) = fw(&["tune", "--spec", &spec()]);
    assert!(plain.starts_with("werckmeister iii, a' = 415 Hz, bearing from f\n"));
}

#[test]
fn tuning_mistakes_are_reported() {
    for (args, want) in [
        (
            vec!["tune", "-t", "bossart"],
            "fluewright: no temperament is called \"bossart\"\n",
        ),
        (
            vec!["tune", "-p", "512"],
            "fluewright: a' = 512 is outside 380 to 480 hertz\n",
        ),
        (
            vec!["tune", "--from", "h"],
            "fluewright: \"h\" does not start with a note letter\n",
        ),
        (
            vec!["tune", "--from", "c''''''"],
            "fluewright: a bearing cannot start as high as c''''''\n",
        ),
    ] {
        let (status, out, err) = fw(&args);
        assert_eq!((status, out.as_str()), (FAILED, ""), "{args:?}");
        assert_eq!(err, want);
    }
    let (status, _, _) = fw(&["tune", "-p", "high"]);
    assert_eq!(status, USAGE);
}

#[test]
fn schedules_as_csv() {
    let (status, out, err) = fw(&["schedule", &spec(), "Great", "Twelfth", "--format", "csv"]);
    assert_eq!((status, err.as_str()), (OK, ""));
    golden("schedule-twelfth.csv", &out);
    let (_, mixture, _) = fw(&[
        "schedule",
        testdata("mixture.toml").to_str().unwrap(),
        "Great",
        "Mixture IV",
        "-f",
        "csv",
    ]);
    let mut lines = mixture.lines();
    assert_eq!(
        lines.next(),
        Some("key,midi,hz,length_mm,diameter_mm,mouth_mm,cut_up_mm,flue_mm,ising,flow_lpm,half_tones,row,footage")
    );
    assert_eq!(
        lines.next(),
        Some("C,36,392.438,371.1,38.8,30.5,8.7,0.31,1.91,12.6,-1.00,1,1 1/3'")
    );
    assert_eq!(mixture.lines().count(), 1 + 224);
}

#[test]
fn schedules_as_json() {
    let (status, out, _) = fw(&["schedule", &spec(), "pedal", "bourdon", "-f", "json"]);
    assert_eq!(status, OK);
    golden("schedule-bourdon.json", &out);
    let doc: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(doc["organ"], "St Aidan, Lowfield");
    assert_eq!(doc["size"], "16'");
    assert_eq!(doc["construction"], "stopped");
    assert_eq!(doc["tuning"]["a4"], 415.0);
    assert_eq!(doc["pipes"].as_array().unwrap().len(), 30);
    assert_eq!(doc["pipes"][0]["key"], "C");
    assert!(doc["pipes"][0].get("row").is_none());

    let (_, mixture, _) = fw(&[
        "schedule",
        testdata("mixture.toml").to_str().unwrap(),
        "Great",
        "Mixture IV",
        "--format=json",
    ]);
    let doc: serde_json::Value = serde_json::from_str(&mixture).unwrap();
    assert_eq!(doc["size"], "IV");
    assert_eq!(doc["pipes"][4]["row"], 1);
    assert_eq!(doc["pipes"][4]["footage"], "1 1/3'");
}

#[test]
fn an_unknown_format_is_a_usage_mistake() {
    let (status, _, err) = fw(&["schedule", &spec(), "Great", "Twelfth", "-f", "xml"]);
    assert_eq!(status, USAGE);
    assert!(err.contains("[possible values: text, csv, json]"), "{err}");
}

#[test]
fn wind_and_the_blower() {
    let (status, out, err) = fw(&["wind", &spec()]);
    assert_eq!((status, err.as_str()), (OK, ""));
    golden("wind-lowfield.txt", &out);
    let (_, more, _) = fw(&["wind", &spec(), "--notes", "20", "--pedal-notes", "4"]);
    assert!(more.contains("chords of 20 notes on the manuals and 4 in the pedal"));
    let blower = |text: &str| -> f64 {
        let line = text.lines().find(|l| l.starts_with("blower: ")).unwrap();
        line[8..]
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap()
    };
    assert!(blower(&more) > blower(&out));
}

#[test]
fn wind_for_a_mixture_holds_the_chord_on_every_row() {
    let path = testdata("mixture.toml");
    let (status, out, _) = fw(&["wind", path.to_str().unwrap(), "--notes", "1"]);
    assert_eq!(status, OK);
    let line = out
        .lines()
        .find(|l| l.trim_start().starts_with("Mixture IV"))
        .unwrap();
    let held: f64 = line.split_whitespace().nth(4).unwrap().parse().unwrap();
    let organ = fluewright::spec::Organ::load(&path).unwrap();
    let d = &organ.divisions[0];
    let pipes = d.mixtures[0]
        .pipes(&d.compass, &organ.tuning, d.wind)
        .unwrap();
    let bottom: f64 = pipes[..4].iter().map(|p| p.pipe.flow).sum();
    assert_eq!(held, bottom.round());
}

#[test]
fn borrowed_stops_in_the_stop_list_and_schedules() {
    let unit = testdata("unit.toml");
    let path = unit.to_str().unwrap();
    let (status, out, err) = fw(&["stoplist", path]);
    assert_eq!((status, err.as_str()), (OK, ""));
    golden("stoplist-unit.txt", &out);
    let (status, out, _) = fw(&["schedule", path, "Pedal", "Subbass"]);
    assert_eq!(status, OK);
    assert!(
        out.contains("\nextended to C-f'' for Pedal, Bass Flute 8'\n"),
        "{out}"
    );
    let (_, flute, _) = fw(&["schedule", path, "Pedal", "Bass Flute"]);
    assert!(flute.contains("\npipes of Pedal, Subbass 16'\n"), "{flute}");
    let (_, wind, _) = fw(&["wind", path]);
    assert!(!wind.contains("Bass Flute"));
    let (_, json, _) = fw(&["schedule", path, "Pedal", "Subbass", "-f", "json"]);
    let doc: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(doc["compass"], "C-f''");
    assert_eq!(doc["pipes"].as_array().unwrap().len(), 42);
}

#[test]
fn check_lists_warnings_and_fails_when_there_are_any() {
    let (status, out, err) = fw(&["check", &spec()]);
    assert_eq!(status, FAILED);
    assert_eq!(err, "fluewright: 10 warnings\n");
    golden("check-lowfield.txt", &out);
    let quiet = testdata("quiet.toml");
    let (status, out, err) = fw(&["check", quiet.to_str().unwrap()]);
    assert_eq!(
        (status, out.as_str(), err.as_str()),
        (OK, "no warnings\n", "")
    );
    let one = testdata("one-warning.toml");
    let (status, _, err) = fw(&["check", one.to_str().unwrap()]);
    assert_eq!((status, err.as_str()), (FAILED, "fluewright: 1 warning\n"));
}

#[test]
fn metal_for_every_stop_with_pipes() {
    let (status, out, err) = fw(&["metal", &spec()]);
    assert_eq!((status, err.as_str()), (OK, ""));
    golden("metal-lowfield.txt", &out);
    let unit = testdata("unit.toml");
    let (_, out, _) = fw(&["metal", unit.to_str().unwrap()]);
    assert!(!out.contains("Bass Flute"));
    assert!(
        out.contains("  Subbass                50% tin      42 pipes"),
        "{out}"
    );
}

#[test]
fn drift_from_cold_to_warm() {
    let (status, out, err) = fw(&["drift", &spec()]);
    assert_eq!((status, err.as_str()), (OK, ""));
    golden("drift-lowfield.txt", &out);
    let tuned = out.lines().find(|l| l.ends_with("  tuned")).unwrap();
    assert_eq!(tuned, "   16.0    +0.0   415.00  tuned");
    let (_, few, _) = fw(&[
        "drift",
        &spec(),
        "--low",
        "-4",
        "--high",
        "4",
        "--step",
        "4",
    ]);
    let rows: Vec<&str> = few.lines().skip(3).collect();
    assert_eq!(rows.len(), 3, "{few}");
    assert!(rows[0].starts_with("   -4.0   -"), "{}", rows[0]);
}

#[test]
fn drift_refuses_odd_ranges() {
    for (args, want) in [
        (
            vec!["--low", "-40"],
            "fluewright: temperatures must be within -20 to 45 degrees\n",
        ),
        (
            vec!["--high", "50"],
            "fluewright: temperatures must be within -20 to 45 degrees\n",
        ),
        (
            vec!["--low", "20", "--high", "10"],
            "fluewright: 10 degrees is colder than 20\n",
        ),
        (
            vec!["--step", "0"],
            "fluewright: a step of 0 degrees is not between 0 and 20\n",
        ),
    ] {
        let s = spec();
        let mut all = vec!["drift", s.as_str()];
        all.extend(args.iter().copied());
        let (status, _, err) = fw(&all);
        assert_eq!((status, err.as_str()), (FAILED, want), "{args:?}");
    }
}

#[test]
fn stop_lists_as_csv_and_json() {
    let unit = testdata("unit.toml");
    let path = unit.to_str().unwrap();
    let (status, csv, err) = fw(&["stoplist", path, "--format", "csv"]);
    assert_eq!((status, err.as_str()), (OK, ""));
    golden("stoplist-unit.csv", &csv);
    let (status, json, _) = fw(&["stoplist", &spec(), "-f", "json"]);
    assert_eq!(status, OK);
    let doc: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(doc["organ"], "St Aidan, Lowfield");
    assert_eq!(doc["builder"], "Harrow and Pike");
    assert_eq!(doc["pipes"], 230);
    let stops = doc["stops"].as_array().unwrap();
    assert_eq!(stops.len(), 5);
    assert_eq!(stops[3]["name"], "Cornet");
    assert_eq!(stops[3]["compass"], "c'-g'''");
    assert_eq!(stops[3]["pipes"], 32);
    assert!(stops[0].get("from").is_none());
    let (_, unit_json, _) = fw(&["stoplist", path, "-f", "json"]);
    let doc: serde_json::Value = serde_json::from_str(&unit_json).unwrap();
    assert!(doc.get("builder").is_none());
    assert_eq!(doc["stops"][1]["kind"], "borrowed");
    assert_eq!(doc["stops"][1]["from"], "Manual, Principal");
    assert_eq!(doc["stops"][1]["scale"], "");
}

#[test]
fn a_mixture_in_the_stop_list_data() {
    let path = testdata("mixture.toml");
    let (_, json, _) = fw(&["stoplist", path.to_str().unwrap(), "-f", "json"]);
    let doc: serde_json::Value = serde_json::from_str(&json).unwrap();
    let m = &doc["stops"][1];
    assert_eq!(
        (m["kind"].as_str(), m["size"].as_str()),
        (Some("mixture"), Some("IV"))
    );
    assert_eq!(m["pipes"], 224);
    assert_eq!(doc["pipes"], 56 + 224);
}
