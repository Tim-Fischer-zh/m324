//! Unit tests for the data model in `mod.rs`.

use super::*;

/// Fixed "today", so the tests never depend on the system clock.
fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 18).unwrap()
}

/// The example from US 1: Niederhasli, 8032, 15.05.1899, 5543 inhabitants.
fn niederhasli() -> NewLocality {
    NewLocality {
        name: "Niederhasli".to_owned(),
        postal_code: "8032".to_owned(),
        founding_date: NaiveDate::from_ymd_opt(1899, 5, 15).unwrap(),
        population: 5543,
    }
}

/// Valid input passes, and whitespace around name and postal code is removed.
#[test]
fn valid_input_is_accepted_and_trimmed() {
    let input = NewLocality {
        name: "  Niederhasli ".to_owned(),
        postal_code: " 8032".to_owned(),
        ..niederhasli()
    };

    assert_eq!(input.validate(today()), Ok(niederhasli()));
}

/// Every broken rule is reported at once, in field order (AK 7 and 8).
#[test]
fn invalid_input_reports_every_error() {
    let input = NewLocality {
        name: "   ".to_owned(),
        postal_code: "0812".to_owned(),
        founding_date: NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
        population: -1,
    };

    assert_eq!(
        input.validate(today()),
        Err(vec![
            LocalityError::NameEmpty,
            LocalityError::PostalCodeInvalid,
            LocalityError::FoundingDateInFuture,
            LocalityError::PopulationNegative,
        ])
    );
}

/// Postal codes: exactly four digits from 1000 to 9999; today as founding date is fine.
#[test]
fn postal_code_and_date_boundaries() {
    for code in ["1000", "9999"] {
        let input = NewLocality {
            postal_code: code.to_owned(),
            founding_date: today(),
            ..niederhasli()
        };
        assert!(input.validate(today()).is_ok(), "{code}");
    }
    for code in ["", "999", "0999", "10000", "80a2", "8 32"] {
        let input = NewLocality {
            postal_code: code.to_owned(),
            ..niederhasli()
        };
        assert_eq!(
            input.validate(today()),
            Err(vec![LocalityError::PostalCodeInvalid]),
            "{code}"
        );
    }
}

/// JSON uses the field names from the data model and dates as ISO 8601.
#[test]
fn json_format() {
    let json = r#"{"name":"Niederhasli","postal_code":"8032","founding_date":"1899-05-15","population":5543}"#;

    let input: NewLocality = serde_json::from_str(json).unwrap();

    assert_eq!(input, niederhasli());
    assert_eq!(serde_json::to_string(&input).unwrap(), json);
}
