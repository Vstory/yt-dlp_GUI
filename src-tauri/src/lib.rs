pub mod config;
pub mod cookies;
pub mod logging;
pub mod plan;
pub mod preview;
pub mod proctree;
pub mod tasks;
pub mod ytdlp;

#[tauri::command]
fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// The four steps the log page offers: `error`, `warn`, `info`, `debug`. Takes effect immediately:
/// the logger reads `log::max_level()` per record.
#[tauri::command]
fn set_log_level(level: String) {
    logging::set_level(&level);
}

/// The tail of one day's file, oldest line first. `kind` is `gui` or `yt-dlp`; an unknown one or a
/// malformed date yields nothing rather than an error — an empty page is the honest answer.
#[tauri::command]
fn log_tail(app: tauri::AppHandle, kind: String, date: Option<String>, lines: usize) -> Vec<String> {
    let Some(root) = config::logs_dir(&app) else {
        return Vec::new();
    };
    let day = date.unwrap_or_else(logging::today);
    let Some(path) = logging::path_of(&root, &kind, &day) else {
        return Vec::new();
    };
    logging::tail(&path, lines.min(5000))
}

/// Days that still have a file, newest first.
#[tauri::command]
fn log_dates(app: tauri::AppHandle, kind: String) -> Vec<String> {
    config::logs_dir(&app)
        .map(|root| logging::dates(&root, &kind))
        .unwrap_or_default()
}

/// `None` when this machine took no log folder; the UI then hides the button instead of failing.
#[tauri::command]
fn logs_path(app: tauri::AppHandle) -> Option<String> {
    config::logs_dir(&app).map(|dir| dir.display().to_string())
}

/// Opens the folder a finished task landed in. Takes the file path the task reported: the folder
/// is what the user wants to see, and the file itself may already be gone (moved, renamed).
#[tauri::command]
fn open_out_folder(path: String) -> Result<(), String> {
    let target = std::path::PathBuf::from(&path);
    let dir = match target.parent() {
        Some(parent) if parent.is_dir() => parent.to_path_buf(),
        _ if target.is_dir() => target,
        _ => return Err("E_OPEN_DIR|nothing to open".to_string()),
    };
    ytdlp::open_folder(&dir)
}

#[tauri::command]
fn open_logs_dir(app: tauri::AppHandle) -> Result<(), String> {
    let dir = config::logs_dir(&app).ok_or_else(|| "E_NO_LOGS|log folder unavailable".to_string())?;
    ytdlp::open_folder(&dir)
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
            // A dump left behind means the previous run died mid-read; nobody is reading it now.
            let stale = config::clear_probe_cache();
            if stale > 0 {
                log::info!(target: "paths", "cleared {stale} stale probe dump(s)");
            }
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
            set_log_level,
            log_tail,
            log_dates,
            logs_path,
            open_logs_dir,
            open_out_folder,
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
            preview::preview_option,
            tasks::start_download,
            tasks::cancel
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
