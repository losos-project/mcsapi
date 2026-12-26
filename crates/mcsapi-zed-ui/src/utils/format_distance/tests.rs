//! Tests for the text of time distances.

use chrono::NaiveDateTime;

use super::{DateTimeType, distance_string::distance_string, format_distance};

#[test]
fn test_format_distance() {
    let date = DateTimeType::Naive(
        #[allow(deprecated)]
        NaiveDateTime::from_timestamp_opt(9600, 0).expect("Invalid NaiveDateTime for date"),
    );
    let base_date = DateTimeType::Naive(
        #[allow(deprecated)]
        NaiveDateTime::from_timestamp_opt(0, 0).expect("Invalid NaiveDateTime for base_date"),
    );

    assert_eq!(
        "about 2 hours",
        format_distance(date, base_date.to_naive(), false, false, false)
    );
}

#[test]
fn test_format_distance_with_suffix() {
    let date = DateTimeType::Naive(
        #[allow(deprecated)]
        NaiveDateTime::from_timestamp_opt(9600, 0).expect("Invalid NaiveDateTime for date"),
    );
    let base_date = DateTimeType::Naive(
        #[allow(deprecated)]
        NaiveDateTime::from_timestamp_opt(0, 0).expect("Invalid NaiveDateTime for base_date"),
    );

    assert_eq!(
        "about 2 hours from now",
        format_distance(date, base_date.to_naive(), false, true, false)
    );
}

#[test]
fn test_format_distance_from_hms() {
    let date = DateTimeType::Naive(
        NaiveDateTime::parse_from_str("1969-07-20T11:22:33Z", "%Y-%m-%dT%H:%M:%SZ")
            .expect("Invalid NaiveDateTime for date"),
    );
    let base_date = DateTimeType::Naive(
        NaiveDateTime::parse_from_str("2024-02-01T00:00:00Z", "%Y-%m-%dT%H:%M:%SZ")
            .expect("Invalid NaiveDateTime for base_date"),
    );

    assert_eq!(
        "over 54 years ago",
        format_distance(date, base_date.to_naive(), false, true, false)
    );
}

#[test]
fn test_format_distance_string() {
    assert_eq!(
        distance_string(3, false, false, false),
        "less than a minute"
    );
    assert_eq!(
        distance_string(7, false, false, false),
        "less than a minute"
    );
    assert_eq!(
        distance_string(13, false, false, false),
        "less than a minute"
    );
    assert_eq!(
        distance_string(21, false, false, false),
        "less than a minute"
    );
    assert_eq!(distance_string(45, false, false, false), "1 minute");
    assert_eq!(distance_string(61, false, false, false), "1 minute");
    assert_eq!(distance_string(1920, false, false, false), "32 minutes");
    assert_eq!(distance_string(3902, false, false, false), "about 1 hour");
    assert_eq!(
        distance_string(18_002, false, false, false),
        "about 5 hours"
    );
    assert_eq!(distance_string(86_470, false, false, false), "1 day");
    assert_eq!(distance_string(345_880, false, false, false), "4 days");
    assert_eq!(
        distance_string(2_764_800, false, false, false),
        "about 1 month"
    );
    assert_eq!(
        distance_string(5_184_000, false, false, false),
        "about 2 months"
    );
    assert_eq!(distance_string(10_368_000, false, false, false), "4 months");
    assert_eq!(
        distance_string(34_694_000, false, false, false),
        "about 1 year"
    );
    assert_eq!(
        distance_string(47_310_000, false, false, false),
        "over 1 year"
    );
    assert_eq!(
        distance_string(61_503_000, false, false, false),
        "almost 2 years"
    );
    assert_eq!(
        distance_string(160_854_000, false, false, false),
        "about 5 years"
    );
    assert_eq!(
        distance_string(236_550_000, false, false, false),
        "over 7 years"
    );
    assert_eq!(
        distance_string(249_166_000, false, false, false),
        "almost 8 years"
    );
}

#[test]
fn test_format_distance_string_include_seconds() {
    assert_eq!(
        distance_string(3, true, false, false),
        "less than 5 seconds"
    );
    assert_eq!(
        distance_string(7, true, false, false),
        "less than 10 seconds"
    );
    assert_eq!(
        distance_string(13, true, false, false),
        "less than 20 seconds"
    );
    assert_eq!(distance_string(21, true, false, false), "half a minute");
    assert_eq!(
        distance_string(45, true, false, false),
        "less than a minute"
    );
    assert_eq!(distance_string(61, true, false, false), "1 minute");
}
