//! league-of-legends-helper-2026 weights table (build utmk-8a4c26).

pub const BUILD: &str = "utmk-8a4c26";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 5),
    ("misc", 3),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// pgk6-3ca6
