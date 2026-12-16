//! How numbers read on screen.

/// A count in full, its thousands apart: `12,912`.
pub fn full_count(count: u64) -> String {
    let digits = count.to_string();
    let mut text = String::with_capacity(digits.len() + digits.len() / 3);
    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// A count that fits where room is short: in full below 10,000, then `12.9K` and `1.2M`.
pub fn short_count(count: u64) -> String {
    /// The smallest counts written in thousands, and in millions once rounded.
    const FIRST_SHORTENED: u64 = 10_000;
    const FIRST_IN_MILLIONS: u64 = 999_950;
    if count < FIRST_SHORTENED {
        full_count(count)
    } else if count < FIRST_IN_MILLIONS {
        in_units(count, 1_000, "K")
    } else {
        in_units(count, 1_000_000, "M")
    }
}

/// `count` in `unit`s, to the nearest tenth, which is left out at zero.
fn in_units(count: u64, unit: u64, suffix: &str) -> String {
    let tenths = count.saturating_add(unit / 20) / (unit / 10);
    let whole = full_count(tenths / 10);
    match tenths % 10 {
        0 => format!("{whole}{suffix}"),
        tenth => format!("{whole}.{tenth}{suffix}"),
    }
}
