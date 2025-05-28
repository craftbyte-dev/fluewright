use fluewright::footage::Footage;
use fluewright::metal::Making;
use fluewright::mixture::{roman, Mixture, MixtureError, Section};
use fluewright::pitch::Note;
use fluewright::rank::{Compass, Tuning};
use fluewright::scale::Scale;
use fluewright::voicing::Mouth;
use fluewright::wind::Pressure;

const WIND: Pressure = Pressure::from_mm_water(75.0);

fn note(s: &str) -> Note {
    s.parse().unwrap()
}

fn section(from: &str, ranks: &[&str]) -> Section {
    Section {
        from: note(from),
        ranks: ranks
            .iter()
            .map(|r| r.parse::<Footage>().unwrap())
            .collect(),
    }
}

fn mixture(sections: Vec<Section>) -> Mixture {
    Mixture {
        name: "Mixture".into(),
        sections,
        scale: Scale::Normal { half_tones: -1.0 },
        mouth: Mouth::default(),
        correction: None,
        making: Making::default(),
    }
}

fn four_rank() -> Mixture {
    mixture(vec![
        section("C", &["1 1/3'", "1'", "2/3'", "1/2'"]),
        section("c", &["2'", "1 1/3'", "1'", "2/3'"]),
        section("c'", &["2 2/3'", "2'", "1 1/3'", "1'"]),
        section("c''", &["4'", "2 2/3'", "2'", "1 1/3'"]),
    ])
}

#[test]
fn roman_numerals_for_rank_counts() {
    for (n, r) in [
        (1, "I"),
        (2, "II"),
        (3, "III"),
        (4, "IV"),
        (5, "V"),
        (6, "VI"),
        (8, "VIII"),
        (9, "IX"),
        (12, "XII"),
        (0, ""),
    ] {
        assert_eq!(roman(n), r);
    }
}

#[test]
fn a_four_rank_mixture_checks_and_counts() {
    let m = four_rank();
    let compass = Compass::manual();
    assert_eq!(m.check(&compass), Ok(()));
    assert_eq!(m.rank_count(), (4, 4));
    assert_eq!(m.ranks_label(), "IV");
    assert_eq!(m.pipe_count(&compass), 224);
    assert_eq!(m.section_at(note("B")).unwrap().from, note("C"));
    assert_eq!(m.section_at(note("c")).unwrap().from, note("c"));
    assert_eq!(m.section_at(note("g'''")).unwrap().from, note("c''"));
    assert_eq!(m.sections[2].to_string(), "c': 2 2/3' 2' 1 1/3' 1'");
}

#[test]
fn breaks_show_each_row_falling_back() {
    let m = four_rank();
    let breaks = m.breaks();
    assert_eq!(breaks.len(), 3);
    assert_eq!(breaks[0].at, note("c"));
    let first = &breaks[0].changes[0];
    assert_eq!(first.before.unwrap().to_string(), "1 1/3'");
    assert_eq!(first.after.unwrap().to_string(), "2'");
    // The 1 1/3 foot row drops a fifth to 2 foot.
    assert!((first.semitones().unwrap() + 7.02).abs() < 0.01);
    // The 1 foot row drops a fourth to 1 1/3.
    assert!((breaks[0].changes[1].semitones().unwrap() + 4.98).abs() < 0.01);
}

#[test]
fn a_growing_mixture_is_labelled_with_its_range() {
    let m = mixture(vec![
        section("C", &["1 1/3'", "1'", "2/3'"]),
        section("c'", &["2 2/3'", "2'", "1 1/3'", "1'"]),
        section("c''", &["4'", "2 2/3'", "2'", "1 1/3'", "1'"]),
    ]);
    assert_eq!(m.ranks_label(), "III-V");
    let b = &m.breaks()[0];
    assert_eq!(b.changes.len(), 4);
    assert_eq!(b.changes[3].before, None);
    assert_eq!(b.changes[3].semitones(), None);
    assert_eq!(m.pipe_count(&Compass::manual()), 24 * 3 + 12 * 4 + 20 * 5);
}

#[test]
fn pipes_go_key_by_key_and_row_by_row() {
    let m = four_rank();
    let tuning = Tuning::default();
    let pipes = m.pipes(&Compass::manual(), &tuning, WIND).unwrap();
    assert_eq!(pipes.len(), 224);
    assert_eq!(pipes[0].row, 0);
    assert_eq!(pipes[0].footage.to_string(), "1 1/3'");
    assert_eq!(pipes[3].footage.to_string(), "1/2'");
    assert_eq!(pipes[4].pipe.key, note("C#"));
    // At the break the first row's pipe sounds a fifth lower than the
    // key below it would suggest.
    let b = &pipes[11 * 4];
    let c = &pipes[12 * 4];
    assert_eq!(b.pipe.key, note("B"));
    assert_eq!(c.pipe.key, note("c"));
    assert!(c.pipe.hz < b.pipe.hz);
    // Every 2 foot pipe of the mixture is the pipe a 2 foot rank on the
    // same scale would have.
    let two = pipes
        .iter()
        .find(|p| p.footage.to_string() == "2'" && p.pipe.key == note("c'"))
        .unwrap();
    assert_eq!(two.row, 1);
    assert!(two.pipe.half_tones + 1.0 < 1e-9 && two.pipe.half_tones + 1.0 > -1e-9);
}

#[test]
fn bad_compositions_are_refused() {
    let compass = Compass::manual();
    assert_eq!(
        mixture(vec![]).check(&compass),
        Err(MixtureError::NoSections)
    );
    assert_eq!(
        mixture(vec![section("C", &[])]).check(&compass),
        Err(MixtureError::EmptySection(note("C")))
    );
    assert_eq!(
        mixture(vec![section("c", &["2'"])]).check(&compass),
        Err(MixtureError::StartsLate {
            from: note("c"),
            low: note("C")
        })
    );
    assert_eq!(
        mixture(vec![section("C", &["2'"]), section("C", &["4'"])]).check(&compass),
        Err(MixtureError::OutOfOrder(note("C")))
    );
    assert_eq!(
        mixture(vec![section("C", &["1'", "2'"])]).check(&compass),
        Err(MixtureError::Order(note("C")))
    );
    assert_eq!(
        mixture(vec![section("C", &["1'", "1'"])]).check(&compass),
        Err(MixtureError::Order(note("C")))
    );
    let err = mixture(vec![section("C", &["1/8'"])])
        .check(&compass)
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        "the 1/8' rank would sound above the top of the range at g'''; break it back lower"
    );
    let mut tabled = four_rank();
    tabled.scale = "150mm halving 17".parse().unwrap();
    assert_eq!(tabled.check(&compass), Err(MixtureError::Scale));
    assert!(tabled.pipes(&compass, &Tuning::default(), WIND).is_err());
}

#[test]
fn a_shorter_compass_ends_the_last_section_early() {
    let m = mixture(vec![section("C", &["1'"]), section("c", &["2'"])]);
    let short: Compass = "C-f".parse().unwrap();
    assert_eq!(m.check(&short), Ok(()));
    assert_eq!(m.pipe_count(&short), 18);
}
