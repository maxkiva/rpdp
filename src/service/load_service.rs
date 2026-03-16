use chrono::NaiveDate;

pub fn validate_load_date(input: &str) -> Result<NaiveDate, String> {
    parse_date(input)
}

pub fn parse_date(input: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(input, "%Y-%m-%d")
        .map_err(|_| format!("invalid date '{}', expected format YYYY-MM-DD", input))
}
