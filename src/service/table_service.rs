use crate::service::models::{TableDataModel, TableRowModel};
use chrono::NaiveDate;

pub fn build_table_data(start_date: NaiveDate, end_date: NaiveDate) -> Result<TableDataModel, String> {
    if start_date > end_date {
        return Err("start_date must be less than or equal to end_date".to_string());
    }

    let mut rows = Vec::new();
    let mut current = start_date;
    let mut counter = 1;

    while current <= end_date {
        rows.push(TableRowModel {
            business_date: current,
            value: counter * 10,
            description: format!("Row for {}", current),
        });

        current = match current.succ_opt() {
            Some(next) => next,
            None => break,
        };

        counter += 1;
    }

    Ok(TableDataModel {
        columns: vec![
            "business_date".to_string(),
            "value".to_string(),
            "description".to_string(),
        ],
        rows,
    })
}
