use crate::epub::metadata::BookMetadata;
use crate::epub::parser::{self, SearchResult};
use tauri::command;

#[command]
pub fn import_book(file_path: String) -> Result<BookMetadata, String> {
    parser::parse_book(&file_path)
}

#[command]
pub fn get_chapter(
    file_path: String,
    chapter_index: u32,
    end_spine_index: Option<u32>,
) -> Result<String, String> {
    let path = std::path::Path::new(&file_path);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "epub" => parser::extract_epub_chapter(&file_path, chapter_index, end_spine_index),
        "txt" => parser::extract_txt_chapter(&file_path, chapter_index),
        _ => Err(format!("Unsupported format: {}", ext)),
    }
}

#[command]
pub fn search_in_book(
    file_path: String,
    query: String,
) -> Result<Vec<SearchResult>, String> {
    parser::search_book(&file_path, &query)
}

#[command]
pub fn dump_images(file_path: String) -> Result<String, String> {
    parser::dump_epub_images(&file_path)
}
