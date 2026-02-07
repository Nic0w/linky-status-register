use crate::model::LinkyStatus;
use crate::parsing::parse_hex;

#[test]
fn test_real_world_values() {
    let inputs = vec![
        "833AD401", "9B3AD401", "9B319000", "423ACC01", "6E3ACC01", "6E3A8800", "833AD401",
        "AF3A9000", "AF3AD401", "193AC401", "013AC401", "193A8000", "423A8000",
    ];

    for hex in inputs {
        let parsed_u32 = parse_hex(hex).expect("Should satisfy hex format");
        let status = LinkyStatus::from(parsed_u32);

        // At this stage, we primarily verify that:
        // 1. Hex parsing succeeds.
        // 2. Conversion to LinkyStatus succeeds (it always does by design).
        // 3. We can print the result (Debug derived).
        println!("Hex: {} => {:?}", hex, status);
    }
}

use crate::model::{MobilePeak, TariffIndex, TempoColor};
use std::str::FromStr;

#[test]
fn test_red_day_peak() {
    // 833AD401 : "red tempo day, peak hour"
    let status = LinkyStatus::from_str("833AD401").unwrap();
    assert_eq!(status.tempo_day_color, TempoColor::Red);
    assert_eq!(status.supply_tariff, TariffIndex::Index6); // Red Peak
    assert!(matches!(
        status.mobile_peak_status,
        MobilePeak::PM2 | MobilePeak::PM3
    )); // Peak implies PM logic usually active? User said "peak hour"
}

#[test]
fn test_red_day_evening() {
    // 9B3AD401: "same day, but in the evening... next day was a white day"
    let status = LinkyStatus::from_str("9B3AD401").unwrap();
    assert_eq!(status.tempo_day_color, TempoColor::Red);
    assert_eq!(status.tempo_tomorrow_color, TempoColor::White);
    assert_eq!(status.supply_tariff, TariffIndex::Index6); // Still peak/evening
}

#[test]
fn test_red_day_offpeak() {
    // 9B319000: "night time (offpeak hours) red day"
    let status = LinkyStatus::from_str("9B319000").unwrap();
    assert_eq!(status.tempo_day_color, TempoColor::Red);
    assert_eq!(status.supply_tariff, TariffIndex::Index5); // Red Offpeak
    assert_eq!(status.tempo_tomorrow_color, TempoColor::White); // From context of previous test (night)
}

#[test]
fn test_white_day_peak() {
    // 423ACC01: "white tempo day, peak hour"
    let status = LinkyStatus::from_str("423ACC01").unwrap();
    assert_eq!(status.tempo_day_color, TempoColor::White);
    assert_eq!(status.supply_tariff, TariffIndex::Index4); // White Peak
}

#[test]
fn test_white_day_offpeak() {
    // 6E3A8800: "night time (offpeak hours) white day"
    let status = LinkyStatus::from_str("6E3A8800").unwrap();
    assert_eq!(status.tempo_day_color, TempoColor::White);
    assert_eq!(status.supply_tariff, TariffIndex::Index3); // White Offpeak
}

#[test]
fn test_blue_day_evening() {
    // 193AC401: "blue tempo day, evening"
    let status = LinkyStatus::from_str("193AC401").unwrap();
    assert_eq!(status.tempo_day_color, TempoColor::Blue);
    assert_eq!(status.supply_tariff, TariffIndex::Index2); // Blue Peak
}

#[test]
fn test_blue_day_offpeak() {
    // 193A8000: "blue offpeak"
    let status = LinkyStatus::from_str("193A8000").unwrap();
    assert_eq!(status.tempo_day_color, TempoColor::Blue);
    assert_eq!(status.supply_tariff, TariffIndex::Index1); // Blue Offpeak
}
