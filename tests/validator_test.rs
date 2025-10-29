use std::fs;
use icalendar_validator_mcp::validator::validate_icalendar;

#[tokio::test]
async fn test_validate_almost_valid_ics() {
    let ics = fs::read_to_string("almost_valid.ics")
        .expect("Failed to read almost_valid.ics");
    let result = validate_icalendar(&ics)
        .await
        .expect("Validation failed for almost_valid.ics");
    assert!(
        !result.success,
        "Expected almost_valid.ics to be invalid, but got success"
    );
    // Allow for the CRLF error, but require both TZID errors to be present
    let tzid_error = "Invalid TZID value or missing VTIMEZONE component";
    let tzid_count = result.errors.iter().filter(|e| e.contains(tzid_error)).count();
    assert!(
        tzid_count == 2,
        "Expected two TZID errors for almost_valid.ics, got: {:?}",
        result.errors
    );
    // Optionally, check that the only other error is the CRLF error
    let crlf_error = "Lines not delimited by CRLF sequence";
    let allowed_errors = ["Lines not delimited by CRLF sequence", tzid_error];
    for err in &result.errors {
        assert!(
            allowed_errors.iter().any(|allowed| err.contains(allowed)),
            "Unexpected error in almost_valid.ics: {}",
            err
        );
    }
}

#[tokio::test]
async fn test_validate_invalid_ics() {
    let ics = fs::read_to_string("invalid.ics")
        .expect("Failed to read invalid.ics");
    let result = validate_icalendar(&ics)
        .await
        .expect("Validation failed for invalid.ics");
    assert!(
        !result.success,
        "Expected invalid.ics to be invalid, but got success"
    );
    // Allow for the CRLF error, but require both TZID errors and the missing colon error to be present
    let tzid_error = "Invalid TZID value or missing VTIMEZONE component";
    let missing_colon_error = "Missing colon ':' in line";
    let crlf_error = "Lines not delimited by CRLF sequence";
    let tzid_count = result.errors.iter().filter(|e| e.contains(tzid_error)).count();
    let missing_colon_found = result.errors.iter().any(|e| e.contains(missing_colon_error));
    assert!(
        tzid_count == 2,
        "Expected two TZID errors for invalid.ics, got: {:?}",
        result.errors
    );
    assert!(
        missing_colon_found,
        "Expected missing colon error for invalid.ics, got: {:?}",
        result.errors
    );
    // Optionally, check that the only other error is the CRLF error
    let allowed_errors = [crlf_error, tzid_error, missing_colon_error];
    for err in &result.errors {
        assert!(
            allowed_errors.iter().any(|allowed| err.contains(allowed)),
            "Unexpected error in invalid.ics: {}",
            err
        );
    }
}
