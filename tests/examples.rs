//! Every example in `examples/` must load, check clean and go through
//! every command.

use std::path::{Path, PathBuf};

use fluewright::cli::{run, OK};
use fluewright::spec::Organ;

fn examples() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    files.sort();
    files
}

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

#[test]
fn there_are_examples() {
    assert!(examples().len() >= 3, "{:?}", examples());
}

#[test]
fn every_example_checks_clean() {
    for path in examples() {
        let p = path.to_str().unwrap();
        let (status, out, err) = fw(&["check", p]);
        assert_eq!(
            (status, out.as_str(), err.as_str()),
            (OK, "no warnings\n", ""),
            "{p}"
        );
    }
}

#[test]
fn every_example_goes_through_every_command() {
    for path in examples() {
        let p = path.to_str().unwrap();
        for args in [
            vec!["stoplist", p],
            vec!["wind", p],
            vec!["metal", p],
            vec!["tune", "--spec", p],
        ] {
            let (status, out, err) = fw(&args);
            assert_eq!((status, err.as_str()), (OK, ""), "{args:?}");
            assert!(!out.is_empty(), "{args:?}");
        }
        let organ = Organ::load(&path).unwrap();
        for d in &organ.divisions {
            let names = d
                .stops
                .iter()
                .map(|s| s.name.as_str())
                .chain(d.mixtures.iter().map(|m| m.name.as_str()));
            for name in names {
                for format in ["text", "csv", "json"] {
                    let (status, out, err) =
                        fw(&["schedule", p, &d.name, name, "--format", format]);
                    assert_eq!((status, err.as_str()), (OK, ""), "{p} {} {name}", d.name);
                    if format == "json" {
                        let doc: serde_json::Value = serde_json::from_str(&out).unwrap();
                        assert_eq!(doc["stop"], name);
                    }
                }
            }
        }
    }
}

#[test]
fn the_village_church_is_the_size_the_comments_say() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/village-church.toml");
    let organ = Organ::load(&path).unwrap();
    assert_eq!(organ.divisions.len(), 3);
    let pipes: usize = organ
        .divisions
        .iter()
        .map(|d| {
            d.stops
                .iter()
                .map(|s| organ.pipe_count(d, s))
                .sum::<usize>()
                + d.mixtures
                    .iter()
                    .map(|m| m.pipe_count(&d.compass))
                    .sum::<usize>()
        })
        .sum();
    assert_eq!(pipes, 658);
    let (_, out, _) = fw(&["stoplist", path.to_str().unwrap()]);
    assert!(out.ends_with("\n658 pipes\n"), "{out}");
}

#[test]
fn the_positive_is_at_low_pitch_in_kirnberger() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/baroque-positive.toml");
    let organ = Organ::load(&path).unwrap();
    assert_eq!(organ.tuning.a4, 415.0);
    assert_eq!(organ.tuning.temperament.name(), "kirnberger iii");
    let manual = &organ.divisions[0];
    assert_eq!(manual.compass.len(), 51);
    let terz = manual.stop("Terz").unwrap();
    assert_eq!(terz.compass.len(), 27);
}
