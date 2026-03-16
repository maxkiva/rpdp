use crate::api::dto::{
    ErrorResponse, LoadDateRequest, LoadDateResponse, TableDataRequest, TableDataResponse, TableRow,
};
use crate::service::load_service;
use crate::service::models::{TableDataModel, TableRowModel};
use crate::service::table_service;
use axum::{
    extract::Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

pub async fn load_date(Json(payload): Json<LoadDateRequest>) -> Response {
    match load_service::validate_load_date(&payload.date) {
        Ok(date) => {
            let response = LoadDateResponse {
                status: "success".to_string(),
                load_date: date.to_string(),
            };
            (StatusCode::OK, Json(response)).into_response()
        }
        Err(msg) => error_response(StatusCode::BAD_REQUEST, &msg),
    }
}

pub async fn table_data(Json(payload): Json<TableDataRequest>) -> Response {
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
