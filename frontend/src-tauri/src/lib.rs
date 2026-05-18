mod commands;
mod db;
mod epub;

use db::Database;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Database>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db = Database::new().expect("Failed to initialize database");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .manage(AppState {
            db: Mutex::new(db),
        })
        .invoke_handler(tauri::generate_handler![
            commands::file_commands::open_file_dialog,
            commands::epub_commands::import_book,
            commands::epub_commands::get_chapter,
            commands::epub_commands::search_in_book,
            commands::epub_commands::dump_images,
            commands::storage_commands::save_local_book,
            commands::storage_commands::update_book_title,
            commands::storage_commands::delete_local_book,
            commands::storage_commands::get_local_books,
            commands::storage_commands::save_local_progress,
            commands::storage_commands::get_local_progress,
            commands::storage_commands::add_bookmark,
            commands::storage_commands::remove_bookmark,
            commands::storage_commands::get_bookmarks,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
