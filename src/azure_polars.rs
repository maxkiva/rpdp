use deltalake::open_table_with_storage_options;
use polars::prelude::*;
use polars_io::cloud::CloudOptions;
use polars_io::cloud::options::AzureConfigKey;
use std::collections::HashMap;
use std::hash::Hash;

use url::Url;
//use polars::prelude::buffer::Buffer;
//use polars_utils::plpath::PlPath;
//use polars_lazy::prelude::LazyFrame;
use polars_arrow::buffer::Buffer;

#[tokio::main]
async fn main() -> PolarsResult<()> {
    // Delta table location (delta-rs supports schemes like az://, abfs://, etc.)

    let container = "mk-lake";
    let account = "";
    let key =
        "";

    let delta_path = format!(
        "abfss://{}@{}.dfs.core.windows.net/tables/dummy_test",
        container, account
    );

    println!("{}", delta_path);

    let table_uri = Url::parse(delta_path.as_str()).expect("invalid delta table url");
    // --- 1) delta-rs: auth for reading _delta_log and listing parquet files ---
    // Example: SAS token

    let mut storage_options: HashMap<String, String> = HashMap::new();
    storage_options.insert("ACCOUNT_NAME".to_string(), account.to_string());
    storage_options.insert("ACCOUNT_KEY".to_string(), key.to_string());

    let table = open_table_with_storage_options(table_uri, storage_options)
        .await
        .map_err(|e| PolarsError::ComputeError(format!("delta open failed: {e}").into()))?;

    // Active parquet file URIs for the current snapshot/version
    let parquet_uris: Vec<String> = table
        .get_file_uris()
        .map_err(|e| PolarsError::ComputeError(format!("delta get_file_uris failed: {e}").into()))?
        .collect();

    println!("parquet_uris ({}):", parquet_uris.len());
    for (i, uri) in parquet_uris.iter().enumerate() {
        println!("{i}: {uri}");
    }

    // --- 2) polars: auth for reading the parquet files themselves ---
    let cloud = CloudOptions::default().with_azure([
        (AzureConfigKey::AccountName, account),
        // Polars expects a percent-encoded SAS signature/token (like portal/storage explorer)
        (AzureConfigKey::AccessKey, key),
    ]); // :contentReference[oaicite:2]{index=2}

    // 3) Build Buffer<PlPath> and scan multiple parquet files lazily
    // PlRefPath does not exist in Polars 0.52.x; use PlPath.
    let paths: Buffer<PlPath> = parquet_uris
        .into_iter()
        .map(|uri| PlPath::new(uri.as_str()))
        .collect();

    let args = ScanArgsParquet {
        cloud_options: Some(cloud),
        // optional, but since you're passing explicit files:
        glob: false,
        ..Default::default()
    };

    //let lf = LazyFrame::scan_parquet_files(paths, args)?; // :contentReference[oaicite:3]{index=3}

    // normal lazy ops
    //let out = lf.collect()?;

    let out = tokio::task::spawn_blocking(move || -> PolarsResult<DataFrame> {
        let lf = LazyFrame::scan_parquet_files(paths, args)?;
        lf.collect()
    })
    .await
    .map_err(|e| PolarsError::ComputeError(format!("join error: {e}").into()))??;

    println!("{out}");

    Ok(())
}
