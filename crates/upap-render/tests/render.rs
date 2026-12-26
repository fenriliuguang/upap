use std::collections::BTreeMap;
use upap_render::{pose_from_native, render_face, FacePose, DEFAULT_HEIGHT, DEFAULT_WIDTH};

#[test]
fn live2d_native_names_drive_the_face_pose() {
    let mut native = BTreeMap::new();
    native.insert("ParamAngleX".into(), 12.0);
    native.insert("ParamEyeLOpen".into(), 0.0);
    native.insert("ParamEyeROpen".into(), 1.0);
    native.insert("ParamMouthOpenY".into(), 0.7);
    native.insert("exp_happy".into(), 1.0);
    let pose = pose_from_native("live2d", &native);
    assert_eq!(pose.yaw, 12.0);
    assert_eq!(pose.eye_left, 0.0);
    assert_eq!(pose.eye_right, 1.0);
    assert_eq!(pose.mouth_open, 0.7);
    assert_eq!(pose.expression.as_deref(), Some("expression.happy"));
}

#[test]
fn vrm_blink_and_visemes_drive_the_face_pose() {
    let mut native = BTreeMap::new();
    native.insert("Head.yaw".into(), -8.0);
    native.insert("Blink_L".into(), 1.0);
    native.insert("Blink_R".into(), 0.0);
    native.insert("A".into(), 0.8);
    native.insert("happy".into(), 1.0);
    native.insert("LookX".into(), 0.4);
    native.insert("lookUp".into(), 0.25);
    let pose = pose_from_native("vrm", &native);
    assert_eq!(pose.yaw, -8.0);
    assert!((pose.eye_left - 0.0).abs() < f32::EPSILON);
    assert!((pose.eye_right - 1.0).abs() < f32::EPSILON);
    assert_eq!(pose.mouth_open, 0.8);
    assert_eq!(pose.expression.as_deref(), Some("expression.happy"));
    assert!((pose.gaze_x - 0.4).abs() < f32::EPSILON);
    assert!((pose.gaze_y + 0.25).abs() < f32::EPSILON);
}

#[test]
fn mouth_open_and_wink_change_the_rendered_frame() {
    let idle = render_face(&FacePose::default(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let speaking = FacePose {
        mouth_open: 0.85,
        mouth_form: 0.4,
        ..FacePose::default()
    };
    let spoken = render_face(&speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let wink = FacePose {
        eye_left: 0.0,
        ..FacePose::default()
    };
    let winked = render_face(&wink, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), spoken.checksum());
    assert_ne!(idle.checksum(), winked.checksum());
}

#[test]
fn ppm_dump_contains_a_p6_header() {
    let frame = render_face(&FacePose::default(), 64, 48);
    let path = std::env::temp_dir().join("upap-render-test.ppm");
    frame.write_ppm(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    assert!(bytes.starts_with(b"P6\n64 48\n255\n"));
    assert_eq!(bytes.len(), 13 + 64 * 48 * 3);
}
