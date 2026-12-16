//! How numbers read: short enough to be grasped at a glance, or in full.

use std::time::Duration;

use gpui_kit::SharedString;

/// The first number that is shortened.
const SHORTENED_FROM: u64 = 10_000;
const SUFFIXES: [&str; 4] = ["K", "M", "B", "T"];

/// `3,315` whole up to 9,999, then `12.9K` or `1.2M`.
pub fn number(value: u64) -> SharedString {
    if value < SHORTENED_FROM {
        return full_number(value).into();
    }
    let mut tenths = value as f64 / 100.;
    let mut suffixes = SUFFIXES.iter().peekable();
    // Rounds before choosing the suffix: 999,960 is 1M, not 1000K.
    while tenths.round() >= 10_000. && suffixes.len() > 1 {
        tenths /= 1_000.;
        suffixes.next();
    }
    let suffix = suffixes.next().copied().unwrap_or_default();
    format!("{}{suffix}", tenths.round() / 10.).into()
}

/// `value` whole, with its thousands set apart: `1,234,567`.
pub fn full_number(value: u64) -> String {
    let digits = value.to_string();
    let mut text = String::with_capacity(digits.len() + digits.len() / 3);
    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// `38s`, `1m 42s` or `1h 05m`. The seconds are left out from an hour on.
pub fn duration(value: Duration) -> SharedString {
    let seconds = value.as_secs_f64().round() as u64;
    let (minutes, seconds) = (seconds / 60, seconds % 60);
    match (minutes / 60, minutes % 60) {
        (0, 0) => format!("{seconds}s"),
        (0, minutes) => format!("{minutes}m {seconds:02}s"),
        (hours, minutes) => format!("{hours}h {minutes:02}m"),
    }
    .into()
}
