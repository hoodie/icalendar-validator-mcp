use anyhow::Result;
use reqwest::Client;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ValidationResult {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub success: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ValidateICalendarRequest {
    pub icalendar: String,
}

pub async fn validate_icalendar(icalendar: &str) -> Result<ValidationResult> {
    let client = Client::builder().build()?;

    let params = [
        ("jform[ical_text]", icalendar),
        ("out", "html"),
        ("pass", "on"),
        ("jform[task]", "validate"),
    ];

    let resp = client
        .post("https://icalendar.org/validator.html")
        .form(&params)
        .send()
        .await?;

    let status = resp.status();
    let body = resp.text().await?;

    if !status.is_success() {
        anyhow::bail!("Validator returned HTTP status {status}");
    }

    let document = Html::parse_document(dbg!(&body));

    let error_selector = Selector::parse("span.error").unwrap();
    let warning_selector = Selector::parse("span.warning").unwrap();

    let errors: Vec<String> = document
        .select(&error_selector)
        .map(|el| el.text().collect::<Vec<_>>().join(" ").trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let warnings: Vec<String> = document
        .select(&warning_selector)
        .map(|el| el.text().collect::<Vec<_>>().join(" ").trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    Ok(ValidationResult {
        errors: errors.clone(),
        warnings: warnings.clone(),
        success: errors.is_empty(),
    })
}
