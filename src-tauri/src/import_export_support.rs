use chrono::Local;
use std::{fs, path::Path, sync::Arc};

use crate::database::Database;
use crate::error::AppError;

pub use crate::commands::sync_support::import_database_with_sync;

pub fn default_sql_export_file_name() -> String {
    format!(
        "cc-switch-export-{}.sql",
        Local::now().format("%Y%m%d_%H%M%S")
    )
}

pub fn export_database_sql(db: Arc<Database>) -> Result<String, AppError> {
    db.export_sql_string()
}

pub fn export_database_to_file(db: Arc<Database>, target_path: &Path) -> Result<(), AppError> {
    let dump = export_database_sql(db)?;

    if let Some(parent) = target_path.parent() {
        fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
    }

    crate::config::atomic_write(target_path, dump.as_bytes())
}
