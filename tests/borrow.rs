use fluewright::spec::{Organ, SpecError};

const ORGAN: &str = r#"
[organ]
name = "Unit chamber organ"

[[division]]
name = "Manual"
compass = "C-g'''"

[[division.stop]]
name = "Principal"
footage = "8'"

[[division.stop]]
name = "Octave"
footage = "4'"
borrow = "Principal"

[[division]]
name = "Pedal"
wind = "90mm"

[[division.stop]]
name = "Subbass"
footage = "16'"
construction = "stopped"
scale = "C 180mm, c 120mm, c' 78mm"

[[division.stop]]
name = "Bass Flute"
footage = "8'"
borrow = "Subbass"

[[division.stop]]
name = "Principal"
footage = "8'"
borrow = "Principal"
borrow_division = "Manual"
"#;

fn organ() -> Organ {
    Organ::from_toml(ORGAN).unwrap()
}

fn err(text: &str) -> SpecError {
    Organ::from_toml(text).unwrap_err()
}

#[test]
fn borrowed_stops_find_their_source_and_shift() {
    let o = organ();
    let manual = o.division("Manual").unwrap();
    let octave = manual.stop("Octave").unwrap();
    let b = octave.borrow.as_ref().unwrap();
    assert_eq!(
        (b.division.as_str(), b.stop.as_str(), b.shift),
        ("Manual", "Principal", 12)
    );
    let pedal = o.division("Pedal").unwrap();
    let flute = pedal.stop("Bass Flute").unwrap();
    assert_eq!(flute.borrow.as_ref().unwrap().shift, 12);
    let transmitted = pedal.stop("Principal").unwrap();
    let t = transmitted.borrow.as_ref().unwrap();
    assert_eq!((t.division.as_str(), t.shift), ("Manual", 0));
    assert!(!pedal.stop("Subbass").unwrap().is_borrowed());
}

#[test]
fn a_source_rank_is_extended_for_its_borrowers() {
    let o = organ();
    let manual = o.division("Manual").unwrap();
    let principal = manual.stop("Principal").unwrap();
    // The 4 foot needs twelve pipes above g'''.
    assert_eq!(o.extent(manual, principal).to_string(), "C-g''''");
    assert_eq!(o.pipe_count(manual, principal), 68);
    assert_eq!(o.pipe_count(manual, manual.stop("Octave").unwrap()), 0);
    let pedal = o.division("Pedal").unwrap();
    let subbass = pedal.stop("Subbass").unwrap();
    assert_eq!(o.extent(pedal, subbass).to_string(), "C-f''");
    assert_eq!(o.pipe_count(pedal, subbass), 42);
    let borrowers: Vec<&str> = o
        .borrowers(manual, principal)
        .map(|(_, s)| s.name.as_str())
        .collect();
    assert_eq!(borrowers, ["Octave", "Principal"]);
}

#[test]
fn a_borrowed_stop_plays_the_source_pipes_an_octave_up() {
    let o = organ();
    let pedal = o.division("Pedal").unwrap();
    let subbass = o.pipes(pedal, pedal.stop("Subbass").unwrap()).unwrap();
    let flute = o.pipes(pedal, pedal.stop("Bass Flute").unwrap()).unwrap();
    assert_eq!(subbass.len(), 42);
    assert_eq!(flute.len(), 30);
    assert_eq!(flute[0].key.to_string(), "C");
    assert_eq!(flute[0].diameter, subbass[12].diameter);
    assert_eq!(flute[0].length, subbass[12].length);
    assert_eq!(flute[29].hz, subbass[41].hz);
    // A transmission plays the manual pipes where they stand, so they
    // keep the manual wind rather than the pedal's.
    let manual = o.division("Manual").unwrap();
    let own = o.pipes(manual, manual.stop("Principal").unwrap()).unwrap();
    let sent = o.pipes(pedal, pedal.stop("Principal").unwrap()).unwrap();
    assert_eq!(sent[0].ising, own[0].ising);
    assert_eq!(sent[29].hz, own[29].hz);
}

#[test]
fn borrowing_mistakes_are_refused() {
    let replace = |from: &str, to: &str| {
        let text = ORGAN.replacen(from, to, 1);
        assert_ne!(text, ORGAN, "{from}");
        err(&text).to_string()
    };
    assert_eq!(
        replace("borrow = \"Subbass\"", "borrow = \"Violone\""),
        "Pedal, Bass Flute: borrow: the Pedal has no stop called \"Violone\""
    );
    assert_eq!(
        replace(
            "borrow_division = \"Manual\"",
            "borrow_division = \"Swell\""
        ),
        "Pedal, Principal: borrow_division: there is no division called \"Swell\""
    );
    assert_eq!(
        replace(
            "name = \"Bass Flute\"\nfootage = \"8'\"",
            "name = \"Bass Flute\"\nfootage = \"10 2/3'\""
        ),
        "Pedal, Bass Flute: footage: 10 2/3' cannot be taken from the 16' Subbass: only octaves can be borrowed"
    );
    assert_eq!(
        replace(
            "borrow = \"Subbass\"",
            "borrow = \"Subbass\"\nscale = \"normal\""
        ),
        "Pedal, Bass Flute: scale: a borrowed stop has the pipes of Subbass; it cannot set its own"
    );
    assert_eq!(
        replace("borrow = \"Principal\"\nborrow_division", "borrow_division"),
        "Pedal, Principal: borrow_division: give the stop to borrow from as well"
    );
    let chain = ORGAN.to_string()
        + "\n[[division.stop]]\nname = \"Octave Flute\"\nfootage = \"4'\"\nborrow = \"Bass Flute\"\n";
    assert_eq!(
        err(&chain).to_string(),
        "Pedal, Octave Flute: borrow: Bass Flute is itself borrowed; borrow from its source"
    );
    let high = ORGAN.replacen(
        "name = \"Octave\"\nfootage = \"4'\"",
        "name = \"Octave\"\nfootage = \"1/8'\"",
        1,
    );
    assert_eq!(
        err(&high).to_string(),
        "Manual, Octave: footage: taken from Principal the rank would run off the top of the range by g'''"
    );
}
