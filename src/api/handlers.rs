use crate::api::dto::{
    ErrorResponse, LoadDateRequest, LoadDateResponse, LoadedDateEntry, LoadedDatesResponse,
    TableDataRequest, TableDataResponse, TableRow, UnloadDateRequest, UnloadDateResponse,
};
use crate::service::load_service;
use crate::service::models::{TableDataModel, TableRowModel};
use crate::service::table_service;
use crate::state::{AppState, FrameEntry};
use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use polars::prelude::Engine;
use std::sync::Arc;
use std::time::Instant;
use tracing::info;

struct HandlerLog {
    name: &'static str,
    started_at: Instant,
}

impl HandlerLog {
    fn new(name: &'static str) -> Self {
        info!(handler = name, "handler entry");
        Self {
            name,
            started_at: Instant::now(),
        }
    }
}

impl Drop for HandlerLog {
    fn drop(&mut self) {
        info!(
            handler = self.name,
            elapsed_ms = self.started_at.elapsed().as_millis(),
            "handler exit"
        );
    }
}

pub async fn load_date(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoadDateRequest>,
) -> Response {
    let _handler_log = HandlerLog::new("load_date");

    let date = match load_service::parse_date(&payload.date) {
        Ok(d) => d,
        Err(msg) => return error_response(StatusCode::BAD_REQUEST, &msg),
    };

    let lf = match state.source.load_lazy_frame_for_date(date).await {
        Ok(lf) => lf,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    let row_count = match tokio::task::spawn_blocking({
        let lf_for_count = lf.clone();
        move || {
            lf_for_count
                .collect_with_engine(Engine::Streaming)
                .map(|df| df.height())
        }
    })
    .await
    {
        Ok(Ok(count)) => count,
        Ok(Err(e)) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        Err(e) => {
            return error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                &format!("failed to join row-count task: {e}"),
            )
        }
    };

    {
        let mut frames = state.frames.lock().unwrap();
        frames.insert(date, FrameEntry { lf, row_count });
    }

    let response = LoadDateResponse {
        status: "success".to_string(),
        load_date: date.to_string(),
        row_count,
    };
    (StatusCode::OK, Json(response)).into_response()
}

pub async fn get_data(Json(payload): Json<TableDataRequest>) -> Response {
    let _handler_log = HandlerLog::new("get_data");

    let start_date = match load_service::parse_date(&payload.start_date) {
        Ok(date) => date,
        Err(msg) => return error_response(StatusCode::BAD_REQUEST, &msg),
    };

    let end_date = match load_service::parse_date(&payload.end_date) {
        Ok(date) => date,
        Err(msg) => return error_response(StatusCode::BAD_REQUEST, &msg),
    };

    let table_data = match table_service::build_table_data(start_date, end_date) {
        Ok(model) => model,
        Err(msg) => return error_response(StatusCode::BAD_REQUEST, &msg),
    };

    let response = map_table_data_response(table_data);
    (StatusCode::OK, Json(response)).into_response()
}

pub async fn show_loaded_dates(State(state): State<Arc<AppState>>) -> Response {
    let _handler_log = HandlerLog::new("show_loaded_dates");

    let frames = state.frames.lock().unwrap();
    let mut dates: Vec<LoadedDateEntry> = frames
        .iter()
        .map(|(date, entry)| LoadedDateEntry {
            date: date.to_string(),
            row_count: entry.row_count,
        })
        .collect();
    dates.sort_by(|a, b| a.date.cmp(&b.date));

    let response = LoadedDatesResponse { dates };
    (StatusCode::OK, Json(response)).into_response()
}

pub async fn unload_date(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<UnloadDateRequest>,
) -> Response {
    let _handler_log = HandlerLog::new("unload_date");

    let date = match load_service::parse_date(&payload.date) {
        Ok(d) => d,
        Err(msg) => return error_response(StatusCode::BAD_REQUEST, &msg),
    };

    let mut frames = state.frames.lock().unwrap();
    if frames.remove(&date).is_none() {
        return error_response(
            StatusCode::NOT_FOUND,
            &format!("date '{}' is not loaded", payload.date),
        );
    }

    let response = UnloadDateResponse {
        status: "success".to_string(),
        message: format!("date '{}' has been unloaded", payload.date),
    };
    (StatusCode::OK, Json(response)).into_response()
}

fn map_table_data_response(model: TableDataModel) -> TableDataResponse {
    TableDataResponse {
        columns: model.columns,
        rows: model.rows.into_iter().map(map_table_row).collect(),
    }
}

fn map_table_row(model: TableRowModel) -> TableRow {
    TableRow {
        business_date: model.business_date.to_string(),
        value: model.value,
        description: model.description,
    }
}

fn error_response(status: StatusCode, message: &str) -> Response {
    let body = ErrorResponse {
        status: "error".to_string(),
        message: message.to_string(),
    };
    (status, Json(body)).into_response()
}
