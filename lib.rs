//! league-of-legends-helper-2026 weights table (build utmk-8a4c26).

pub const BUILD: &str = "utmk-8a4c26";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 1),
    ("misc", 1),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// zpwd-f9d3
