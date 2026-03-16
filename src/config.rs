use std::env;

#[derive(Clone, Debug)]
pub struct AzureDeltaConfig {
    pub table_uri: String,
    pub account_name: String,
    pub account_key: String,
    pub reporting_date_column: String,
}

impl AzureDeltaConfig {
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            table_uri: read_required("AZURE_DELTA_TABLE_URI")?,
            account_name: read_required("AZURE_STORAGE_ACCOUNT")?,
            account_key: read_required("AZURE_STORAGE_KEY")?,
            reporting_date_column: env::var("REPORTING_DATE_COLUMN")
                .unwrap_or_else(|_| "ReportingDate".to_string()),
        })
    }
}

fn read_required(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("missing required environment variable {name}"))
}
