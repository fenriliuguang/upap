//! VRM 0.x blendshape names and VRM 1.0 expression presets refer to the same
//! face controls with different strings. Hosts still speak only UPAP channels.

const ALIAS_GROUPS: &[&[&str]] = &[
    &["A", "aa", "a"],
    &["I", "ih", "i"],
    &["U", "ou", "u"],
    &["E", "ee", "e"],
    &["O", "oh", "o"],
    &["Blink", "blink"],
    &["Blink_L", "blinkLeft", "blink_l"],
    &["Blink_R", "blinkRight", "blink_r"],
    &["happy", "joy", "Joy"],
    &["sad", "sorrow", "Sorrow"],
    &["angry", "Angry"],
    &["surprised", "Surprised"],
    &["relaxed", "fun", "Fun"],
    &["neutral", "Neutral"],
    &["LookLeft", "lookLeft", "LOOKLEFT", "look_left", "lookleft"],
    &[
        "LookRight",
        "lookRight",
        "LOOKRIGHT",
        "look_right",
        "lookright",
    ],
    &["LookUp", "lookUp", "LOOKUP", "look_up", "lookup"],
    &["LookDown", "lookDown", "LOOKDOWN", "look_down", "lookdown"],
];

pub fn aliases(name: &str) -> &'static [&'static str] {
    ALIAS_GROUPS
        .iter()
        .find(|group| group.iter().any(|alias| alias.eq_ignore_ascii_case(name)))
        .copied()
        .unwrap_or(&[])
}

pub fn names_match(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right)
        || aliases(left)
            .iter()
            .any(|alias| alias.eq_ignore_ascii_case(right))
}

pub fn available_name<'a>(available: &'a [String], mapped: &str) -> Option<&'a str> {
    available
        .iter()
        .find(|name| names_match(name, mapped))
        .map(String::as_str)
}

pub fn has_any(available: &[String], candidates: &[&str]) -> bool {
    available.iter().any(|name| {
        candidates
            .iter()
            .any(|candidate| names_match(name, candidate))
    })
}
