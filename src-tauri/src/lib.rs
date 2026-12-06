pub mod config;
pub mod cookies;
pub mod logging;
pub mod tasks;
pub mod ytdlp;

use tauri::Manager;

#[tauri::command]
fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(tasks::Tasks::default())
        .setup(|app| {
            let handle = app.handle().clone();
            let layout = config::layout(&handle).ok();
            logging::init(layout.as_ref().and_then(|l| l.logs_dir.clone()));

            log::info!(
                target: "start",
                "v{} {}-{}",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::OS,
                std::env::consts::ARCH
            );
            match layout.as_ref() {
                Some(current) => log::info!(
                    target: "paths",
                    "logs={} data={} fell_back={}",
                    current
                        .logs_dir
                        .as_ref()
                        .map(|path| path.display().to_string())
                        .unwrap_or_else(|| "none".to_string()),
                    current.data_dir.display(),
                    current.fell_back
                ),
                // A missing config directory is not fatal: the panel told the user already, and
                // the download still works with whatever the command line carries.
                None => log::warn!(
                    target: "paths",
                    "no config directory resolved; settings and logs are unavailable"
                ),
            }
            ytdlp::log_tools();
            if let Some(migration) = cookies::migrate_legacy() {
                log::info!(
                    target: "cookie",
                    "migrate from={} moved={} skipped={}",
                    migration.from.display(),
                    migration.moved,
                    migration.skipped
                );
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_version,
            ytdlp::tools_status,
            ytdlp::probe,
            config::config_paths,
            config::config_write,
            config::config_import,
            config::config_load,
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
