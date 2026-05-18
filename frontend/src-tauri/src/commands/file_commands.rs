use tauri::command;
use tauri_plugin_dialog::DialogExt;

#[command]
pub async fn open_file_dialog(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let file_path = app
        .dialog()
        .file()
        .add_filter("电子书", &["epub", "txt"])
        .blocking_pick_file();

    Ok(file_path.map(|f| f.to_string()))
}
