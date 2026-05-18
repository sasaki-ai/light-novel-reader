use crate::db::{Bookmark, LocalBook, ReadingProgress};
use crate::epub::metadata::BookMetadata;
use crate::AppState;
use tauri::{command, State};

#[command]
pub fn save_local_book(
    state: State<AppState>,
    metadata: BookMetadata,
) -> Result<LocalBook, String> {
    let db = state.db.lock().map_err(|e| format!("Lock error: {}", e))?;
    let now = chrono_now();

    let book = LocalBook {
        id: 0,
        title: metadata.title.clone(),
        authors: metadata.authors.clone(),
        cover_data_url: metadata.cover_url.clone(),
        format: metadata.format.clone(),
        file_path: metadata.file_path.clone(),
        file_hash: metadata.file_hash.clone(),
        chapter_count: metadata.chapter_count as i32,
        last_opened_at: None,
        added_at: now.clone(),
        progress_percent: 0.0,
    };

    // Check if already exists
    if let Ok(Some(existing)) = db.get_book_by_path(&book.file_path) {
        return Ok(existing);
    }

    let id = db.insert_book(&book).map_err(|e| format!("DB error: {}", e))?;
    Ok(LocalBook { id, ..book })
}

#[command]
pub fn delete_local_book(state: State<AppState>, id: i64) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| format!("Lock error: {}", e))?;
    db.delete_book(id).map_err(|e| format!("DB error: {}", e))
}

#[command]
pub fn get_local_books(state: State<AppState>) -> Result<Vec<LocalBook>, String> {
    let db = state.db.lock().map_err(|e| format!("Lock error: {}", e))?;
    db.get_all_books().map_err(|e| format!("DB error: {}", e))
}

#[command]
pub fn save_local_progress(
    state: State<AppState>,
    book_id: i64,
    chapter_index: i32,
    chapter_title: String,
    cfi: String,
    percentage: f64,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| format!("Lock error: {}", e))?;
    let now = chrono_now();
    let progress = ReadingProgress {
        book_id,
        chapter_index,
        chapter_title,
        cfi,
        percentage,
        updated_at: now,
    };
    db.save_progress(&progress)
        .map_err(|e| format!("DB error: {}", e))?;
    db.update_book_progress(book_id, percentage)
        .map_err(|e| format!("DB error: {}", e))?;
    Ok(())
}

#[command]
pub fn get_local_progress(
    state: State<AppState>,
    book_id: i64,
) -> Result<Option<ReadingProgress>, String> {
    let db = state.db.lock().map_err(|e| format!("Lock error: {}", e))?;
    db.get_progress(book_id)
        .map_err(|e| format!("DB error: {}", e))
}

#[command]
pub fn update_book_title(state: State<AppState>, id: i64, title: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| format!("Lock error: {}", e))?;
    db.update_book_title(id, &title)
        .map_err(|e| format!("DB error: {}", e))
}

#[command]
pub fn add_bookmark(
    state: State<AppState>,
    book_id: i64,
    chapter_index: i32,
    cfi: String,
    label: String,
) -> Result<Bookmark, String> {
    let db = state.db.lock().map_err(|e| format!("Lock error: {}", e))?;
    let now = chrono_now();
    let bookmark = Bookmark {
        id: 0,
        book_id,
        chapter_index,
        cfi,
        label,
        created_at: now,
    };
    let id = db.add_bookmark(&bookmark).map_err(|e| format!("DB error: {}", e))?;
    Ok(Bookmark { id, ..bookmark })
}

#[command]
pub fn remove_bookmark(state: State<AppState>, id: i64) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| format!("Lock error: {}", e))?;
    db.remove_bookmark(id)
        .map_err(|e| format!("DB error: {}", e))
}

#[command]
pub fn get_bookmarks(
    state: State<AppState>,
    book_id: i64,
) -> Result<Vec<Bookmark>, String> {
    let db = state.db.lock().map_err(|e| format!("Lock error: {}", e))?;
    db.get_bookmarks(book_id)
        .map_err(|e| format!("DB error: {}", e))
}

fn chrono_now() -> String {
    // Simple ISO 8601 timestamp without adding chrono dependency
    use std::time::SystemTime;
    let ts = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = ts.as_secs();
    // Convert Unix timestamp to a simple ISO string
    let days = secs / 86400;
    let time_secs = secs % 86400;
    let hours = time_secs / 3600;
    let minutes = (time_secs % 3600) / 60;
    let seconds = time_secs % 60;

    // Calculate date from Unix epoch (simplified — good enough for local use)
    let mut y = 1970i64;
    let mut d = days as i64;
    loop {
        let days_in_year = if is_leap(y) { 366 } else { 365 };
        if d < days_in_year {
            break;
        }
        d -= days_in_year;
        y += 1;
    }
    let month_days = if is_leap(y) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };
    let mut m = 0;
    for (i, &md) in month_days.iter().enumerate() {
        if d < md {
            m = i + 1;
            break;
        }
        d -= md;
    }
    let day = d + 1;
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y, m, day, hours, minutes, seconds
    )
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}
