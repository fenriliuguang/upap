use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct FacePose {
    pub backend: String,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub eye_left: f32,
    pub eye_right: f32,
    pub gaze_x: f32,
    pub gaze_y: f32,
    pub mouth_open: f32,
    pub mouth_form: f32,
    pub viseme_aa: f32,
    pub viseme_ih: f32,
    pub viseme_ou: f32,
    pub viseme_ee: f32,
    pub viseme_oh: f32,
    pub expression: Option<String>,
}

impl Default for FacePose {
    fn default() -> Self {
        Self {
            backend: "unknown".into(),
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            eye_left: 1.0,
            eye_right: 1.0,
            gaze_x: 0.0,
            gaze_y: 0.0,
            mouth_open: 0.0,
            mouth_form: 0.0,
            viseme_aa: 0.0,
            viseme_ih: 0.0,
            viseme_ou: 0.0,
            viseme_ee: 0.0,
            viseme_oh: 0.0,
            expression: None,
        }
    }
}

pub fn pose_from_native(backend: &str, native: &BTreeMap<String, f32>) -> FacePose {
    match backend {
        "vrm" => pose_from_vrm(native),
        _ => pose_from_live2d(native),
    }
}

fn pose_from_live2d(native: &BTreeMap<String, f32>) -> FacePose {
    let eye_left = first(native, &["ParamEyeLOpen"], 1.0);
    let eye_right = first(native, &["ParamEyeROpen"], eye_left);
    FacePose {
        backend: "live2d".into(),
        yaw: first(native, &["ParamAngleX"], 0.0),
        pitch: first(native, &["ParamAngleY"], 0.0),
        roll: first(native, &["ParamAngleZ"], 0.0),
        eye_left,
        eye_right,
        gaze_x: first(native, &["ParamEyeBallX"], 0.0),
        gaze_y: first(native, &["ParamEyeBallY"], 0.0),
        mouth_open: first(native, &["ParamMouthOpenY"], 0.0),
        mouth_form: first(native, &["ParamMouthForm"], 0.0),
        viseme_aa: 0.0,
        viseme_ih: 0.0,
        viseme_ou: 0.0,
        viseme_ee: 0.0,
        viseme_oh: 0.0,
        expression: expression_from_live2d(native),
    }
}

fn pose_from_vrm(native: &BTreeMap<String, f32>) -> FacePose {
    let blink = first(native, &["Blink", "blink"], 0.0);
    let eye_left = 1.0 - first(native, &["Blink_L", "blinkLeft", "blink_l"], blink);
    let eye_right = 1.0 - first(native, &["Blink_R", "blinkRight", "blink_r"], blink);
    let aa = first(native, &["A", "aa"], 0.0);
    let ih = first(native, &["I", "ih"], 0.0);
    FacePose {
        backend: "vrm".into(),
        yaw: first(native, &["Head.yaw"], 0.0),
        pitch: first(native, &["Head.pitch"], 0.0),
        roll: first(native, &["Head.roll"], 0.0),
        eye_left: eye_left.clamp(0.0, 1.0),
        eye_right: eye_right.clamp(0.0, 1.0),
        gaze_x: look_axis(
            native,
            &["LookX"],
            &["LookRight", "lookRight", "lookright"],
            &["LookLeft", "lookLeft", "lookleft"],
        ),
        gaze_y: look_axis(
            native,
            &["LookY"],
            &["LookDown", "lookDown", "lookdown"],
            &["LookUp", "lookUp", "lookup"],
        ),
        mouth_open: aa.max(first(native, &["O", "oh"], 0.0) * 0.7),
        mouth_form: ih,
        viseme_aa: aa,
        viseme_ih: ih,
        viseme_ou: first(native, &["U", "ou"], 0.0),
        viseme_ee: first(native, &["E", "ee"], 0.0),
        viseme_oh: first(native, &["O", "oh"], 0.0),
        expression: expression_from_vrm(native),
    }
}

fn expression_from_live2d(native: &BTreeMap<String, f32>) -> Option<String> {
    const PAIRS: &[(&str, &str)] = &[
        ("exp_happy", "expression.happy"),
        ("exp_sad", "expression.sad"),
        ("exp_angry", "expression.angry"),
        ("exp_surprised", "expression.surprised"),
        ("exp_shy", "expression.shy"),
        ("exp_neutral", "expression.neutral"),
    ];
    active_expression(native, PAIRS)
}

fn expression_from_vrm(native: &BTreeMap<String, f32>) -> Option<String> {
    const PAIRS: &[(&str, &str)] = &[
        ("happy", "expression.happy"),
        ("joy", "expression.happy"),
        ("Joy", "expression.happy"),
        ("sad", "expression.sad"),
        ("sorrow", "expression.sad"),
        ("Sorrow", "expression.sad"),
        ("angry", "expression.angry"),
        ("Angry", "expression.angry"),
        ("surprised", "expression.surprised"),
        ("Surprised", "expression.surprised"),
        ("relaxed", "expression.shy"),
        ("fun", "expression.shy"),
        ("Fun", "expression.shy"),
        ("neutral", "expression.neutral"),
        ("Neutral", "expression.neutral"),
    ];
    active_expression(native, PAIRS)
}

fn active_expression(native: &BTreeMap<String, f32>, pairs: &[(&str, &str)]) -> Option<String> {
    pairs.iter().find_map(|(native_name, expression)| {
        native
            .get(*native_name)
            .copied()
            .filter(|value| *value > 0.5)
            .map(|_| (*expression).to_string())
    })
}

fn first(native: &BTreeMap<String, f32>, names: &[&str], fallback: f32) -> f32 {
    names
        .iter()
        .find_map(|name| native.get(*name).copied())
        .unwrap_or(fallback)
}

fn look_axis(
    native: &BTreeMap<String, f32>,
    signed: &[&str],
    positive: &[&str],
    negative: &[&str],
) -> f32 {
    if let Some(value) = signed.iter().find_map(|name| native.get(*name).copied()) {
        return value;
    }
    first(native, positive, 0.0) - first(native, negative, 0.0)
}
