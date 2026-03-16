use crate::storage::delta_source::AzureDeltaSource;
use chrono::NaiveDate;
use polars::prelude::LazyFrame;
use std::collections::HashMap;
use std::sync::Mutex;

pub struct FrameEntry {
    pub lf: LazyFrame,
    pub row_count: usize,
}

pub struct AppState {
    pub source: AzureDeltaSource,
    pub frames: Mutex<HashMap<NaiveDate, FrameEntry>>,
}

impl AppState {
    pub fn new(source: AzureDeltaSource) -> Self {
        Self {
            source,
            frames: Mutex::new(HashMap::new()),
        }
    }
}
