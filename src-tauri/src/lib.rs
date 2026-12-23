// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod autoexec;
mod commands;
mod config;
mod crosshair;
mod file_conduct;
mod library_edit;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            commands::config_cmd::get_config,
            commands::config_cmd::get_crosshairs,
            commands::config_cmd::add_crosshair,
            commands::config_cmd::update_crosshair,
            commands::config_cmd::delete_crosshair,
            commands::config_cmd::inspect_paths,
            commands::config_cmd::choose_path,
            commands::config_cmd::save_config,
            commands::config_cmd::apply_config,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
