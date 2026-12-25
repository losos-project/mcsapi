//! Writes a distance in seconds as text, such as `about 2 hours ago`.

/// Generates a string describing the time distance between two dates in a human-readable way.
pub(super) fn distance_string(
    distance: i64,
    include_seconds: bool,
    add_suffix: bool,
    hide_prefix: bool,
) -> String {
    let seconds = distance.abs();
    let (prefix, amount) = if include_seconds && seconds < 90 {
        short_amount(seconds)
    } else {
        amount(seconds)
    };

    let prefix = if hide_prefix { "" } else { prefix };
    let suffix = match (add_suffix, distance < 0) {
        (true, true) => " from now",
        (true, false) => " ago",
        (false, _) => "",
    };
    format!("{prefix}{amount}{suffix}")
}

/// The words before an amount below 90 seconds, and the amount, precise to a few seconds.
fn short_amount(seconds: i64) -> (&'static str, String) {
    let (prefix, amount) = match seconds {
        ..5 => ("less than ", "5 seconds"),
        5..10 => ("less than ", "10 seconds"),
        10..20 => ("less than ", "20 seconds"),
        20..40 => ("", "half a minute"),
        40..60 => ("less than ", "a minute"),
        60.. => ("", "1 minute"),
    };
    (prefix, amount.to_string())
}

/// The words before an amount, which say how it was rounded, and the amount.
fn amount(seconds: i64) -> (&'static str, String) {
    let minutes = seconds / 60;
    let hours = seconds / 3_600;
    let days = seconds / 86_400;
    let months = seconds / 2_592_000;

    match seconds {
        ..30 => ("less than ", "a minute".to_string()),
        30..90 => ("", "1 minute".to_string()),
        90..2_700 => ("", format!("{minutes} minutes")),
        2_700..5_400 => ("about ", "1 hour".to_string()),
        5_400..86_400 => ("about ", format!("{hours} hours")),
        86_400..172_800 => ("", "1 day".to_string()),
        172_800..2_592_000 => ("", format!("{days} days")),
        2_592_000..5_184_000 => ("about ", "1 month".to_string()),
        5_184_000..7_776_000 => ("about ", "2 months".to_string()),
        7_776_000..31_540_000 => ("", format!("{months} months")),
        31_540_000..39_425_000 => ("about ", "1 year".to_string()),
        39_425_000..55_195_000 => ("over ", "1 year".to_string()),
        55_195_000..63_080_000 => ("almost ", "2 years".to_string()),
        63_080_000.. => years(seconds),
    }
}

/// [`amount`] for two years and more.
fn years(seconds: i64) -> (&'static str, String) {
    let years = seconds / 31_536_000;
    let remaining_months = (seconds % 31_536_000) / 2_592_000;

    match remaining_months {
        ..3 => ("about ", format!("{years} years")),
        3..9 => ("over ", format!("{years} years")),
        9.. => ("almost ", format!("{} years", years + 1)),
    }
}
