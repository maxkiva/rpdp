use chrono::NaiveDate;

pub struct TableRowModel {
    pub business_date: NaiveDate,
    pub value: i32,
    pub description: String,
}

pub struct TableDataModel {
    pub columns: Vec<String>,
    pub rows: Vec<TableRowModel>,
}
