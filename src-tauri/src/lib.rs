pub mod tasks;
pub mod ytdlp;

#[tauri::command]
fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(tasks::Tasks::default())
        .invoke_handler(tauri::generate_handler![
            app_version,
            ytdlp::tools_status,
            ytdlp::probe,
            tasks::start_download,
            tasks::cancel
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
