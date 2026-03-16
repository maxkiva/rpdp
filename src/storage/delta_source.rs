use crate::config::AzureDeltaConfig;
use chrono::NaiveDate;
use deltalake::open_table_with_storage_options;
use polars::prelude::{LazyFrame, PlPath, PolarsError, PolarsResult, ScanArgsParquet};
use polars_arrow::buffer::Buffer;
use polars_io::cloud::options::AzureConfigKey;
use polars_io::cloud::CloudOptions;
use std::collections::HashMap;
use url::Url;

#[derive(Clone, Debug)]
pub struct AzureDeltaSource {
    config: AzureDeltaConfig,
}

impl AzureDeltaSource {
    pub fn new(config: AzureDeltaConfig) -> Self {
        Self { config }
    }

    pub async fn load_lazy_frame_for_date(&self, reporting_date: NaiveDate) -> PolarsResult<LazyFrame> {
        let table_uri = Url::parse(&self.config.table_uri)
            .map_err(|e| PolarsError::ComputeError(format!("invalid delta table url: {e}").into()))?;

        let storage_options = self.storage_options();

        let table = open_table_with_storage_options(table_uri, storage_options)
            .await
            .map_err(|e| PolarsError::ComputeError(format!("delta open failed: {e}").into()))?;

        let parquet_uris: Vec<String> = table
            .get_file_uris()
            .map_err(|e| {
                PolarsError::ComputeError(format!("delta get_file_uris failed: {e}").into())
            })?
            .collect();

        let cloud_options = CloudOptions::default().with_azure([
            (AzureConfigKey::AccountName, self.config.account_name.as_str()),
            (AzureConfigKey::AccessKey, self.config.account_key.as_str()),
        ]);

        let paths: Buffer<PlPath> = parquet_uris
            .into_iter()
            .map(|uri| PlPath::new(uri.as_str()))
            .collect();

        let scan_args = ScanArgsParquet {
            cloud_options: Some(cloud_options),
            glob: false,
            ..Default::default()
        };

        let reporting_date_value = reporting_date.format("%Y-%m-%d").to_string();

        /* 
        let lf = LazyFrame::scan_parquet_files(paths, scan_args)?.filter(
            col(self.config.reporting_date_column.as_str()).eq(lit(reporting_date_value)),
        );
        */
        
         let lf = LazyFrame::scan_parquet_files(paths, scan_args)?;

        Ok(lf)
    }

    fn storage_options(&self) -> HashMap<String, String> {
        let mut storage_options = HashMap::new();
        storage_options.insert("ACCOUNT_NAME".to_string(), self.config.account_name.clone());
        storage_options.insert("ACCOUNT_KEY".to_string(), self.config.account_key.clone());
        storage_options
    }
}
