use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct LoadDateRequest {
    pub date: String,
}

#[derive(Serialize)]
pub struct LoadDateResponse {
    pub status: String,
    pub load_date: String,
    pub row_count: usize,
}

#[derive(Deserialize)]
pub struct TableDataRequest {
    pub start_date: String,
    pub end_date: String,
}

#[derive(Serialize)]
pub struct TableRow {
    pub business_date: String,
    pub value: i32,
    pub description: String,
}

#[derive(Serialize)]
pub struct TableDataResponse {
    pub columns: Vec<String>,
    pub rows: Vec<TableRow>,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub status: String,
    pub message: String,
}

#[derive(Serialize)]
pub struct LoadedDateEntry {
    pub date: String,
    pub row_count: usize,
}

#[derive(Serialize)]
pub struct LoadedDatesResponse {
    pub dates: Vec<LoadedDateEntry>,
}

#[derive(Deserialize)]
pub struct UnloadDateRequest {
    pub date: String,
}

#[derive(Serialize)]
pub struct UnloadDateResponse {
    pub status: String,
    pub message: String,
}
