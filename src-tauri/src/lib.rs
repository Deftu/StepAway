use tauri::{AppHandle, Manager};

mod idle;
mod inhibitors;
mod state;
mod sys;
mod tray;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be registered first so a second launch exits before any other plugin initializes.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            app.manage(state::AppState::new(app.handle()));
            idle::init_background_worker(app.handle().clone());
            start_minimized(app.handle());
            enable_devtools(app.handle());
            tray::create_tray(app)?;
            prevent_window_termination(app.handle());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            perform_action,
            state::get_settings,
            state::update_settings,
            inhibitors::get_supported_inhibitors
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

pub(crate) fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn start_minimized(app: &AppHandle) {
    let args: Vec<String> = std::env::args().collect();

    if !args.contains(&"--minimized".to_string()) {
        show_main_window(app);
    }
}

fn enable_devtools(app: &AppHandle) {
    let args: Vec<String> = std::env::args().collect();

    if args.contains(&"--devtools".to_string()) {
        if let Some(window) = app.get_webview_window("main") {
            window.open_devtools();
        }
    }
}

fn prevent_window_termination(app: &AppHandle) {
    if let Some(main_window) = app.get_webview_window("main") {
        let window_clone = main_window.clone();

        main_window.on_window_event(move |event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window_clone.hide();
            }
        });
    }
}

/// Runs on its own thread: sync commands execute on the main thread, and some actions block.
#[tauri::command]
fn perform_action(action: sys::Action) {
    std::thread::spawn(move || sys::perform(action));
}
