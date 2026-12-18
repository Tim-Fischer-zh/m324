//! Unit tests for the data model in `mod.rs`.

use super::*;

/// Fixed "today", so the tests never depend on the system clock.
fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 18).unwrap()
}

/// The example from US 3: house, 5.5 rooms, 120 m², CHF 1'200'000, not sold yet.
fn house() -> NewProperty {
    NewProperty {
        property_type: PropertyType::House,
        rooms: 5.5,
        living_area_m2: 120,
        locality_id: 1,
        sale_price_chf: 1_200_000,
        sale_date: None,
    }
}

/// Valid input passes unchanged, without and with a sale date up to today.
#[test]
fn valid_input_is_accepted() {
    assert_eq!(house().validate(today()), Ok(house()));

    let sold = NewProperty {
        sale_date: Some(today()),
        ..house()
    };
    assert_eq!(sold.clone().validate(today()), Ok(sold));
}

/// Every broken rule is reported at once, in field order (AK 7 and 9).
#[test]
fn invalid_input_reports_every_error() {
    let input = NewProperty {
        property_type: PropertyType::Apartment,
        rooms: 0.0,
        living_area_m2: -5,
        locality_id: 0,
        sale_price_chf: 0,
        sale_date: NaiveDate::from_ymd_opt(2026, 12, 19),
    };

    assert_eq!(
        input.validate(today()),
        Err(vec![
            PropertyError::RoomsInvalid,
            PropertyError::LivingAreaNotPositive,
            PropertyError::LocalityIdInvalid,
            PropertyError::SalePriceNotPositive,
            PropertyError::SaleDateInFuture,
        ])
    );
}

/// Rooms: half steps from 0.5 to 99.5 pass, anything else fails.
#[test]
fn rooms_in_half_steps() {
    for rooms in [0.5, 1.0, 4.0, 5.5, ROOMS_MAX] {
        let input = NewProperty { rooms, ..house() };
        assert!(input.validate(today()).is_ok(), "{rooms}");
    }
    for rooms in [-1.0, 0.0, 4.3, 5.25, 100.0, f64::NAN, f64::INFINITY] {
        let input = NewProperty { rooms, ..house() };
        assert_eq!(
            input.validate(today()),
            Err(vec![PropertyError::RoomsInvalid]),
            "{rooms}"
        );
    }
}

/// JSON uses lowercase types, ISO 8601 dates and `null` for an open sale date.
#[test]
fn json_format() {
    let json = r#"{"property_type":"house","rooms":5.5,"living_area_m2":120,"locality_id":1,"sale_price_chf":1200000,"sale_date":null}"#;

    let input: NewProperty = serde_json::from_str(json).unwrap();
    assert_eq!(input, house());
    assert_eq!(serde_json::to_string(&input).unwrap(), json);

    let without_date = r#"{"property_type":"apartment","rooms":4,"living_area_m2":80,"locality_id":2,"sale_price_chf":650000}"#;
    let input: NewProperty = serde_json::from_str(without_date).unwrap();
    assert_eq!(input.property_type, PropertyType::Apartment);
    assert_eq!(input.sale_date, None);

    let sold = r#"{"property_type":"house","rooms":5.5,"living_area_m2":120,"locality_id":1,"sale_price_chf":1200000,"sale_date":"2026-12-01"}"#;
    let input: NewProperty = serde_json::from_str(sold).unwrap();
    assert_eq!(input.sale_date, NaiveDate::from_ymd_opt(2026, 12, 1));
}
