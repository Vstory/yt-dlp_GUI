pub mod ytdlp;

#[tauri::command]
fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            app_version,
            ytdlp::tools_status,
            ytdlp::probe
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
