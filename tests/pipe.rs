use fluewright::pipe::{
    frequency_of, pitch_drift, speed_of_sound, Body, Construction, ParseConstructionError,
};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

const C8: f64 = 65.406_391_325;

#[test]
fn sound_travels_faster_in_warm_air() {
    assert!(close(speed_of_sound(0.0), 331.3, 1e-9));
    assert!(close(speed_of_sound(20.0), 343.21, 0.01));
    assert!(speed_of_sound(25.0) > speed_of_sound(15.0));
}

#[test]
fn flues_go_sharp_about_three_cents_a_degree() {
    let drift = pitch_drift(15.0, 20.0);
    assert!(close(drift, 14.89, 0.01), "{drift}");
    assert!(close(pitch_drift(20.0, 15.0), -drift, 1e-9));
    assert_eq!(pitch_drift(18.0, 18.0), 0.0);
}

#[test]
fn an_open_eight_foot_c_is_about_eight_feet() {
    let body = Body::new(Construction::Open, 155.5);
    let acoustic = body.acoustic_length(C8, 20.0);
    assert!(close(acoustic, 2623.7, 0.1), "{acoustic}");
    let length = body.speaking_length(C8, 20.0).unwrap();
    assert!(close(length, acoustic - 155.5 * 5.0 / 3.0, 1e-9));
    // Between seven and a half and eight feet of speaking length.
    assert!(length > 2286.0 && length < 2438.4, "{length}");
    let slender = body.slenderness(C8, 20.0).unwrap();
    assert!(slender > 14.0 && slender < 16.0, "{slender}");
}

#[test]
fn a_stopped_pipe_is_half_as_long_for_the_same_pitch() {
    let open = Body {
        correction: 0.0,
        ..Body::new(Construction::Open, 100.0)
    };
    let stopped = Body {
        correction: 0.0,
        ..Body::new(Construction::Stopped, 100.0)
    };
    let o = open.speaking_length(C8, 18.0).unwrap();
    let s = stopped.speaking_length(C8, 18.0).unwrap();
    assert!(close(o, 2.0 * s, 1e-9));
    assert!(close(
        Construction::Stopped.default_correction(),
        0.8,
        1e-12
    ));
}

#[test]
fn length_and_frequency_invert_each_other() {
    for body in [
        Body::new(Construction::Open, 42.0),
        Body::new(Construction::Stopped, 61.0),
        Body {
            correction: 2.2,
            ..Body::new(Construction::Open, 18.5)
        },
    ] {
        for hz in [65.4, 261.6, 1046.5] {
            let Some(length) = body.speaking_length(hz, 17.0) else {
                continue;
            };
            assert!(close(frequency_of(length, &body, 17.0), hz, 1e-9));
        }
    }
}

#[test]
fn a_pipe_too_wide_for_its_pitch_has_no_length() {
    let fat = Body::new(Construction::Open, 120.0);
    assert_eq!(fat.speaking_length(2093.0, 20.0), None);
    assert_eq!(fat.slenderness(2093.0, 20.0), None);
    assert!(fat.speaking_length(261.6, 20.0).is_some());
}

#[test]
fn constructions_read_and_display() {
    for (text, want) in [
        ("open", Construction::Open),
        (" Open ", Construction::Open),
        ("stopped", Construction::Stopped),
        ("Gedackt", Construction::Stopped),
        ("gedeckt", Construction::Stopped),
        ("capped", Construction::Stopped),
    ] {
        assert_eq!(text.parse::<Construction>(), Ok(want), "{text}");
    }
    assert_eq!(
        "conical".parse::<Construction>(),
        Err(ParseConstructionError("conical".into()))
    );
    assert_eq!(
        ParseConstructionError("conical".into()).to_string(),
        "\"conical\" is neither open nor stopped"
    );
    assert_eq!(format!("[{:<8}]", Construction::Stopped), "[stopped ]");
    assert_eq!(Construction::Open.to_string(), "open");
}
