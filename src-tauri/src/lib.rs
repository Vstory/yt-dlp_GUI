pub mod config;
pub mod cookies;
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
            config::ytdlp_config,
            config::ytdlp_config_to_utf8,
            config::config_paths,
            config::config_write,
            config::config_import,
            cookies::cookies_inspect,
            cookies::cookies_dir,
            cookies::cookies_list,
            cookies::cookies_read,
            cookies::cookies_import,
            cookies::cookies_delete,
            cookies::open_cookies_dir,
            tasks::start_download,
            tasks::cancel
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
